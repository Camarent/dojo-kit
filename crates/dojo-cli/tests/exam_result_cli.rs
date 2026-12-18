//! Tests for the exam-result subcommand: the binary checks a stored result against the demo course.

mod common;

use common::TempDir;
use serde_json::Value;
use std::fs;
use std::path::{Path, PathBuf};
use std::process::{Command, Output};

fn demo_dir() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../examples/demo")
}

fn fixture() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("tests/fixtures/exam-result/ok.json")
}

fn exam_result(args: &[&str]) -> std::io::Result<Output> {
    Command::new(env!("CARGO_BIN_EXE_dojo")).arg("exam-result").args(args).output()
}

fn run_against_demo(result: &Path, extra: &[&str]) -> std::io::Result<Output> {
    let result = result.to_string_lossy().into_owned();
    let course = demo_dir().to_string_lossy().into_owned();
    let mut args = vec![result.as_str(), "--course", course.as_str()];
    args.extend_from_slice(extra);
    exam_result(&args)
}

#[test]
fn valid_result_exits_zero_and_prints_summary() -> std::io::Result<()> {
    let out = run_against_demo(&fixture(), &[])?;
    let text = String::from_utf8_lossy(&out.stdout);
    assert_eq!(out.status.code(), Some(0), "{}", String::from_utf8_lossy(&out.stderr));
    assert!(text.contains("score: 3 of 4 correct (75%), pass, pass mark 70%"), "{text}");
    Ok(())
}

#[test]
fn tampered_raw_exits_one_with_score_mismatch() -> std::io::Result<()> {
    let dir = TempDir::new("dojo-exam-result-tamper")?;
    let text = fs::read_to_string(fixture())?;
    let tampered = text.replacen("\"raw\": 3,", "\"raw\": 4,", 1);
    assert_ne!(tampered, text, "fixture no longer holds the raw count to tamper");
    let path = dir.join("tampered.json");
    fs::write(&path, tampered)?;
    let out = run_against_demo(&path, &["--json"])?;
    assert_eq!(out.status.code(), Some(1), "{}", String::from_utf8_lossy(&out.stderr));
    let report: Value = serde_json::from_slice(&out.stdout).map_err(std::io::Error::other)?;
    assert_eq!(report["ok"], Value::Bool(false), "{report}");
    assert_eq!(report["diagnostics"][0]["code"], "result_score_mismatch", "{report}");
    Ok(())
}

#[test]
fn valid_result_json_carries_score_and_ok() -> std::io::Result<()> {
    let out = run_against_demo(&fixture(), &["--json"])?;
    assert_eq!(out.status.code(), Some(0), "{}", String::from_utf8_lossy(&out.stderr));
    let report: Value = serde_json::from_slice(&out.stdout).map_err(std::io::Error::other)?;
    assert_eq!(report["ok"], Value::Bool(true), "{report}");
    assert_eq!(report["score"]["raw"], 3, "{report}");
    assert_eq!(report["score"]["passMark"], 0.7, "{report}");
    Ok(())
}

#[test]
fn missing_result_file_exits_two() -> std::io::Result<()> {
    let dir = TempDir::new("dojo-exam-result-missing")?;
    let out = run_against_demo(&dir.join("absent.json"), &[])?;
    assert_eq!(out.status.code(), Some(2));
    assert!(String::from_utf8_lossy(&out.stderr).contains("absent.json"));
    Ok(())
}
