//! GEB-L3
//! Input: source config.toml path, app backup directory
//! Output: copied config under backups/<timestamp>/ and restore helper
//! Pos: crates/cps-core/src/backup/store.rs

use std::fs;
use std::path::{Path, PathBuf};

use crate::error::{CpsError, CpsResult};
use crate::paths::app_data_dir;

pub fn backup_config(source: &Path) -> CpsResult<PathBuf> {
    if !source.exists() {
        return Err(CpsError::Backup(format!(
            "config not found: {}",
            source.display()
        )));
    }
    let stamp = timestamp();
    let dir = app_data_dir().join("backups").join(&stamp);
    fs::create_dir_all(&dir)?;
    let dest = dir.join("config.toml");
    fs::copy(source, &dest).map_err(|e| CpsError::Backup(e.to_string()))?;
    Ok(dest)
}

pub fn list_backups() -> CpsResult<Vec<String>> {
    let root = app_data_dir().join("backups");
    if !root.exists() {
        return Ok(vec![]);
    }
    let mut entries: Vec<String> = fs::read_dir(root)?
        .filter_map(|e| e.ok())
        .map(|e| e.file_name().to_string_lossy().to_string())
        .filter(|name| !name.starts_with('.'))
        .collect();
    entries.sort();
    Ok(entries)
}

pub fn restore_backup(stamp: &str, target: &Path) -> CpsResult<()> {
    if stamp.contains('/') || stamp.contains('\\') || stamp.contains("..") {
        return Err(CpsError::Backup("invalid backup id".into()));
    }
    let source = app_data_dir().join("backups").join(stamp).join("config.toml");
    if !source.exists() {
        return Err(CpsError::Backup(format!("backup not found: {stamp}")));
    }
    if let Some(parent) = target.parent() {
        fs::create_dir_all(parent)?;
    }
    fs::copy(&source, target).map_err(|e| CpsError::Backup(e.to_string()))?;
    Ok(())
}

fn timestamp() -> String {
    use std::time::{SystemTime, UNIX_EPOCH};
    let secs = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|d| d.as_secs())
        .unwrap_or(0);
    format!("{secs}")
}