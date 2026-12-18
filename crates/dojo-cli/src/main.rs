#![cfg_attr(not(test), deny(clippy::unwrap_used, clippy::expect_used, clippy::panic))]
#![cfg_attr(not(test), warn(clippy::indexing_slicing))]
mod build;
mod cmd;
mod course_files;
mod modules;

use cmd::{add::run_add, build::run_build, exam_result::run_exam_result, from_points::run_from_points, import_progress::run_import_progress, init::run_init, lock::run_lock, next_id::run_next_id, srs_table::run_srs_table, stats::run_stats, topic_stats::run_topic_stats, validate::run_validate};
use course_files::{load, read, CourseFiles};
use dojo_core::schema;
use dojo_core::validate::{Diagnostic, Severity, ValidatorModule, all_codes};
use std::fs;
use std::path::Path;
use std::process::ExitCode;


pub(crate) const USAGE: &str = "usage: dojo schema (--out <dir> | --brief)\n       dojo validate <course-dir> [--json] [--strict] [--no-checks] [--web <dir>]\n\
       dojo lock <course-dir>\n\
       dojo build <course-dir> [--out <dir>] [--wasm <file>] [--web <dir>] [--strict]\n\
       dojo init <course-id> [--title T] [--ui LANG] [--content-lang LANG] [--workspace DIR]\n\
       dojo stats <course-dir> [--json]\n\
       dojo srs-table\n\
       dojo topic-stats <course-dir> --progress <file> [--changed-since ISO] --json\n\
       dojo exam-result <result.json> --course <course-dir> [--json]\n\
       dojo next-id <course-dir> <prefix> [--count N]\n\
       dojo add <course-dir> <unit-id> [--file F] [--dry-run]\n\
       dojo import-progress <old.json> --map <id-map.json> --course <dir> [--out <file>] [--write] [--now <ISO>]\n\
       dojo from-points <points.json> --out <dir> --id ID --title T [--ui-lang L] [--content-lang L] [--version V] [--force]";

fn write_schemas(dir: &Path) -> std::io::Result<()> {
    fs::create_dir_all(dir)?;
    fs::write(dir.join("course.schema.json"), schema::pretty(&schema::course_schema()))?;
    fs::write(dir.join("item.schema.json"), schema::pretty(&schema::item_schema()))?;
    fs::write(dir.join("topic-stats.schema.json"), schema::pretty(&schema::topic_stats_schema()))?;
    fs::write(dir.join("exam-result.schema.json"), schema::pretty(&schema::exam_result_schema()))
}

fn run(args: &[String]) -> Result<u8, String> {
    match args {
        [cmd, flag] if cmd == "schema" && flag == "--brief" => {
            let validators: Vec<Box<dyn ValidatorModule>> = dojo_modules::ids().iter().filter_map(|id| dojo_modules::validator(id)).collect();
            print!("{}", schema::brief_with_codes(&all_codes(&validators)));
            Ok(0)
        }
        [cmd, flag, dir] if cmd == "schema" && flag == "--out" => {
            write_schemas(Path::new(dir)).map_err(|e| format!("cannot write schema to {dir}: {e}"))?;
            Ok(0)
        }
        [cmd, rest @ ..] if cmd == "validate" => run_validate(rest),
        [cmd, rest @ ..] if cmd == "lock" => run_lock(rest),
        [cmd, rest @ ..] if cmd == "build" => run_build(rest),
        [cmd, rest @ ..] if cmd == "init" => run_init(rest),
        [cmd, rest @ ..] if cmd == "stats" => run_stats(rest),
        [cmd, rest @ ..] if cmd == "topic-stats" => run_topic_stats(rest),
        [cmd, rest @ ..] if cmd == "exam-result" => run_exam_result(rest),
        [cmd, rest @ ..] if cmd == "next-id" => run_next_id(rest),
        [cmd, rest @ ..] if cmd == "add" => run_add(rest),
        [cmd, rest @ ..] if cmd == "import-progress" => run_import_progress(rest),
        [cmd, rest @ ..] if cmd == "from-points" => run_from_points(rest),
        [cmd, rest @ ..] if cmd == "srs-table" => run_srs_table(rest),
        _ => Err(USAGE.to_string()),
    }
}

fn main() -> ExitCode {
    let args: Vec<String> = std::env::args().skip(1).collect();
    match run(&args) {
        Ok(code) => ExitCode::from(code),
        Err(msg) => {
            eprintln!("{msg}");
            ExitCode::from(2)
        }
    }
}
