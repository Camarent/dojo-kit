//! Tests for the from-points subcommand: the binary turns a points list into a course folder.

mod common;

use common::TempDir;
use std::fs;
use std::path::{Path, PathBuf};
use std::process::{Command, Output};

const POINTS: &str = r#"[
  {"conceptId":"ownership","conceptName":"Ownership","question":"What frees memory?","answer":"drop","priority":"core"},
  {"conceptId":"borrowing","conceptName":"Borrowing","question":"Two mutable refs?","answer":"no","accepted":["never"],"priority":"detail","unit":"rules"}
]"#;

fn from_points(args: &[&str]) -> std::io::Result<Output> {
    Command::new(env!("CARGO_BIN_EXE_dojo")).arg("from-points").args(args).output()
}

fn write_points(dir: &Path, text: &str) -> std::io::Result<PathBuf> {
    let path = dir.join("points.json");
    fs::write(&path, text)?;
    Ok(path)
}

fn run_ok(points: &Path, out: &Path) -> std::io::Result<Output> {
    let points = points.to_string_lossy().into_owned();
    let out = out.to_string_lossy().into_owned();
    from_points(&[points.as_str(), "--out", out.as_str(), "--id", "demo-course", "--title", "Demo"])
}

fn read_files(dir: &Path) -> std::io::Result<Vec<(String, Vec<u8>)>> {
    let mut files = Vec::new();
    for rel in ["course.json", "content/points.jsonl"] {
        files.push((rel.to_string(), fs::read(dir.join(rel))?));
    }
    Ok(files)
}

#[test]
fn two_runs_into_two_dirs_give_identical_bytes() -> std::io::Result<()> {
    let work = TempDir::new("from-points-bytes")?;
    let points = write_points(&work, POINTS)?;
    let first = work.join("first");
    let second = work.join("second");
    assert_eq!(run_ok(&points, &first)?.status.code(), Some(0));
    assert_eq!(run_ok(&points, &second)?.status.code(), Some(0));
    assert_eq!(read_files(&first)?, read_files(&second)?);
    Ok(())
}

#[test]
fn output_passes_strict_validate() -> std::io::Result<()> {
    let work = TempDir::new("from-points-validate")?;
    let points = write_points(&work, POINTS)?;
    let out = work.join("course");
    assert_eq!(run_ok(&points, &out)?.status.code(), Some(0));
    let out_arg = out.to_string_lossy().into_owned();
    let check = Command::new(env!("CARGO_BIN_EXE_dojo")).args(["validate", out_arg.as_str(), "--strict"]).output()?;
    assert_eq!(check.status.code(), Some(0), "{}", String::from_utf8_lossy(&check.stdout));
    Ok(())
}

