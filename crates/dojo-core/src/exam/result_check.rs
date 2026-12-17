use super::result::ExamResult;
use super::sample::SectionRange;
use super::score::{score, score_with_parts, PartsInput, Score};
use super::{resolve_mode, DEFAULT_PASS_MARK};
use crate::content::{parse_course, Course, ExamConfig, Item};
use crate::diagnostic::{Diagnostic, Severity};

/// `Diagnostic::file` of every finding: the result has no file name of its own.
const RESULT_SOURCE: &str = "exam result";
/// Id of the legacy single exam (`course.exam`) when its id is omitted.
const DEFAULT_EXAM_ID: &str = "default";

const COURSE_MISMATCH: &str = "result_course_mismatch";
const EXAM_UNKNOWN: &str = "result_exam_unknown";
const ITEM_UNKNOWN: &str = "result_item_unknown";
const TAG_UNKNOWN: &str = "result_tag_unknown";
const SCORE_MISMATCH: &str = "result_score_mismatch";
const SEED_BAD: &str = "result_seed_bad";
const VERSION_DIFFERS: &str = "result_version_differs";

/// Checks a stored exam result against the course text it names.
/// Errors mark a result that does not match the course; a differing course version is only a warning.
/// The score is recomputed from `result.items` and the exam config. The sampler is not re-run.
/// `items` are the course items; every result item must name one of them.
pub fn check_exam_result(result: &ExamResult, course_text: &str, items: &[Item]) -> Vec<Diagnostic> {
    let mut out = Vec::new();
    if !is_decimal_u64(&result.seed) {
        out.push(finding(Severity::Error, SEED_BAD, format!("seed '{}' is not a decimal u64", result.seed)));
    }
    check_items(result, items, &mut out);
    let course = match parse_course(course_text) {
        Ok(course) => course,
        Err(errors) => {
            out.push(finding(
                Severity::Error,
                EXAM_UNKNOWN,
                format!("course text does not parse ({} errors), so exam '{}' cannot be checked", errors.len(), result.exam_id),
            ));
            return out;
        }
    };
    check_course(result, &course, &mut out);
    match find_exam(&course, &result.exam_id) {
        Some(exam) => check_score(result, exam, &mut out),
        None => out.push(finding(
            Severity::Error,
            EXAM_UNKNOWN,
            format!("exam '{}' is not in course '{}'", result.exam_id, course.id),
        )),
    }
    out
}

fn finding(severity: Severity, code: &'static str, message: String) -> Diagnostic {
    Diagnostic { severity, code, file: RESULT_SOURCE.to_string(), line: 0, message }
}

fn is_decimal_u64(text: &str) -> bool {
    text.bytes().all(|b| b.is_ascii_digit()) && text.parse::<u64>().is_ok()
}

fn check_items(result: &ExamResult, items: &[Item], out: &mut Vec<Diagnostic>) {
    for result_item in &result.items {
        match items.iter().find(|item| item.id() == result_item.id) {
            None => out.push(finding(
                Severity::Error,
                ITEM_UNKNOWN,
                format!("result item '{}' is not in the course items", result_item.id),
            )),
            Some(item) => {
                for tag in result_item.tags.iter().filter(|tag| !item.tags().contains(tag)) {
                    out.push(finding(
                        Severity::Error,
                        TAG_UNKNOWN,
                        format!("result item '{}' has tag '{tag}', which the course item does not have", result_item.id),
                    ));
                }
            }
        }
    }
}

fn check_course(result: &ExamResult, course: &Course, out: &mut Vec<Diagnostic>) {
    if result.course.id != course.id {
        out.push(finding(
            Severity::Error,
            COURSE_MISMATCH,
            format!("result is for course '{}', the course text is '{}'", result.course.id, course.id),
        ));
    }
    match (&result.course.version, &course.version) {
        (Some(result_version), Some(course_version)) if result_version != course_version => out.push(finding(
            Severity::Warning,
            VERSION_DIFFERS,
            format!("result is for course version '{result_version}', the course text is version '{course_version}'"),
        )),
        _ => {}
    }
}

fn find_exam<'a>(course: &'a Course, exam_id: &str) -> Option<&'a ExamConfig> {
    course
        .exam
        .iter()
        .chain(course.exams.iter())
        .find(|exam| exam.id == exam_id || (exam.id.is_empty() && exam_id == DEFAULT_EXAM_ID))
}

fn check_score(result: &ExamResult, exam: &ExamConfig, out: &mut Vec<Diagnostic>) {
    let results: Vec<(String, bool)> = result.items.iter().map(|item| (item.id.clone(), item.correct)).collect();
    let total = results.len();
    let pass_mark = exam.pass_mark.unwrap_or(DEFAULT_PASS_MARK);
    let recomputed = if exam.scoring.is_empty() {
        Ok(score(&results, total, pass_mark))
    } else {
        let ranges = section_ranges(exam);
        let parts_input = PartsInput {
            section_ranges: &ranges,
            scoring_parts: &exam.scoring,
            pass_points: exam.pass_points,
            pass_mode: resolve_mode(exam.pass.as_ref(), true),
            scaled: false,
        };
        score_with_parts(&results, total, pass_mark, parts_input)
    };
    match recomputed {
        Ok(recomputed) => compare_score(&result.score.score, &recomputed, out),
        Err(message) => out.push(finding(Severity::Error, SCORE_MISMATCH, format!("cannot recompute the score: {message}"))),
    }
}

fn compare_score(stored: &Score, recomputed: &Score, out: &mut Vec<Diagnostic>) {
    if stored.raw != recomputed.raw
        || stored.total != recomputed.total
        || stored.total_points != recomputed.total_points
        || stored.pass != recomputed.pass
    {
        out.push(finding(
            Severity::Error,
            SCORE_MISMATCH,
            format!(
                "stored raw {} total {} points {:?} pass {} differ from recomputed raw {} total {} points {:?} pass {}",
                stored.raw,
                stored.total,
                stored.total_points,
                stored.pass,
                recomputed.raw,
                recomputed.total,
                recomputed.total_points,
                recomputed.pass
            ),
        ));
    }
}

/// Section ranges in exam order: the sampler puts each section's items back to back in that order.
fn section_ranges(exam: &ExamConfig) -> Vec<SectionRange> {
    let mut start = 0;
    exam.sections
        .iter()
        .map(|section| {
            let range = SectionRange { title: section.title.clone(), start, count: section.count };
            start += section.count;
            range
        })
        .collect()
}

#[cfg(test)]
#[path = "tests_result_check.rs"]
mod tests;
