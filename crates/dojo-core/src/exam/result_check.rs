use serde_json::Value;

use super::result::ExamResult;
use super::sample::SectionRange;
use super::score::{score, score_with_parts, PartsInput, Score};
use super::DEFAULT_PASS_MARK;
use crate::content::{PassMode, ScoringPart};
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

/// Course item as the result check sees it: only the id and tags are needed.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CheckItem {
    pub id: String,
    pub tags: Vec<String>,
}

/// Parses items JSONL into `CheckItem`s, skipping lines without a string `id`.
/// Reads the JSON value by hand: the full item schema (and its serde code) stays out of the wasm build.
pub fn parse_check_items(jsonl: &str) -> Vec<CheckItem> {
    jsonl
        .lines()
        .filter_map(|line| serde_json::from_str::<Value>(line).ok())
        .filter_map(|v| {
            let id = v.get("id")?.as_str()?.to_string();
            Some(CheckItem { id, tags: strings(v.get("tags")) })
        })
        .collect()
}

fn strings(v: Option<&Value>) -> Vec<String> {
    v.and_then(Value::as_array).map(|a| a.iter().filter_map(|s| s.as_str().map(str::to_string)).collect()).unwrap_or_default()
}

/// Minimal view of `course.json` for the result check, read by hand from the JSON value.
/// Kept small so the wasm build does not link the full course parser.
struct CourseView {
    id: String,
    version: Option<String>,
    exams: Vec<ExamView>,
}

/// Minimal view of one exam entry of the course.
struct ExamView {
    id: String,
    pass_mark: Option<f64>,
    sections: Vec<(String, usize)>,
    scoring: Vec<ScoringPart>,
    pass_points: Option<i64>,
    pass_mode: Option<PassMode>,
}

/// A present field of the wrong JSON type is an error; an absent or null field keeps the default.
fn opt_num(v: &Value, key: &str) -> Result<Option<f64>, String> {
    match v.get(key) {
        None | Some(Value::Null) => Ok(None),
        Some(n) => n.as_f64().map(Some).ok_or_else(|| format!("`{key}` must be a number")),
    }
}

fn exam_view(v: &Value) -> Result<ExamView, String> {
    let sections = v.get("sections").and_then(Value::as_array).map_or_else(|| Ok(Vec::new()), |a| {
        a.iter()
            .map(|s| {
                Ok((
                    s.get("title").and_then(Value::as_str).unwrap_or_default().to_string(),
                    opt_num(s, "count")?.unwrap_or(0.0) as usize,
                ))
            })
            .collect::<Result<Vec<_>, String>>()
    })?;
    let scoring = v.get("scoring").and_then(Value::as_array).map_or_else(|| Ok(Vec::new()), |a| {
        a.iter()
            .map(|p| {
                Ok(ScoringPart {
                    title: p.get("title").and_then(Value::as_str).unwrap_or_default().to_string(),
                    sections: strings(p.get("sections")),
                    points: opt_num(p, "points")?.unwrap_or(0.0) as u32,
                    min_points: opt_num(p, "minPoints")?.map(|n| n as u32),
                })
            })
            .collect::<Result<Vec<_>, String>>()
    })?;
    let pass_mode = match v.get("pass").and_then(|p| p.get("mode")) {
        None | Some(Value::Null) => None,
        Some(Value::String(mode)) => match mode.as_str() {
            "percent" => Some(PassMode::Percent),
            "points" => Some(PassMode::Points),
            _ => None,
        },
        Some(_) => return Err("`pass.mode` must be a string".to_string()),
    };
    Ok(ExamView {
        id: v.get("id").and_then(Value::as_str).unwrap_or_default().to_string(),
        pass_mark: opt_num(v, "passMark")?,
        sections,
        scoring,
        pass_points: opt_num(v, "passPoints")?.map(|n| n as i64),
        pass_mode,
    })
}

