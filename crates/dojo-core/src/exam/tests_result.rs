use super::*;
use crate::content::{PassMode, ScoringPart};

const PERCENT_GOLDEN: &str = r#"{
  "v": 1,
  "kind": "exam-result",
  "course": {
    "id": "ja-basics",
    "version": "1.2"
  },
  "examId": "exam-1",
  "takenAt": "2026-12-01T10:00:00Z",
  "seed": "42",
  "score": {
    "raw": 3,
    "total": 4,
    "fraction": 0.75,
    "pass": true,
    "passMark": 0.6
  },
  "items": [
    {
      "id": "q1",
      "tags": [
        "grammar"
      ],
      "correct": true,
      "ms": 1200
    },
    {
      "id": "q2",
      "tags": [
        "vocab"
      ],
      "correct": true
    },
    {
      "id": "q3",
      "tags": [
        "vocab"
      ],
      "correct": false
    },
    {
      "id": "q4",
      "tags": [
        "grammar"
      ],
      "correct": true,
      "ms": 800
    }
  ]
}
"#;

const POINTS_GOLDEN: &str = r#"{
  "v": 1,
  "kind": "exam-result",
  "course": {
    "id": "ja-basics",
    "version": "1.2"
  },
  "examId": "exam-2",
  "takenAt": "2026-12-01T11:00:00Z",
  "seed": "7",
  "score": {
    "raw": 3,
    "total": 4,
    "fraction": 0.75,
    "pass": true,
    "parts": [
      {
        "title": "Reading",
        "raw": 2,
        "total": 2,
        "points": 10,
        "pass": true
      },
      {
        "title": "Writing",
        "raw": 1,
        "total": 2,
        "points": 10,
        "pass": true
      }
    ],
    "totalPoints": 20,
    "estimate": true,
    "passMark": 0.6,
    "passPoints": 15
  },
  "items": [
    {
      "id": "q1",
      "tags": [
        "grammar"
      ],
      "correct": true,
      "ms": 1200
    },
    {
      "id": "q2",
      "tags": [
        "vocab"
      ],
      "correct": true
    },
    {
      "id": "q3",
      "tags": [
        "vocab"
      ],
      "correct": false
    },
    {
      "id": "q4",
      "tags": [
        "grammar"
      ],
      "correct": true,
      "ms": 800
    }
  ],
  "note": "Felt rushed"
}
"#;

fn course() -> CourseRef {
    CourseRef { id: "ja-basics".to_string(), version: Some("1.2".to_string()) }
}

fn items() -> Vec<ResultItem> {
    vec![
        ResultItem { id: "q1".into(), tags: vec!["grammar".into()], correct: true, ms: Some(1200) },
        ResultItem { id: "q2".into(), tags: vec!["vocab".into()], correct: true, ms: None },
        ResultItem { id: "q3".into(), tags: vec!["vocab".into()], correct: false, ms: None },
        ResultItem { id: "q4".into(), tags: vec!["grammar".into()], correct: true, ms: Some(800) },
    ]
}

fn percent_input() -> ResultInput {
    ResultInput {
        course: course(),
        exam_id: "exam-1".to_string(),
        taken_at: "2026-12-01T10:00:00Z".to_string(),
        seed: 42,
        items: items(),
        section_ranges: Vec::new(),
        scoring_parts: Vec::new(),
        pass_mark: 0.6,
        pass_points: None,
        pass_mode: PassMode::Percent,
        scaled: false,
        note: None,
    }
}

fn points_input() -> ResultInput {
    ResultInput {
        exam_id: "exam-2".to_string(),
        taken_at: "2026-12-01T11:00:00Z".to_string(),
        seed: 7,
        section_ranges: vec![
            SectionRange { title: "s1".to_string(), start: 0, count: 2 },
            SectionRange { title: "s2".to_string(), start: 2, count: 2 },
        ],
        scoring_parts: vec![
            ScoringPart {
                title: "Reading".to_string(),
                sections: vec!["s1".to_string()],
                points: 10,
                min_points: Some(5),
            },
            ScoringPart { title: "Writing".to_string(), sections: vec!["s2".to_string()], points: 20, min_points: None },
        ],
        pass_points: Some(15),
        pass_mode: PassMode::Points,
        scaled: true,
        note: Some("Felt rushed".to_string()),
        ..percent_input()
    }
}

#[test]
fn percent_exam_matches_golden() -> Result<(), String> {
    let result = build_exam_result(percent_input())?;
    assert_eq!(to_json(&result)?, PERCENT_GOLDEN);
    Ok(())
}

#[test]
fn points_exam_with_parts_matches_golden() -> Result<(), String> {
    let result = build_exam_result(points_input())?;
    assert_eq!(to_json(&result)?, POINTS_GOLDEN);
    Ok(())
}

#[test]
fn same_input_gives_identical_json() -> Result<(), String> {
    let first = to_json(&build_exam_result(points_input())?)?;
    let second = to_json(&build_exam_result(points_input())?)?;
    assert_eq!(first, second);
    Ok(())
}

#[test]
fn golden_json_parses_back_to_the_same_result() -> Result<(), String> {
    let result = build_exam_result(points_input())?;
    let parsed: ExamResult = serde_json::from_str(POINTS_GOLDEN).map_err(|e| e.to_string())?;
    assert_eq!(parsed, result);
    Ok(())
}

#[test]
fn unknown_top_level_field_is_rejected_on_parse() {
    let with_extra = PERCENT_GOLDEN.replacen("\"v\": 1,", "\"v\": 1,\n  \"bogus\": 1,", 1);
    let parsed = serde_json::from_str::<ExamResult>(&with_extra);
    assert!(parsed.is_err());
}

#[test]
fn note_of_2000_characters_is_accepted() -> Result<(), String> {
    let mut input = percent_input();
    input.note = Some("é".repeat(NOTE_MAX_CHARS));
    build_exam_result(input)?;
    Ok(())
}

#[test]
fn note_over_2000_characters_is_rejected() {
    let mut input = percent_input();
    input.note = Some("a".repeat(NOTE_MAX_CHARS + 1));
    assert!(build_exam_result(input).is_err());
}
