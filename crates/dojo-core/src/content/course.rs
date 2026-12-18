use crate::check::Normalize;
use schemars::JsonSchema;
use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;

#[cfg(test)]
#[path = "tests_course_version.rs"]
mod tests_course_version;

pub use super::srs_config::{SrsConfig, SrsScope};
use super::{AudioConfig, ItemType, NewOrder, SpeechConfig, TimerConfig, TopicsConfig};

/// One exam section: how many items to draw and from where. `None` filters match everything.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct Section {
    pub title: String,
    pub count: usize,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub units: Option<Vec<String>>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub tags: Option<Vec<String>>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub types: Option<Vec<String>>,
}

/// A unit of a course.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct Unit {
    pub id: String,
    pub title: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub new_per_day: Option<i64>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub srs: Option<SrsConfig>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub placement: Option<bool>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub new_order: Option<NewOrder>,
    /// Exam-only items. Exams take these first and fill up from shared units; training, daily, practice and placement prefer shared items and use these only when the queue would otherwise be empty.
    #[serde(default, skip_serializing_if = "Option::is_none", rename = "examOnly")]
    pub exam_only: Option<bool>,
    /// Declarative detail rendering config from item.meta for this unit.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub detail: Option<DetailConfig>,
    /// Per-question timer settings; overrides course.timer if present.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub timer: Option<TimerConfig>,
}

/// Course plugin configuration: build-time JS/CSS to be inlined into the output.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct Plugins {
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub scripts: Vec<String>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub styles: Vec<String>,
}

/// One external course check: `script` is a path relative to the course dir.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct CourseCheck {
    pub id: String,
    pub script: String,
}

/// Placement test configuration.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, JsonSchema)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct PlacementConfig {
    #[serde(default = "default_per_unit", skip_serializing_if = "is_default")]
    pub per_unit: u32,
    #[serde(default = "default_mode")]
    pub mode: String,
}

impl Default for PlacementConfig {
    fn default() -> Self {
        Self {
            per_unit: 5,
            mode: String::from("check"),
        }
    }
}

fn default_per_unit() -> u32 {
    5
}

fn is_default(v: &u32) -> bool {
    *v == 5
}

fn default_mode() -> String {
    String::from("check")
}

/// New order for groups: file order or random.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(rename_all = "lowercase")]
pub enum GroupNewOrder {
    File,
    Random,
}

/// A group of units for daily new item caps.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct Group {
    pub id: String,
    pub title: String,
    pub units: Vec<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub new_per_day: Option<u32>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub new_order: Option<GroupNewOrder>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub extra_new: Option<bool>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub extra_tags: Vec<String>,
}

/// A progress bar configuration.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct Bar {
    pub title: String,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub units: Vec<String>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub tags: Vec<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub learned_stage: Option<i64>,
}

/// One timing group that may span several sections.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct TimingGroup {
    pub sections: Vec<String>,
    pub minutes: u32,
}

/// One scoring part: a set of sections contributing to a score bucket.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, JsonSchema)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct ScoringPart {
    pub title: String,
    pub sections: Vec<String>,
    pub points: u32,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub min_points: Option<u32>,
}

/// Pass mode: percent or points.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(rename_all = "lowercase")]
pub enum PassMode {
    Percent,
    Points,
}

/// Pass basis: official or author.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(rename_all = "lowercase")]
pub enum PassBasis {
    Official,
    Author,
}

/// Pass rule for exam scoring.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, JsonSchema)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct PassRule {
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub mode: Option<PassMode>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub basis: Option<PassBasis>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub source: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub scaled: Option<bool>,
}

