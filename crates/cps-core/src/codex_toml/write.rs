//! GEB-L3
//! Input: DocumentMut and destination path
//! Output: atomic replace via temp file + rename
//! Pos: crates/cps-core/src/codex_toml/write.rs

use std::fs;
use std::path::Path;

use toml_edit::DocumentMut;

use crate::error::{CpsError, CpsResult};

pub fn atomic_write(path: &Path, doc: &DocumentMut) -> CpsResult<()> {
    let parent = path
        .parent()
        .ok_or_else(|| CpsError::ConfigWrite("config path has no parent".into()))?;
    fs::create_dir_all(parent)?;
    let file_name = path
        .file_name()
        .and_then(|s| s.to_str())
        .unwrap_or("config.toml");
    let tmp = parent.join(format!(".{file_name}.tmp"));
    fs::write(&tmp, doc.to_string()).map_err(|e| CpsError::ConfigWrite(e.to_string()))?;
    fs::rename(&tmp, path).map_err(|e| CpsError::ConfigWrite(e.to_string()))?;
    Ok(())
}