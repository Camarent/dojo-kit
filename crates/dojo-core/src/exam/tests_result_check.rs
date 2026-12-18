use super::*;
use crate::content::PassMode;
use crate::exam::{build_exam_result, parse_check_items, CourseRef, ResultInput, ResultItem};

const COURSE: &str = r#"{"id":"c","title":"C","uiLanguage":"en","version":"1.0","units":[{"id":"u","title":"U"}],"exams":[{"id":"e1","passMark":0.5,"sections":[{"title":"S1","count":2}]}]}"#;

const ITEM_LINES: [&str; 2] = [
    r#"{"type":"choice","id":"q1","unit":"u","prompt":"Pick","options":["a","b"],"answer":0,"tags":["grammar"]}"#,
    r#"{"type":"choice","id":"q2","unit":"u","prompt":"Pick","options":["a","b"],"answer":0,"tags":["vocab"]}"#,
];

fn course_items() -> Vec<CheckItem> {
    parse_check_items(&ITEM_LINES.join("\n"))
}

/// A valid result: q1 answered right, q2 wrong, so raw 1 of 2 and a pass at mark 0.5.
fn valid_result() -> Result<ExamResult, String> {
    build_exam_result(ResultInput {
        course: CourseRef { id: "c".to_string(), version: Some("1.0".to_string()) },
        exam_id: "e1".to_string(),
        taken_at: "2026-12-01T10:00:00Z".to_string(),
        seed: 42,
        items: vec![
            ResultItem { id: "q1".to_string(), tags: vec!["grammar".to_string()], correct: true, ms: None },
            ResultItem { id: "q2".to_string(), tags: vec!["vocab".to_string()], correct: false, ms: None },
        ],
        section_ranges: vec![SectionRange { title: "S1".to_string(), start: 0, count: 2 }],
        scoring_parts: Vec::new(),
        pass_mark: 0.5,
        pass_points: None,
        pass_mode: PassMode::Percent,
        scaled: false,
        note: None,
    })
}

fn codes(diagnostics: &[Diagnostic]) -> Vec<&'static str> {
    diagnostics.iter().map(|d| d.code).collect()
}

#[test]
fn valid_result_has_no_diagnostics() -> Result<(), String> {
    let result = valid_result()?;
    let diagnostics = check_exam_result(&result, COURSE, &course_items());
    assert!(diagnostics.is_empty(), "{diagnostics:?}");
    Ok(())
}

#[test]
fn course_id_mismatch_is_reported() -> Result<(), String> {
    let mut result = valid_result()?;
    result.course.id = "other".to_string();
    let diagnostics = check_exam_result(&result, COURSE, &course_items());
    assert_eq!(codes(&diagnostics), vec![COURSE_MISMATCH], "{diagnostics:?}");
    Ok(())
}

#[test]
fn unknown_exam_is_reported() -> Result<(), String> {
    let mut result = valid_result()?;
    result.exam_id = "nope".to_string();
    let diagnostics = check_exam_result(&result, COURSE, &course_items());
    assert_eq!(codes(&diagnostics), vec![EXAM_UNKNOWN], "{diagnostics:?}");
    Ok(())
}

#[test]
fn wrong_typed_pass_mark_is_exam_unknown() -> Result<(), String> {
    let course = COURSE.replace(r#""passMark":0.5"#, r#""passMark":"0.5""#);
    assert_ne!(course, COURSE);
    let result = valid_result()?;
    let diagnostics = check_exam_result(&result, &course, &course_items());
    assert_eq!(codes(&diagnostics), vec![EXAM_UNKNOWN], "{diagnostics:?}");
    Ok(())
}

#[test]
fn unknown_item_is_reported() -> Result<(), String> {
    let mut result = valid_result()?;
    result.items[0].id = "zz".to_string();
    let diagnostics = check_exam_result(&result, COURSE, &course_items());
    assert!(codes(&diagnostics).contains(&ITEM_UNKNOWN), "{diagnostics:?}");
    Ok(())
}

#[test]
fn unknown_tag_is_reported() -> Result<(), String> {
    let mut result = valid_result()?;
    result.items[0].tags = vec!["vocab".to_string()];
    let diagnostics = check_exam_result(&result, COURSE, &course_items());
    assert_eq!(codes(&diagnostics), vec![TAG_UNKNOWN], "{diagnostics:?}");
    Ok(())
}

#[test]
fn score_mismatch_is_reported() -> Result<(), String> {
    let mut result = valid_result()?;
    result.score.score.raw = 2;
    let diagnostics = check_exam_result(&result, COURSE, &course_items());
    assert_eq!(codes(&diagnostics), vec![SCORE_MISMATCH], "{diagnostics:?}");
    Ok(())
}

#[test]
fn bad_seed_is_reported() -> Result<(), String> {
    let mut result = valid_result()?;
    result.seed = "4x2".to_string();
    let diagnostics = check_exam_result(&result, COURSE, &course_items());
    assert_eq!(codes(&diagnostics), vec![SEED_BAD], "{diagnostics:?}");
    Ok(())
}

#[test]
fn version_difference_is_a_warning_only() -> Result<(), String> {
    let mut result = valid_result()?;
    result.course.version = Some("0.9".to_string());
    let diagnostics = check_exam_result(&result, COURSE, &course_items());
    assert_eq!(codes(&diagnostics), vec![VERSION_DIFFERS], "{diagnostics:?}");
    assert_eq!(diagnostics[0].severity, Severity::Warning);
    Ok(())
}