fn course_view(text: &str) -> Result<CourseView, String> {
    let v: Value = serde_json::from_str(text).map_err(|e| e.to_string())?;
    let id = v.get("id").and_then(Value::as_str).ok_or("course has no string `id`")?.to_string();
    let exams = v
        .get("exam")
        .into_iter()
        .chain(v.get("exams").and_then(Value::as_array).into_iter().flatten())
        .map(exam_view)
        .collect::<Result<Vec<_>, String>>()?;
    Ok(CourseView { id, version: v.get("version").and_then(Value::as_str).map(str::to_string), exams })
}

/// Checks a stored exam result against the course text it names.
/// Errors mark a result that does not match the course; a differing course version is only a warning.
/// The score is recomputed from `result.items` and the exam config. The sampler is not re-run.
/// `items` are the course items; every result item must name one of them.
pub fn check_exam_result(result: &ExamResult, course_text: &str, items: &[CheckItem]) -> Vec<Diagnostic> {
    let mut out = Vec::new();
    if !is_decimal_u64(&result.seed) {
        out.push(finding(Severity::Error, SEED_BAD, format!("seed '{}' is not a decimal u64", result.seed)));
    }
    check_items(result, items, &mut out);
    let course = match course_view(course_text) {
        Ok(course) => course,
        Err(error) => {
            out.push(finding(
                Severity::Error,
                EXAM_UNKNOWN,
                format!("course text does not parse: {error}"),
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
            format!("exam '{}' is not in the course", result.exam_id),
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

fn check_items(result: &ExamResult, items: &[CheckItem], out: &mut Vec<Diagnostic>) {
    for result_item in &result.items {
        match items.iter().find(|item| item.id == result_item.id) {
            None => out.push(finding(
                Severity::Error,
                ITEM_UNKNOWN,
                format!("result item '{}' is not in the course items", result_item.id),
            )),
            Some(item) => {
                for tag in result_item.tags.iter().filter(|tag| !item.tags.contains(tag)) {
                    out.push(finding(
                        Severity::Error,
                        TAG_UNKNOWN,
                        format!("result item '{}' has unknown tag '{tag}'", result_item.id),
                    ));
                }
            }
        }
    }
}

fn check_course(result: &ExamResult, course: &CourseView, out: &mut Vec<Diagnostic>) {
    if result.course.id != course.id {
        out.push(finding(
            Severity::Error,
            COURSE_MISMATCH,
            format!("result is for course '{}', the course text is '{}'", result.course.id, course.id),
        ));    }
    match (&result.course.version, &course.version) {
        (Some(result_version), Some(course_version)) if result_version != course_version => out.push(finding(
            Severity::Warning,
            VERSION_DIFFERS,
            format!("result is for course version '{result_version}', the course text is version '{course_version}'"),
        )),
        _ => {}
    }
}

fn find_exam<'a>(course: &'a CourseView, exam_id: &str) -> Option<&'a ExamView> {
    course
        .exams
        .iter()
        .find(|exam| exam.id == exam_id || (exam.id.is_empty() && exam_id == DEFAULT_EXAM_ID))
}

fn check_score(result: &ExamResult, exam: &ExamView, out: &mut Vec<Diagnostic>) {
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
            pass_mode: exam.pass_mode.unwrap_or(PassMode::Points),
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
                "stored raw {} total {} pass {} differ from recomputed raw {} total {} pass {}",
                stored.raw, stored.total, stored.pass, recomputed.raw, recomputed.total, recomputed.pass
            ),
        ));
    }
}

/// Section ranges in exam order: the sampler puts each section's items back to back in that order.
fn section_ranges(exam: &ExamView) -> Vec<SectionRange> {
    let mut start = 0;
    exam.sections
        .iter()
        .map(|section| {
            let range = SectionRange { title: section.0.clone(), start, count: section.1 };
            start += section.1;
            range
        })
        .collect()
}

#[cfg(test)]
#[path = "tests_result_check.rs"]
mod tests;
