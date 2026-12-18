use schemars::JsonSchema;
use serde::{Deserialize, Serialize};

use super::sample::SectionRange;
use super::score::{score, score_with_parts, PartsInput, Score};
use crate::content::{PassMode, ScoringPart};

/// Version of the exam-result JSON layout written in `ExamResult::v`.
pub const EXAM_RESULT_VERSION: i64 = 1;

/// Value of `ExamResult::kind`.
pub const EXAM_RESULT_KIND: &str = "exam-result";

/// Longest accepted `note`, counted in characters.
pub const NOTE_MAX_CHARS: usize = 2000;

/// Stored record of one finished exam attempt.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, JsonSchema)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct ExamResult {
    /// Layout version, see `EXAM_RESULT_VERSION`.
    pub v: i64,
    /// Record kind, see `EXAM_RESULT_KIND`.
    #[schemars(extend("enum" = ["exam-result"]))]
    pub kind: String,
    /// Course the exam belongs to.
    pub course: CourseRef,
    /// Exam id.
    pub exam_id: String,
    /// Time the attempt was finished (ISO 8601, UTC, ends with `Z`).
    pub taken_at: String,
    /// Decimal string of the u64 sampler seed.
    pub seed: String,
    /// Score of the attempt.
    pub score: ResultScore,
    /// One entry per sampled item, in sample order.
    pub items: Vec<ResultItem>,
    /// Free text from the learner, at most `NOTE_MAX_CHARS` characters.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub note: Option<String>,
}

/// Course reference of an exam result.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct CourseRef {
    pub id: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub version: Option<String>,
}

/// Score of an exam result: the `Score` fields plus the pass rule that was applied.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, JsonSchema)]
#[serde(rename_all = "camelCase")]
pub struct ResultScore {
    #[serde(flatten)]
    pub score: Score,
    pub pass_mark: f64,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub pass_points: Option<i64>,
}

/// One sampled item of an exam result.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct ResultItem {
    pub id: String,
    pub tags: Vec<String>,
    pub correct: bool,
    /// Response time in milliseconds, when measured.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub ms: Option<u64>,
}

/// Everything `build_exam_result` needs to score an attempt.
#[derive(Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct ResultInput {
    pub course: CourseRef,
    pub exam_id: String,
    pub taken_at: String,
    pub seed: u64,
    /// All sampled items in sample order; an unanswered item is `correct: false`.
    /// The exam size is `items.len()`.
    pub items: Vec<ResultItem>,
    pub section_ranges: Vec<SectionRange>,
    pub scoring_parts: Vec<ScoringPart>,
    pub pass_mark: f64,
    pub pass_points: Option<i64>,
    pub pass_mode: PassMode,
    pub scaled: bool,
    pub note: Option<String>,
}

/// Scores an attempt and builds its result record.
/// Uses `score_with_parts` when there are scoring parts, `score` otherwise.
/// Errors when `note` is longer than `NOTE_MAX_CHARS` characters, or when the scoring parts are invalid.
pub fn build_exam_result(input: ResultInput) -> Result<ExamResult, String> {
    if let Some(note) = &input.note {
        let chars = note.chars().count();
        if chars > NOTE_MAX_CHARS {
            return Err(format!("note has {chars} characters; the limit is {NOTE_MAX_CHARS}"));
        }
    }
    let results: Vec<(String, bool)> = input.items.iter().map(|item| (item.id.clone(), item.correct)).collect();
    let total = results.len();
    let base = if input.scoring_parts.is_empty() {
        score(&results, total, input.pass_mark)
    } else {
        let parts_input = PartsInput {
            section_ranges: &input.section_ranges,
            scoring_parts: &input.scoring_parts,
            pass_points: input.pass_points,
            pass_mode: input.pass_mode,
            scaled: input.scaled,
        };
        score_with_parts(&results, total, input.pass_mark, parts_input)?
    };
    Ok(ExamResult {
        v: EXAM_RESULT_VERSION,
        kind: EXAM_RESULT_KIND.to_string(),
        course: input.course,
        exam_id: input.exam_id,
        taken_at: input.taken_at,
        seed: input.seed.to_string(),
        score: ResultScore { score: base, pass_mark: input.pass_mark, pass_points: input.pass_points },
        items: input.items,
        note: input.note,
    })
}

/// Pretty JSON of a result: 2-space indent, keys in struct order, trailing newline.
pub fn to_json(result: &ExamResult) -> Result<String, String> {
    let mut out = serde_json::to_string_pretty(result).map_err(|e| e.to_string())?;
    out.push('\n');
    Ok(out)
}

#[cfg(test)]
#[path = "tests_result.rs"]
mod tests;
