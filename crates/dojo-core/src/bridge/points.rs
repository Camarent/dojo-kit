//! Turns a list of learning points into the file set of a dojo course.
//!
//! Each point becomes one `gap` item (typed answer; `answers` = `answer` then `accepted`).
//! Core points go to their unit, detail points to the `<unit>-detail` unit flagged with `detail`.

use crate::content::ItemType;
use crate::slug::is_valid_course_id;
use serde::Deserialize;
use serde_json::{Value, json};
use std::collections::{BTreeMap, BTreeSet};

const MAIN_UNIT: &str = "main";
const DETAIL_UNIT_SUFFIX: &str = "-detail";
const COURSE_FILE: &str = "course.json";
const ITEMS_FILE: &str = "content/points.jsonl";

/// Course fields set by the host; the point list supplies the rest.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct BridgeOpts {
    pub id: String,
    pub title: String,
    pub ui_language: String,
    pub content_language: String,
    /// Course content version; written to `course.json` only when set.
    pub version: Option<String>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Deserialize)]
#[serde(rename_all = "lowercase")]
enum Priority {
    Core,
    Detail,
}

#[derive(Debug, Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
struct Point {
    concept_id: String,
    concept_name: String,
    question: String,
    answer: String,
    #[serde(default)]
    accepted: Vec<String>,
    priority: Priority,
    #[serde(default)]
    unit: Option<String>,
}

/// Builds the course file set from `points_json` (a JSON list of points).
///
/// Returns relative file name to file text: `course.json` and `content/points.jsonl`.
/// Output is deterministic: same input gives the same map. Errors name the point that failed.
pub fn course_from_points(
    points_json: &str,
    opts: &BridgeOpts,
) -> Result<BTreeMap<String, String>, String> {
    if !is_valid_course_id(&opts.id) {
        return Err(format!(
            "course id `{}` is not valid: use 1 to 48 of a-z, 0-9, `-`, `_`, starting with a-z or 0-9",
            opts.id
        ));
    }
    let points: Vec<Point> = serde_json::from_str(points_json)
        .map_err(|e| format!("points JSON is not a list of points: {e}"))?;
    if points.is_empty() {
        return Err(String::from("no points: a course needs at least one point"));
    }

    let mut seen: BTreeSet<(String, String)> = BTreeSet::new();
    let mut counts: BTreeMap<String, usize> = BTreeMap::new();
    let mut unit_priorities: BTreeMap<String, Priority> = BTreeMap::new();
    let mut tag_labels: BTreeMap<String, String> = BTreeMap::new();
    let mut items = String::new();

    for point in &points {
        check_point(point, &mut seen)?;
        let unit = unit_id(point)?;
        let count = counts.entry(point.concept_id.clone()).or_insert(0);
        *count += 1;
        let item_id = format!("{}-{count}", point.concept_id);

        let mut answers = vec![point.answer.clone()];
        answers.extend(point.accepted.iter().cloned());
        let item = json!({
            "id": item_id,
            "type": ItemType::Gap.as_str(),
            "unit": unit,
            "tags": [point.concept_id],
            "prompt": point.question,
            "answers": answers,
        });
        items.push_str(
            &serde_json::to_string(&item)
                .map_err(|e| format!("cannot encode point `{item_id}`: {e}"))?,
        );
        items.push('\n');

        match tag_labels.get(&point.concept_id) {
            Some(name) if *name != point.concept_name => {
                return Err(format!(
                    "conceptId `{}` has two conceptName values: `{name}` and `{}`",
                    point.concept_id, point.concept_name
                ));
            }
            Some(_) => {}
            None => {
                tag_labels.insert(point.concept_id.clone(), point.concept_name.clone());
            }
        }
        match unit_priorities.get(&unit) {
            Some(priority) if *priority != point.priority => {
                return Err(format!(
                    "unit `{unit}` is reached with both core and detail priority"
                ));
            }
            Some(_) => {}
            None => {
                unit_priorities.insert(unit, point.priority);
            }
        }
    }
    let units: Vec<Value> = unit_priorities
        .iter()
        .map(|(id, priority)| unit_json(id, *priority))
        .collect();

    let mut course = json!({
        "id": opts.id,
        "title": opts.title,
        "uiLanguage": opts.ui_language,
        "contentLanguage": opts.content_language,
        "units": units,
        "tagLabels": tag_labels,
    });
    if let (Some(version), Some(map)) = (&opts.version, course.as_object_mut()) {
        map.insert(String::from("version"), Value::String(version.clone()));
    }
    let course_text = serde_json::to_string_pretty(&course)
        .map_err(|e| format!("cannot encode course `{}`: {e}", opts.id))?;

    let mut files = BTreeMap::new();
    files.insert(String::from(COURSE_FILE), format!("{course_text}\n"));
    files.insert(String::from(ITEMS_FILE), items);
    Ok(files)
}

/// Rejects a point the course cannot hold: bad concept id, empty answer, or a repeated concept and question.
fn check_point(point: &Point, seen: &mut BTreeSet<(String, String)>) -> Result<(), String> {
    if !is_valid_course_id(&point.concept_id) {
        return Err(format!(
            "conceptId `{}` is not slug-safe: use a-z, 0-9, `-`, `_`",
            point.concept_id
        ));
    }
    if point.answer.trim().is_empty() || point.accepted.iter().any(|a| a.trim().is_empty()) {
        return Err(format!(
            "point `{}` has an empty answer or accepted alternative",
            point.concept_id
        ));
    }
    if !seen.insert((point.concept_id.clone(), point.question.clone())) {
        return Err(format!(
            "duplicate point: conceptId `{}` with question `{}`",
            point.concept_id, point.question
        ));
    }
    Ok(())
}

/// Unit a point lands in: its own unit (or `main`), with a `-detail` suffix for detail priority.
fn unit_id(point: &Point) -> Result<String, String> {
    let base = point.unit.as_deref().unwrap_or(MAIN_UNIT);
    if !is_valid_course_id(base) {
        return Err(format!(
            "unit `{base}` of point `{}` is not slug-safe",
            point.concept_id
        ));
    }
    Ok(match point.priority {
        Priority::Core => base.to_string(),
        Priority::Detail => format!("{base}{DETAIL_UNIT_SUFFIX}"),
    })
}

fn unit_json(id: &str, priority: Priority) -> Value {
    match priority {
        Priority::Core => json!({ "id": id, "title": id }),
        Priority::Detail => json!({ "id": id, "title": id, "detail": {} }),
    }
}