#[test]
fn bad_points_exit_two_and_leave_no_folder() -> std::io::Result<()> {
    let work = TempDir::new("from-points-bad")?;
    let points = write_points(&work, r#"[{"conceptId":"Bad Id","conceptName":"x","question":"q","answer":"a","priority":"core"}]"#)?;
    let out = work.join("course");
    let result = run_ok(&points, &out)?;
    assert_eq!(result.status.code(), Some(2));
    assert!(!out.exists(), "a failed run must not create the output folder");
    assert!(fs::read_dir(&*work)?.count() == 1, "a failed run must leave no staging folder");
    Ok(())
}

#[test]
fn non_empty_out_is_refused_without_force() -> std::io::Result<()> {
    let work = TempDir::new("from-points-refuse")?;
    let points = write_points(&work, POINTS)?;
    let out = work.join("course");
    fs::create_dir_all(&out)?;
    fs::write(out.join("keep.txt"), "mine")?;
    let result = run_ok(&points, &out)?;
    assert_eq!(result.status.code(), Some(2));
    assert_eq!(fs::read_to_string(out.join("keep.txt"))?, "mine");
    Ok(())
}

#[test]
fn force_replaces_non_empty_out() -> std::io::Result<()> {
    let work = TempDir::new("from-points-force")?;
    let points = write_points(&work, POINTS)?;
    let out = work.join("course");
    fs::create_dir_all(&out)?;
    fs::write(out.join("course.json"), "{}")?;
    fs::write(out.join("old.txt"), "old")?;
    let points_arg = points.to_string_lossy().into_owned();
    let out_arg = out.to_string_lossy().into_owned();
    let result = from_points(&[
        points_arg.as_str(),
        "--out",
        out_arg.as_str(),
        "--id",
        "demo-course",
        "--title",
        "Demo",
        "--force",
    ])?;
    assert_eq!(result.status.code(), Some(0));
    assert!(!out.join("old.txt").exists());
    assert!(out.join("course.json").is_file());
    Ok(())
}

/// Runs `from-points --force --out <out>` with `dir` as the working dir.
fn force_in(dir: &Path, points: &Path, out: &Path) -> std::io::Result<Output> {
    let points = points.to_string_lossy().into_owned();
    let out = out.to_string_lossy().into_owned();
    Command::new(env!("CARGO_BIN_EXE_dojo"))
        .current_dir(dir)
        .arg("from-points")
        .args([
            points.as_str(),
            "--out",
            out.as_str(),
            "--id",
            "demo-course",
            "--title",
            "Demo",
            "--force",
        ])
        .output()
}

#[test]
fn force_refuses_out_that_is_the_working_dir() -> std::io::Result<()> {
    let work = TempDir::new("from-points-cwd")?;
    let points = write_points(&work, POINTS)?;
    fs::write(work.join("course.json"), "{}")?;
    let result = force_in(&work, &points, &work)?;
    assert_eq!(result.status.code(), Some(2));
    assert!(
        work.join("course.json").is_file(),
        "the working dir must not be deleted"
    );
    Ok(())
}

#[test]
fn force_refuses_out_that_is_an_ancestor_of_the_working_dir() -> std::io::Result<()> {
    let work = TempDir::new("from-points-ancestor")?;
    let points = write_points(&work, POINTS)?;
    fs::write(work.join("course.json"), "{}")?;
    let inner = work.join("inner");
    fs::create_dir_all(&inner)?;
    fs::write(inner.join("keep.txt"), "mine")?;
    let result = force_in(&inner, &points, &work)?;
    assert_eq!(result.status.code(), Some(2));
    assert_eq!(fs::read_to_string(inner.join("keep.txt"))?, "mine");
    Ok(())
}

#[test]
fn force_refuses_non_empty_out_without_course_file() -> std::io::Result<()> {
    let work = TempDir::new("from-points-no-course")?;
    let points = write_points(&work, POINTS)?;
    let out = work.join("course");
    fs::create_dir_all(&out)?;
    fs::write(out.join("keep.txt"), "mine")?;
    let result = force_in(&work, &points, &out)?;
    assert_eq!(result.status.code(), Some(2));
    assert_eq!(fs::read_to_string(out.join("keep.txt"))?, "mine");
    Ok(())
}

#[test]
fn force_replaces_out_that_holds_a_course_file() -> std::io::Result<()> {
    let work = TempDir::new("from-points-decoy")?;
    let points = write_points(&work, POINTS)?;
    let out = work.join("course");
    fs::create_dir_all(&out)?;
    fs::write(out.join("course.json"), "{}")?;
    let result = force_in(&work, &points, &out)?;
    assert_eq!(result.status.code(), Some(0));
    assert!(out.join("content/points.jsonl").is_file());
    Ok(())
}

#[test]
fn written_files_hold_no_machine_path() -> std::io::Result<()> {
    let work = TempDir::new("from-points-path")?;
    let points = write_points(&work, POINTS)?;
    let out = work.join("course");
    assert_eq!(run_ok(&points, &out)?.status.code(), Some(0));
    let work_text = work.to_string_lossy().into_owned();
    for (rel, bytes) in read_files(&out)? {
        let text = String::from_utf8_lossy(&bytes);
        assert!(!text.contains(&work_text), "{rel} holds the machine path");
    }
    Ok(())
}
