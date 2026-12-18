//! Tests for the srs-table subcommand: the binary prints the SRS ladder as read-only JSON.

use std::process::{Command, Output};

fn srs_table(args: &[&str]) -> std::io::Result<Output> {
    Command::new(env!("CARGO_BIN_EXE_dojo"))
        .arg("srs-table")
        .args(args)
        .output()
}

#[test]
fn ladder_matches_core_default_ladder() -> Result<(), Box<dyn std::error::Error>> {
    let output = srs_table(&[])?;
    assert!(output.status.success());
    let table: serde_json::Value = serde_json::from_slice(&output.stdout)?;
    let ladder: Vec<i64> = table["ladder"]
        .as_array()
        .ok_or("ladder is not an array")?
        .iter()
        .map(|v| v.as_i64().ok_or("ladder entry is not an integer"))
        .collect::<Result<_, _>>()?;
    assert_eq!(ladder, dojo_core::srs::DEFAULT_LADDER.to_vec());
    Ok(())
}

#[test]
fn rungs_match_core_ladder_stage_by_stage() -> Result<(), Box<dyn std::error::Error>> {
    let output = srs_table(&[])?;
    assert!(output.status.success());
    let table: serde_json::Value = serde_json::from_slice(&output.stdout)?;
    let rungs = table["rungs"].as_array().ok_or("rungs is not an array")?;
    assert_eq!(rungs.len(), dojo_core::srs::DEFAULT_LADDER.len());
    for (index, rung) in rungs.iter().enumerate() {
        let interval_ms = dojo_core::srs::DEFAULT_LADDER
            .get(index)
            .copied()
            .ok_or("rung index beyond ladder")?;
        assert_eq!(rung["stage"].as_u64(), Some(index as u64));
        assert_eq!(rung["intervalMs"].as_i64(), Some(interval_ms));
        assert_eq!(
            rung["intervalDays"].as_i64(),
            Some(interval_ms / dojo_core::srs::DAY)
        );
    }
    Ok(())
}

#[test]
fn two_runs_are_byte_identical() -> std::io::Result<()> {
    let first = srs_table(&[])?;
    let second = srs_table(&[])?;
    assert!(first.status.success());
    assert_eq!(first.stdout, second.stdout);
    Ok(())
}

#[test]
fn extra_argument_is_rejected() -> std::io::Result<()> {
    let output = srs_table(&["--json"])?;
    assert_eq!(output.status.code(), Some(2));
    assert!(output.stdout.is_empty());
    Ok(())
}
