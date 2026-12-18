use crate::course_files::read;
use crate::USAGE;
use dojo_core::bridge::points::{course_from_points, BridgeOpts};
use std::collections::BTreeMap;
use std::fs;
use std::path::Path;

/// Run the from-points subcommand: turn a list of learning points into a course folder.
/// The folder is staged in a sibling temp dir and renamed into place, so a failure leaves no half folder.
/// A non-empty `--out` is refused unless `--force` is given. Bad input or I/O failure is `Err` (exit 2).
pub(crate) fn run_from_points(args: &[String]) -> Result<u8, String> {
    let mut points_path = None;
    let mut out = None;
    let mut id = None;
    let mut title = None;
    let mut ui_lang = None;
    let mut content_lang = None;
    let mut version = None;
    let mut force = false;
    let mut it = args.iter();
    while let Some(a) = it.next() {
        match a.as_str() {
            "--force" => force = true,
            "--out" => out = Some(it.next().ok_or_else(|| USAGE.to_string())?.as_str()),
            "--id" => id = Some(it.next().ok_or_else(|| USAGE.to_string())?.as_str()),
            "--title" => title = Some(it.next().ok_or_else(|| USAGE.to_string())?.as_str()),
            "--ui-lang" => ui_lang = Some(it.next().ok_or_else(|| USAGE.to_string())?.as_str()),
            "--content-lang" => {
                content_lang = Some(it.next().ok_or_else(|| USAGE.to_string())?.as_str())
            }
            "--version" => version = Some(it.next().ok_or_else(|| USAGE.to_string())?.as_str()),
            f if f.starts_with("--") => return Err(USAGE.to_string()),
            _ if points_path.is_none() => points_path = Some(a.as_str()),
            _ => return Err(USAGE.to_string()),
        }
    }
    let points_path = points_path.ok_or_else(|| USAGE.to_string())?;
    let out = out.ok_or_else(|| USAGE.to_string())?;
    let id = id.ok_or_else(|| USAGE.to_string())?;
    let title = title.ok_or_else(|| USAGE.to_string())?;

    let ui_language = ui_lang.unwrap_or("en");
    let opts = BridgeOpts {
        id: id.to_string(),
        title: title.to_string(),
        ui_language: ui_language.to_string(),
        content_language: content_lang.unwrap_or(ui_language).to_string(),
        version: version.map(String::from),
    };

    let points_text = read(Path::new(points_path))?;
    let files = course_from_points(&points_text, &opts)?;
    write_course(&files, Path::new(out), force)?;
    println!("Created course '{}' in {}", id, out);
    Ok(0)
}

/// Writes `files` to `out` through a sibling staging dir, then renames it into place.
fn write_course(files: &BTreeMap<String, String>, out: &Path, force: bool) -> Result<(), String> {
    if out.exists() {
        if !out.is_dir() {
            return Err(format!("output {} is not a directory", out.display()));
        }
        let occupied = fs::read_dir(out)
            .map_err(|e| format!("cannot read {}: {e}", out.display()))?
            .next()
            .is_some();
        if occupied && !force {
            return Err(format!(
                "output {} is not empty: pass --force to replace it",
                out.display()
            ));
        }
    }
    let name = out
        .file_name()
        .ok_or_else(|| format!("output {} has no folder name", out.display()))?;
    let parent = out.parent().filter(|p| !p.as_os_str().is_empty()).unwrap_or(Path::new("."));
    let staging = parent.join(format!(".{}.staging-{}", name.to_string_lossy(), std::process::id()));
    let _ = fs::remove_dir_all(&staging);

    let result = stage_files(files, &staging).and_then(|()| replace_dir(&staging, out));
    if result.is_err() {
        // Cleanup after a failure; the original error is returned, not this one.
        let _ = fs::remove_dir_all(&staging);
    }
    result
}

fn stage_files(files: &BTreeMap<String, String>, staging: &Path) -> Result<(), String> {
    fs::create_dir_all(staging).map_err(|e| format!("cannot create {}: {e}", staging.display()))?;
    for (rel, text) in files {
        let path = staging.join(rel);
        if let Some(dir) = path.parent() {
            fs::create_dir_all(dir).map_err(|e| format!("cannot create {}: {e}", dir.display()))?;
        }
        fs::write(&path, text).map_err(|e| format!("cannot write {}: {e}", path.display()))?;
    }
    Ok(())
}

/// Moves the staged folder to `out`. An existing empty `out` is replaced; the caller checked `--force`.
fn replace_dir(staging: &Path, out: &Path) -> Result<(), String> {
    if out.exists() {
        fs::remove_dir_all(out).map_err(|e| format!("cannot replace {}: {e}", out.display()))?;
    }
    fs::rename(staging, out).map_err(|e| format!("cannot move course into {}: {e}", out.display()))
}
