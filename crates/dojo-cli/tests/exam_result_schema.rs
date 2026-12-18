//! Checks sample `exam-result.json` documents against the committed schema.

#[path = "schema_check/mod.rs"]
mod schema_check;

use serde_json::{json, Value};

fn committed_schema() -> Value {
    let path = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../../schema/exam-result.schema.json");
    let text = std::fs::read_to_string(&path).unwrap();
    serde_json::from_str(&text).unwrap()
}

fn valid_doc() -> Value {
    json!({
        "v": 1,
        "kind": "exam-result",
        "course": {"id": "demo"},
        "examId": "default",
        "takenAt": "2026-12-01T10:00:00Z",
        "seed": "42",
        "score": {"raw": 1, "total": 2, "fraction": 0.5, "pass": false, "passMark": 0.6},
        "items": [
            {"id": "a-1", "tags": ["capitals"], "correct": true, "ms": 1200},
            {"id": "a-2", "tags": [], "correct": false}
        ]
    })
}

fn check(doc: &Value) -> Result<(), String> {
    schema_check::validate(&committed_schema(), doc)
}

#[test]
fn valid_doc_passes() {
    let doc = valid_doc();
    assert_eq!(check(&doc), Ok(()));
}

#[test]
fn missing_v_fails() {
    let mut doc = valid_doc();
    doc.as_object_mut().unwrap().remove("v");
    let err = check(&doc).unwrap_err();
    assert!(err.contains("`v`"), "{err}");
}

#[test]
fn wrong_kind_fails() {
    let mut doc = valid_doc();
    doc["kind"] = json!("topic-stats");
    let err = check(&doc).unwrap_err();
    assert!(err.contains("$.kind"), "{err}");
}

#[test]
fn item_without_correct_fails() {
    let mut doc = valid_doc();
    doc["items"][1].as_object_mut().unwrap().remove("correct");
    let err = check(&doc).unwrap_err();
    assert!(err.contains("correct"), "{err}");
}

#[test]
fn score_fraction_as_string_fails() {
    let mut doc = valid_doc();
    doc["score"]["fraction"] = json!("0.5");
    let err = check(&doc).unwrap_err();
    assert!(err.contains("$.score.fraction"), "{err}");
}

#[test]
fn unknown_top_level_field_fails() {
    let mut doc = valid_doc();
    doc["extra"] = json!(1);
    let err = check(&doc).unwrap_err();
    assert!(err.contains("extra"), "{err}");
}

/// The web end-to-end test (web/tests/exam-result-e2e.test.js) pins the downloaded
/// exam-result text to this fixture, so validating the fixture validates the download.
#[test]
fn e2e_download_fixture_validates() {
    let path = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("tests/fixtures/exam-result/e2e-download.json");
    let text = std::fs::read_to_string(&path).unwrap();
    let doc: Value = serde_json::from_str(&text).unwrap();
    assert_eq!(check(&doc), Ok(()));
}
