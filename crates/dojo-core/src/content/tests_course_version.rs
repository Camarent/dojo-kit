use super::Course;
use crate::content::parse_course;

const WITHOUT_VERSION: &str =
    r#"{"id":"c","title":"C","uiLanguage":"en","units":[{"id":"u1","title":"U1"}]}"#;
const WITH_VERSION: &str =
    r#"{"id":"c","title":"C","uiLanguage":"en","version":"2.1","units":[{"id":"u1","title":"U1"}]}"#;

fn parse(text: &str) -> Result<Course, String> {
    parse_course(text).map_err(|errors| format!("{errors:?}"))
}

#[test]
fn course_version_roundtrip() -> Result<(), String> {
    let with = parse(WITH_VERSION)?;
    assert_eq!(with.version.as_deref(), Some("2.1"));
    let with_json = serde_json::to_value(&with).map_err(|e| e.to_string())?;
    assert_eq!(with_json["version"], "2.1");

    let without = parse(WITHOUT_VERSION)?;
    assert_eq!(without.version, None);
    let without_json = serde_json::to_value(&without).map_err(|e| e.to_string())?;
    assert!(without_json.get("version").is_none());
    Ok(())
}
