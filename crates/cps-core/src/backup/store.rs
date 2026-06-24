//! GEB-L3
//! Input: source config.toml path, app backup directory
//! Output: copied config under backups/<timestamp>/
//! Pos: crates/cps-core/src/backup/store.rs

use std::fs;
use std::path::{Path, PathBuf};

use crate::error::{CpsError, CpsResult};
use crate::paths::app_data_dir;

pub fn backup_config(source: &Path) -> CpsResult<PathBuf> {
    let stamp = chrono_lite_timestamp();
    let dir = app_data_dir().join("backups").join(stamp);
    fs::create_dir_all(&dir)?;
    let dest = dir.join("config.toml");
    fs::copy(source, &dest).map_err(|e| CpsError::Backup(e.to_string()))?;
    Ok(dest)
}

pub fn list_backups() -> CpsResult<Vec<PathBuf>> {
    let root = app_data_dir().join("backups");
    if !root.exists() {
        return Ok(vec![]);
    }
    let mut entries: Vec<PathBuf> = fs::read_dir(root)?
        .filter_map(|e| e.ok())
        .map(|e| e.path())
        .filter(|p| p.is_dir())
        .collect();
    entries.sort();
    Ok(entries)
}

fn chrono_lite_timestamp() -> String {
    // Avoid chrono dependency in M1 scaffold; replaced when needed.
    use std::time::{SystemTime, UNIX_EPOCH};
    let secs = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|d| d.as_secs())
        .unwrap_or(0);
    format!("{secs}")
}