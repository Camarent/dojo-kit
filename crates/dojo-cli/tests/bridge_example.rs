//! The bridge example folder is the exact output of `dojo from-points` on its points list, and it validates.

mod common;

use common::TempDir;
use std::fs;
use std::path::{Path, PathBuf};
use std::process::{Command, Output};

const GENERATED_FILES: [&str; 2] = ["course.json", "content/points.jsonl"];

fn dojo() -> Command {
    Command::new(env!("CARGO_BIN_EXE_dojo"))
}

fn bridge() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../examples/bridge")
}

fn regenerate(out: &Path) -> std::io::Result<Output> {
    dojo()
        .arg("from-points")
        .arg(bridge().join("points.json"))
        .arg("--out")
        .arg(out)
        .args(["--id", "bridge", "--title", "Bridge"])
        .output()
}

#[test]
fn bridge_folder_is_exact_from_points_output() -> std::io::Result<()> {
    let work = TempDir::new("bridge-regen")?;
    let out = work.join("bridge");
    let result = regenerate(&out)?;
    assert_eq!(
        result.status.code(),
        Some(0),
        "{}",
        String::from_utf8_lossy(&result.stderr)
    );
    for rel in GENERATED_FILES {
        let fresh = fs::read(out.join(rel))?;
        let committed = fs::read(bridge().join(rel))?;
        assert_eq!(
            fresh, committed,
            "{rel} differs from the from-points output"
        );
    }
    Ok(())
}

#[test]
fn bridge_folder_validates_strict() -> std::io::Result<()> {
    let out = dojo()
        .arg("validate")
        .arg(bridge())
        .arg("--strict")
        .output()?;
    assert_eq!(
        out.status.code(),
        Some(0),
        "{}",
        String::from_utf8_lossy(&out.stdout)
    );
    Ok(())
}