/// Mock exam settings; `pass_mark` is the passing fraction of correct answers in 0..=1.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, JsonSchema)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct ExamConfig {
    /// Exam id. Required in exams[] (validator `bad_id` when missing); the legacy single exam (course.exam) is always id "default".
    #[serde(default, skip_serializing_if = "String::is_empty")]
    pub id: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub title: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub minutes: Option<u32>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub pass_mark: Option<f64>,
    pub sections: Vec<Section>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub timing: Option<Vec<TimingGroup>>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub scoring: Vec<ScoringPart>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub pass_points: Option<i64>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub note: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub pass: Option<PassRule>,
}

/// `course.ruby`: which kanji need no reading. The skip set = Han characters of `skip` plus the Han characters of the string at item path `skipKey` (default `meta.kanji`) of every item tagged `skipTag`. A `{base|reading}` whose Han characters are all in the set renders as bare `base`; other ruby keeps its reading.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct RubyConfig {
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub skip: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub skip_tag: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub skip_key: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub dict_keys: Option<Vec<String>>,
    /// Word -> reading pairs known at build time (`{base|reading}` source); merged into the browser dict.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub dict: Option<BTreeMap<String, String>>,
    /// Items with any of these tags are kanji-drill items: exempt from the ruby checks (the headword stays bare).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub drill_tags: Option<Vec<String>>,
    /// Units whose items are kanji-drill items (same exemption as `drillTags`).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub drill_units: Option<Vec<String>>,
    /// Opt-in (default false): warn `ruby_on_skip_kanji` / `ruby_missing` on question prompt and options against the skip set.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub check_questions: Option<bool>,
    /// Opt-in (default false): error `ruby_missing` on answer texts (gap `answers` and `retry`, cloze blank alternatives) and on choice/multi options.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub check_answers: Option<bool>,
}

/// Contents of `course.json`.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, JsonSchema)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct Course {
    pub id: String,
    pub title: String,
    pub ui_language: String,
    /// Course content version, free text. Absent = no version declared.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub version: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub content_language: Option<String>,
    #[schemars(length(min = 1))]
    pub units: Vec<Unit>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub types: Option<Vec<ItemType>>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub srs: Option<SrsConfig>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub srs_by_type: Option<BTreeMap<String, SrsConfig>>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub exam: Option<ExamConfig>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub exams: Vec<ExamConfig>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub storage: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub plugins: Option<Plugins>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub checks: Vec<CourseCheck>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub markup: Option<String>,
    /// Script names (`non-latin`, `han`, `hiragana`, `katakana`, `cyrillic`, `greek`, `arabic`, `hebrew`, `hangul`, `devanagari`, `thai`): typed answers in these scripts are blocked while the input holds Latin letters.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub input_script: Option<Vec<String>>,
    /// Small caption above the question: key = item tag or item type (first matching tag, then type), value = caption text. Absent = the built-in caption for the type.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub captions: Option<BTreeMap<String, String>>,
    /// Ruby (`{base|reading}`) display options: readings over kanji in the skip set are not shown.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub ruby: Option<RubyConfig>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub normalize: Option<Normalize>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub speech: Option<SpeechConfig>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub placement: Option<PlacementConfig>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub new_order: Option<NewOrder>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub scripts: Vec<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub allow_override: Option<bool>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub intro_new: Option<bool>,
    #[serde(default, skip_serializing_if = "Option::is_none", rename = "dontKnow")]
    pub dont_know: Option<bool>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub learned_stage: Option<i64>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub groups: Vec<Group>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub bars: Vec<Bar>,
    /// Display labels for tags (e.g. `{"tag-a": "Tag A"}`); a tag without a label is shown uppercased.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub tag_labels: Option<BTreeMap<String, TagLabel>>,
    /// Declarative detail rendering config from item.meta (per-course default).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub detail: Option<DetailConfig>,
    /// Kanji/Han breakdown config: dotted paths into item for key, meaning, and readings.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub breakdown: Option<BreakdownConfig>,
    /// Audio configuration: manifest path and optional base URL.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub audio: Option<AudioConfig>,
    /// Default per-question timer settings for the course.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub timer: Option<TimerConfig>,
    /// Whether to track confusions (wrong answer patterns) in progress records.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub confusions: Option<bool>,
    /// Optional module ids this course enables; absent or empty = no optional modules.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub modules: Vec<String>,
    /// Topics config: groups items of the listed units into topics and asks one item per topic per session.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub topics: Option<TopicsConfig>,
    /// Session builder settings; absent = every default of `session::SessionConfig`.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub session: Option<SessionSettings>,
    /// Validator settings; absent = every default of the validator.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub validate: Option<ValidateConfig>,
}

