use super::points::{BridgeOpts, course_from_points};
use crate::validate::{Severity, SourceFile, validate};
use serde_json::Value;
use std::collections::BTreeMap;

const VALID_POINTS: &str = r#"[
  {"conceptId":"zeta","conceptName":"Zeta","question":"What is zeta?","answer":"letter","accepted":["Zeta"],"priority":"core"},
  {"conceptId":"alpha","conceptName":"Alpha","question":"What is alpha?","answer":"first letter","priority":"detail","unit":"greek"}
]"#;

fn opts() -> BridgeOpts {
    BridgeOpts {
        id: String::from("greek-letters"),
        title: String::from("Greek letters"),
        ui_language: String::from("en"),
        content_language: String::from("en"),
        version: None,
    }
}

fn build(points_json: &str) -> Result<BTreeMap<String, String>, String> {
    course_from_points(points_json, &opts())
}

fn items_lines(files: &BTreeMap<String, String>) -> Result<Vec<Value>, String> {
    let text = files
        .get("content/points.jsonl")
        .ok_or("no content/points.jsonl")?;
    text.lines()
        .map(|line| serde_json::from_str(line).map_err(|e| e.to_string()))
        .collect()
}

#[test]
fn valid_points_validate_with_zero_errors() -> Result<(), String> {
    let files = build(VALID_POINTS)?;
    let sources: Vec<SourceFile> = files
        .iter()
        .filter(|(name, _)| name.starts_with("content/"))
        .map(|(name, text)| SourceFile {
            name: name.clone(),
            text: text.clone(),
        })
        .collect();
    let course_text = files.get("course.json").ok_or("no course.json")?;
    let errors: Vec<String> = validate(course_text, &sources, None)
        .into_iter()
        .filter(|d| d.severity == Severity::Error)
        .map(|d| format!("{}: {}", d.code, d.message))
        .collect();
    assert!(errors.is_empty(), "unexpected errors: {errors:?}");
    Ok(())
}

#[test]
fn items_keep_input_order() -> Result<(), String> {
    let files = build(VALID_POINTS)?;
    let items = items_lines(&files)?;
    let ids: Vec<&str> = items
        .iter()
        .filter_map(|item| item["id"].as_str())
        .collect();
    assert_eq!(ids, ["zeta-1", "alpha-1"]);
    Ok(())
}

#[test]
fn same_input_gives_identical_maps() -> Result<(), String> {
    let first = build(VALID_POINTS)?;
    let second = build(VALID_POINTS)?;
    assert_eq!(first, second);
    Ok(())
}

#[test]
fn accepted_alternatives_land_in_answers() -> Result<(), String> {
    let files = build(VALID_POINTS)?;
    let items = items_lines(&files)?;
    assert_eq!(items[0]["answers"], serde_json::json!(["letter", "Zeta"]));
    assert_eq!(items[0]["tags"], serde_json::json!(["zeta"]));
    assert_eq!(items[0]["unit"], "main");
    Ok(())
}

#[test]
fn detail_priority_goes_to_flagged_unit() -> Result<(), String> {
    let files = build(VALID_POINTS)?;
    let course: Value = serde_json::from_str(files.get("course.json").ok_or("no course.json")?)
        .map_err(|e| e.to_string())?;
    let detail_unit = course["units"]
        .as_array()
        .and_then(|units| units.iter().find(|u| u["id"] == "greek-detail"));
    assert!(
        detail_unit.is_some_and(|u| u.get("detail").is_some()),
        "greek-detail unit must carry detail"
    );
    let items = items_lines(&files)?;
    assert_eq!(items[1]["unit"], "greek-detail");
    Ok(())
}

#[test]
fn unit_reached_with_two_priorities_is_err() {
    let clash = r#"[
      {"conceptId":"zeta","conceptName":"Zeta","question":"Q1?","answer":"a","priority":"core","unit":"x-detail"},
      {"conceptId":"alpha","conceptName":"Alpha","question":"Q2?","answer":"b","priority":"detail","unit":"x"}
    ]"#;
    assert!(build(clash).is_err_and(|e| e.contains("x-detail") && e.contains("priority")));
}

#[test]
fn course_file_ends_with_newline_and_has_tag_labels() -> Result<(), String> {
    let files = build(VALID_POINTS)?;
    let course_text = files.get("course.json").ok_or("no course.json")?;
    assert!(course_text.ends_with('\n'));
    let course: Value = serde_json::from_str(course_text).map_err(|e| e.to_string())?;
    assert_eq!(course["tagLabels"]["zeta"], "Zeta");
    assert_eq!(course["tagLabels"]["alpha"], "Alpha");
    Ok(())
}

#[test]
fn version_is_written_only_when_set() -> Result<(), String> {
    let without = build(VALID_POINTS)?;
    let course: Value = serde_json::from_str(without.get("course.json").ok_or("no course.json")?)
        .map_err(|e| e.to_string())?;
    assert!(course.get("version").is_none());

    let versioned = BridgeOpts {
        version: Some(String::from("1.2")),
        ..opts()
    };
    let files = course_from_points(VALID_POINTS, &versioned)?;
    let course: Value = serde_json::from_str(files.get("course.json").ok_or("no course.json")?)
        .map_err(|e| e.to_string())?;
    assert_eq!(course["version"], "1.2");
    Ok(())
}

#[test]
fn concept_with_two_names_is_err() {
    let clash = r#"[
      {"conceptId":"zeta","conceptName":"Zeta","question":"Q1?","answer":"a","priority":"core"},
      {"conceptId":"zeta","conceptName":"Zed","question":"Q2?","answer":"b","priority":"core"}
    ]"#;
    assert!(build(clash).is_err_and(|e| e.contains("zeta") && e.contains("conceptName")));
}

#[test]
fn duplicate_concept_and_question_is_err() {
    let dup = r#"[
      {"conceptId":"zeta","conceptName":"Zeta","question":"Q?","answer":"a","priority":"core"},
      {"conceptId":"zeta","conceptName":"Zeta","question":"Q?","answer":"b","priority":"core"}
    ]"#;
    assert!(build(dup).is_err_and(|e| e.contains("duplicate")));
}

#[test]
fn empty_answer_is_err() {
    let empty = r#"[{"conceptId":"zeta","conceptName":"Zeta","question":"Q?","answer":"  ","priority":"core"}]"#;
    assert!(build(empty).is_err_and(|e| e.contains("empty answer")));
}
