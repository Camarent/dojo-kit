use crate::course_files::read;
use crate::USAGE;
use dojo_core::bridge::points::{course_from_points, BridgeOpts};
use std::collections::BTreeMap;
use std::fs;
use std::path::Path;
use std::time::{SystemTime, UNIX_EPOCH};

/// The file that marks a folder as a course; `--force` replaces only folders that hold it.
const COURSE_FILE: &str = "course.json";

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
        check_replaceable(out, force)?;
    }
    let name = out
        .file_name()
        .ok_or_else(|| format!("output {} has no folder name", out.display()))?;
    let parent = out.parent().filter(|p| !p.as_os_str().is_empty()).unwrap_or(Path::new("."));
    let staging = parent.join(format!(".{}.staging-{}", name.to_string_lossy(), unique_suffix()));
    fs::create_dir(&staging).map_err(|e| format!("cannot create {}: {e}", staging.display()))?;

    let result = stage_files(files, &staging).and_then(|()| replace_dir(&staging, out));
    if result.is_err() {
        // Cleanup after a failure; the original error is returned, not this one.
        let _ = fs::remove_dir_all(&staging);
    }
    result
}

/// Refuses an existing `out` that a write must not delete: the working dir or one of its ancestors,
/// and, with `force`, a non-empty dir that holds no course file. Without `force` a non-empty `out` is refused.
fn check_replaceable(out: &Path, force: bool) -> Result<(), String> {
    let out_real = out
        .canonicalize()
        .map_err(|e| format!("cannot resolve {}: {e}", out.display()))?;
    let cwd = std::env::current_dir()
        .and_then(|p| p.canonicalize())
        .map_err(|e| format!("cannot resolve the working dir: {e}"))?;
    if cwd.starts_with(&out_real) {
        return Err(format!(
            "output {} is the working dir or contains it: refusing to replace it",
            out.display()
        ));
    }
    let occupied = fs::read_dir(out)
        .map_err(|e| format!("cannot read {}: {e}", out.display()))?
        .next()
        .is_some();
    if !occupied {
        return Ok(());
    }
    if !force {
        return Err(format!(
            "output {} is not empty: pass --force to replace it",
            out.display()
        ));
    }
    if !out.join(COURSE_FILE).is_file() {
        return Err(format!(
            "output {} is not empty and holds no {COURSE_FILE}: refusing to replace it",
            out.display()
        ));
    }
    Ok(())
}

/// A name that differs per run: the pid plus the nanosecond clock. `create_dir` fails on a clash,
/// so an existing path is never reused.
fn unique_suffix() -> String {
    let nanos = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|d| d.as_nanos())
        .unwrap_or(0);
    format!("{}-{nanos}", std::process::id())
}

fn stage_files(files: &BTreeMap<String, String>, staging: &Path) -> Result<(), String> {
    for (rel, text) in files {
        let path = staging.join(rel);
        if let Some(dir) = path.parent() {
            fs::create_dir_all(dir).map_err(|e| format!("cannot create {}: {e}", dir.display()))?;
        }
        fs::write(&path, text).map_err(|e| format!("cannot write {}: {e}", path.display()))?;
    }
    Ok(())
}

/// Moves the staged folder to `out`. An existing `out` is first moved aside to a sibling backup,
/// which is deleted only after the staged folder is in place; a failed move puts the backup back.
fn replace_dir(staging: &Path, out: &Path) -> Result<(), String> {
    let backup = if out.exists() {
        let backup = sibling_path(out, "backup");
        fs::rename(out, &backup)
            .map_err(|e| format!("cannot move {} aside: {e}", out.display()))?;
        Some(backup)
    } else {
        None
    };
    if let Err(e) = fs::rename(staging, out) {
        let mut message = format!("cannot move course into {}: {e}", out.display());
        if let Some(backup) = &backup
            && let Err(restore) = fs::rename(backup, out)
        {
            message.push_str(&format!(
                "; the old folder is kept at {}: {restore}",
                backup.display()
            ));
        }
        return Err(message);
    }
    if let Some(backup) = backup {
        fs::remove_dir_all(&backup).map_err(|e| {
            format!(
                "course written, but the old folder at {} was not removed: {e}",
                backup.display()
            )
        })?;
    }
    Ok(())
}

/// A sibling of `out` named `.<name>.<kind>-<suffix>`, unique per run.
fn sibling_path(out: &Path, kind: &str) -> std::path::PathBuf {
    let name = out
        .file_name()
        .map(|n| n.to_string_lossy().into_owned())
        .unwrap_or_default();
    let parent = out
        .parent()
        .filter(|p| !p.as_os_str().is_empty())
        .unwrap_or(Path::new("."));
    parent.join(format!(".{name}.{kind}-{}", unique_suffix()))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn one_file() -> BTreeMap<String, String> {
        BTreeMap::from([(COURSE_FILE.to_string(), "{}".to_string())])
    }

    #[test]
    fn failed_move_keeps_old_folder_content() -> Result<(), String> {
        let work = std::env::temp_dir().join(format!("from-points-unit-keep-{}", unique_suffix()));
        fs::create_dir_all(&work).map_err(|e| e.to_string())?;
        let out = work.join("course");
        fs::create_dir_all(&out).map_err(|e| e.to_string())?;
        fs::write(out.join("old.txt"), "old").map_err(|e| e.to_string())?;
        let missing_staging = work.join("no-such-staging");
        let result = replace_dir(&missing_staging, &out);
        let kept = fs::read_to_string(out.join("old.txt")).map_err(|e| e.to_string());
        let _ = fs::remove_dir_all(&work);
        assert!(
            result.is_err(),
            "a move from a missing staging dir must fail"
        );
        assert_eq!(kept?, "old");
        Ok(())
    }

    #[test]
    fn pre_created_old_staging_name_is_left_untouched() -> Result<(), String> {
        let work = std::env::temp_dir().join(format!("from-points-unit-stage-{}", unique_suffix()));
        fs::create_dir_all(&work).map_err(|e| e.to_string())?;
        let out = work.join("course");
        let predictable = work.join(format!(".course.staging-{}", std::process::id()));
        fs::create_dir_all(&predictable).map_err(|e| e.to_string())?;
        fs::write(predictable.join("sentinel.txt"), "mine").map_err(|e| e.to_string())?;
        let result = write_course(&one_file(), &out, false);
        let kept = fs::read_to_string(predictable.join("sentinel.txt")).map_err(|e| e.to_string());
        let _ = fs::remove_dir_all(&work);
        result?;
        assert_eq!(kept?, "mine");
        Ok(())
    }
}
