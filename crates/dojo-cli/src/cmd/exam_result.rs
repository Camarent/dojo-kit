use crate::cmd::validate::{count, diagnostics_json, print_text};
use crate::course_files::{load, read};
use crate::USAGE;
use dojo_core::exam::{check_exam_result, parse_check_items, CheckItem, ExamResult};
use dojo_core::validate::Severity;
use std::path::Path;

/// Run the exam-result subcommand: check a stored exam result against the course it names and print its score.
/// Exit 1 when the check finds an error; a result that does not parse or a missing file is `Err` (exit 2).
pub(crate) fn run_exam_result(args: &[String]) -> Result<u8, String> {
    let mut result_path = None;
    let mut course_dir = None;
    let mut as_json = false;
    let mut it = args.iter();
    while let Some(a) = it.next() {
        match a.as_str() {
            "--json" => as_json = true,
            "--course" => course_dir = Some(it.next().ok_or_else(|| USAGE.to_string())?.as_str()),
            f if f.starts_with("--") => return Err(USAGE.to_string()),
            _ if result_path.is_none() => result_path = Some(a.as_str()),
            _ => return Err(USAGE.to_string()),
        }
    }
    let result_path = result_path.ok_or_else(|| USAGE.to_string())?;
    let course_dir = course_dir.ok_or_else(|| USAGE.to_string())?;

    let result_text = read(Path::new(result_path))?;
    let result: ExamResult = serde_json::from_str(&result_text)
        .map_err(|e| format!("invalid exam result in {result_path}: {e}"))?;
    let course = load(Path::new(course_dir))?;
    let items: Vec<CheckItem> =
        course.files.iter().flat_map(|f| parse_check_items(&f.text)).collect();
    let diags = check_exam_result(&result, &course.course_text, &items);

    if as_json {
        let mut report = diagnostics_json(&diags);
        if let Some(fields) = report.as_object_mut() {
            fields.insert(
                "score".to_string(),
                serde_json::to_value(&result.score).map_err(|e| e.to_string())?,
            );
        }
        println!("{report}");
    } else {
        print_score(&result);
        print_text(&diags);
    }
    Ok(u8::from(count(&diags, Severity::Error) > 0))
}

fn print_score(result: &ExamResult) {
    let score = &result.score.score;
    let verdict = |pass: bool| if pass { "pass" } else { "fail" };
    println!(
        "score: {} of {} correct ({:.0}%), {}, pass mark {:.0}%",
        score.raw,
        score.total,
        score.fraction * 100.0,
        verdict(score.pass),
        result.score.pass_mark * 100.0
    );
    if let Some(points) = score.total_points {
        println!("total points: {points}");
    }
    for part in &score.parts {
        println!(
            "part {}: {} points, {} of {} correct, {}",
            part.title,
            part.points,
            part.raw,
            part.total,
            verdict(part.pass)
        );
    }
}
