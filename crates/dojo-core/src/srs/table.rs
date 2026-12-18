use super::config::KNOWN_DISTINCT_DEFAULT;
use super::{COURSE_DEFAULT_DROP, DAY, DEFAULT_LADDER, LEGACY_VECTOR_DROP};
use serde_json::{Value, json};

/// SRS ladder and drop constants as one JSON document (`v: 1`, intervals in milliseconds).
/// Every value is read from the consts it names; nothing is redefined here.
pub fn srs_table_json() -> Value {
    let rungs: Vec<Value> = DEFAULT_LADDER
        .iter()
        .enumerate()
        .map(|(stage, &interval_ms)| {
            json!({"stage": stage, "intervalMs": interval_ms, "intervalDays": interval_ms / DAY})
        })
        .collect();
    json!({
        "v": 1,
        "unit": "ms",
        "ladder": DEFAULT_LADDER,
        "rungs": rungs,
        "drop": {"legacyVector": LEGACY_VECTOR_DROP, "courseDefault": COURSE_DEFAULT_DROP},
        "knownDistinct": KNOWN_DISTINCT_DEFAULT,
    })
}
