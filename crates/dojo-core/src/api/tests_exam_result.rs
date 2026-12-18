use super::call;
use serde_json::{json, Value};

const COURSE: &str = r#"{"id":"c","title":"C","uiLanguage":"en","version":"1.0","units":[{"id":"u","title":"U"}],"exams":[{"id":"e1","passMark":0.5,"sections":[{"title":"S1","count":2}]}]}"#;

const ITEM_LINES: [&str; 2] = [
    r#"{"type":"choice","id":"q1","unit":"u","prompt":"Pick","options":["a","b"],"answer":0,"tags":["grammar"]}"#,
    r#"{"type":"choice","id":"q2","unit":"u","prompt":"Pick","options":["a","b"],"answer":0,"tags":["vocab"]}"#,
];

/// A `ResultInput` in camelCase: q1 right, q2 wrong, so a pass at mark 0.5.
fn build_args() -> Value {
    json!({
        "course": { "id": "c", "version": "1.0" },
        "examId": "e1",
        "takenAt": "2026-12-01T10:00:00Z",
        "seed": 42,
        "items": [
            { "id": "q1", "tags": ["grammar"], "correct": true },
            { "id": "q2", "tags": ["vocab"], "correct": false }
        ],
        "sectionRanges": [{ "title": "S1", "start": 0, "count": 2 }],
        "scoringParts": [],
        "passMark": 0.5,
        "passMode": "percent",
        "scaled": false
    })
}

/// Calls the named function with JSON `args` and parses the envelope.
fn envelope(name: &str, args: &Value) -> Value {
    serde_json::from_str(&call(name, &args.to_string())).unwrap()
}

/// Builds the result from `build_args` and returns its `value`.
fn built_result() -> Value {
    let env = envelope("examResultBuild", &build_args());
    assert_eq!(env["ok"], true);
    env["value"].clone()
}

fn check_args(result: Value) -> Value {
    json!({ "result": result, "course": COURSE, "items": ITEM_LINES.join("\n") })
}

#[test]
fn build_returns_the_exam_result_for_valid_input() {
    let env = envelope("examResultBuild", &build_args());
    assert_eq!(env["ok"], true);
    assert_eq!(env["value"]["examId"], "e1");
    assert_eq!(env["value"]["score"]["passMark"], 0.5);
}

#[test]
fn build_with_missing_field_returns_error_envelope() {
    let mut args = build_args();
    args.as_object_mut().unwrap().remove("examId");
    let env = envelope("examResultBuild", &args);
    assert_eq!(env["ok"], false);
    assert_eq!(env["error"]["code"], "bad_args");
}

#[test]
fn json_returns_the_pretty_text_of_the_result() {
    let env = envelope("examResultJson", &built_result());
    assert_eq!(env["ok"], true);
    let text = env["value"].as_str().unwrap();
    assert!(text.contains("\"examId\": \"e1\""), "got {text}");
    assert!(text.ends_with('\n'));
}

#[test]
fn check_returns_no_diagnostics_for_a_valid_result() {
    let env = envelope("examResultCheck", &check_args(built_result()));
    assert_eq!(env["ok"], true);
    assert_eq!(env["value"], json!([]));
}

#[test]
fn check_returns_one_diagnostic_for_a_wrong_course_id() {
    let mut result = built_result();
    result["course"]["id"] = json!("other");
    let env = envelope("examResultCheck", &check_args(result));
    assert_eq!(env["ok"], true);
    let diagnostics = env["value"].as_array().unwrap();
    assert_eq!(diagnostics.len(), 1, "got {diagnostics:?}");
    assert_eq!(diagnostics[0]["code"], "result_course_mismatch");
    assert_eq!(diagnostics[0]["severity"], "error");
}