/// Validator settings from `course.json` `validate`.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct ValidateConfig {
    /// `meta.kind` values of intro cards skipped by the pre-answer leak check; absent = `["kanji", "word"]`, `[]` = none skipped.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub preanswer_exempt_kinds: Option<Vec<String>>,
}

/// How the session size is chosen: `auto` from the time budget, `manual` from `sessionCap`.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(rename_all = "lowercase")]
pub enum SessionMode {
    #[default]
    Auto,
    Manual,
}

/// `course.json` `session:{...}` block; every key optional, defaults live in `session::SessionConfig`.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct SessionSettings {
    /// Question kinds in session order: `weak`, `new`, `due`.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub session_mix: Option<Vec<String>>,
    /// Maximum questions per unit in one session.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub per_unit_max: Option<u32>,
    /// Maximum repeats of one question in one session.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub repeat_max: Option<u32>,
    /// `auto` sizes the session from `dailyMinutes`; `manual` uses `sessionCap`.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub session_mode: Option<SessionMode>,
    /// Manual session size; 0 = unlimited.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub session_cap: Option<u32>,
    /// Study minutes per day used by `auto` sizing.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub daily_minutes: Option<u32>,
    /// Upper bound of an `auto` session size.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub session_max: Option<u32>,
    /// Seconds per answer used when no answer timing is recorded yet.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub sec_per_answer: Option<u32>,
    /// Days before the exam kept free of new units for review.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub review_days: Option<u32>,
    /// Other distinct questions that must be answered right before a question leaves the queue.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub known_distinct: Option<i64>,
}

/// Kanji/Han breakdown configuration for kanjiIndex/kanjiBreakdown.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct BreakdownConfig {
    /// Dot-separated path into item.meta for the kanji character (e.g., "meta.kanji").
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub key: Option<String>,
    /// Dot-separated path into item.meta for the meaning (e.g., "meta.ru").
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub meaning: Option<String>,
    /// Array of dot-separated paths into item.meta for readings (e.g., ["meta.on", "meta.kun"]).
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub readings: Vec<String>,
}

/// A tag's display metadata: a plain label string, or an object with an optional label and `kind` (`public` or `internal`).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(untagged)]
pub enum TagLabel {
    Text(String),
    Detail(TagLabelDetail),
}

/// Object form of a tag label.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct TagLabelDetail {
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub label: Option<String>,
    /// `public` (default) or `internal` (hidden from the catalog tag chips).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub kind: Option<String>,
}

/// A single detail field configuration.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct DetailField {
    /// Dot-separated path into item.meta (e.g., "meta.meaning" or "meta.readings.kanji").
    pub key: String,
    /// Display label for the field.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub label: Option<String>,
    /// i18n key for the label (used when `label` is absent).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub label_key: Option<String>,
    /// Field type: "text" (default), "list", "objects", "table", or "pairs".
    #[serde(default, skip_serializing_if = "Option::is_none", rename = "type")]
    pub r#type: Option<String>,
    /// Nested fields for objects type.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub fields: Option<Vec<DetailField>>,
    /// Two entry keys (left, right) for the "pairs" type; defaults to `a` and `b`.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub keys: Option<Vec<String>>,
}

/// Detail configuration for declarative rendering from item.meta.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct DetailConfig {
    /// List of detail fields to render.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub fields: Vec<DetailField>,
    /// Dotted path into item for the header glyph.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub glyph: Option<String>,
}
