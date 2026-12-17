mod common;

use std::process::Command;

fn next_id(prefix: &str) -> std::io::Result<std::process::Output> {
    let dir = demo_dir();
    Command::new(env!("CARGO_BIN_EXE_dojo"))
        .args(["next-id", &dir, prefix])
        .output()
}

fn demo_dir() -> String {
    format!("{}/../../examples/demo", env!("CARGO_MANIFEST_DIR"))
}

#[test]
fn exam_result_non_json_fails_without_panic() -> std::io::Result<()> {
    let dir = common::TempDir::new("dojo-panics-exam-result")?;
    let path = dir.join("result.json");
    std::fs::write(&path, "this is not json")?;
    let out = Command::new(env!("CARGO_BIN_EXE_dojo"))
        .args(["exam-result", &path.to_string_lossy(), "--course", &demo_dir()])
        .output()?;
    let err = String::from_utf8_lossy(&out.stderr);
    assert!(!out.status.success());
    assert!(!err.contains("panicked"), "{err}");
    assert!(err.contains("invalid exam result"), "{err}");
    Ok(())
}

fn assert_clean_failure(prefix: &str, msg: &str) -> std::io::Result<()> {
    let out = next_id(prefix)?;
    let err = String::from_utf8_lossy(&out.stderr);
    assert!(!out.status.success());
    assert!(!err.contains("panicked"), "{err}");
    assert!(err.contains(msg), "{err}");
    Ok(())
}

#[test]
fn next_id_empty_prefix_fails_without_panic() -> std::io::Result<()> {
    assert_clean_failure("", "must not be empty")
}

#[test]
fn next_id_uppercase_prefix_fails_without_panic() -> std::io::Result<()> {
    assert_clean_failure("Ab", "lowercase letter")
}

#[test]
fn next_id_symbol_prefix_fails_without_panic() -> std::io::Result<()> {
    assert_clean_failure("a_b", "only lowercase")
}
