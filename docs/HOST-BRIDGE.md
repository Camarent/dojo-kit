# Host bridge

A host app that holds learning points (concept, question, answer) can turn them into a dojo course with the bridge, then validate it, read the SRS table, and import exam results back. The bridge example is in `examples/bridge/` (`points.json`, `course.json`, `content/points.jsonl`).

## Course fields the host sets

The host passes a `BridgeOpts` to `course_from_points`:

- `id`: course id, 1 to 48 characters of `a-z`, `0-9`, `-`, `_`, starting with `a-z` or `0-9`.
- `title`: course title.
- `uiLanguage`: language of the course UI.
- `contentLanguage`: language of the content.
- `version`: optional content version. It is written to `course.json` only when set.

The point list supplies the rest of the course.

## Point to item mapping

Each point becomes one `gap` item in `content/points.jsonl`:

- Point fields: `conceptId`, `conceptName`, `question`, `answer`, `accepted` (optional list), `priority` (`core` or `detail`), `unit` (optional). Unknown fields are rejected.
- Item `id`: `<conceptId>-<n>`, where `n` counts the points of that concept from 1.
- Item `prompt`: the `question`.
- Item `answers`: the `answer` first, then each `accepted` alternative.
- Rejected points: an empty `answer` or empty `accepted` alternative, a `conceptId` that is not slug-safe, and a repeated pair of `conceptId` and `question`.

## conceptId to tag and tagLabels

- The item `tags` list holds the `conceptId`.
- `course.json` `tagLabels` maps each `conceptId` to its `conceptName`.
- One `conceptId` with two different `conceptName` values is rejected.

## Unit to topic

The point `unit` names the topic. It becomes a course unit; without a `unit`, the point goes to the unit `main`. The course unit title equals its id.

## Priority: core or detail

- `core`: the point goes to the unit itself.
- `detail`: the point goes to the unit `<unit>-detail`, and that unit is flagged `detail`.
- A unit reached with both priorities is rejected.

## Running the bridge

1. Build the course: `dojo from-points <points.json> --out <dir> --id ID --title T [--ui-lang L] [--content-lang L] [--version V] [--force]`. It writes `course.json` and `content/points.jsonl` into `<dir>`.
2. Validate it: `dojo validate <dir>`. Fix every error before you build.

## Reading the SRS table

`dojo srs-table` prints the SRS ladder table as JSON (`srs_table_json`). A host reads it to show the review schedule without loading a course.

## Importing an exam result

`dojo exam-result <result.json> --course <course-dir> [--json]` checks a stored exam result against the course. The document layout, its fields and the check codes (for example `result_score_mismatch`) are in CONTRACT.md, section 14, "Exam result document".
