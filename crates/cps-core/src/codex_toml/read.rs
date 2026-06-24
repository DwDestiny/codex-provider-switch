//! GEB-L3
//! Input: path to config.toml
//! Output: parsed toml_edit::DocumentMut
//! Pos: crates/cps-core/src/codex_toml/read.rs

use std::fs;
use std::path::Path;

use toml_edit::DocumentMut;

use crate::error::{CpsError, CpsResult};

pub fn read_config(path: &Path) -> CpsResult<DocumentMut> {
    let raw = fs::read_to_string(path).map_err(|e| CpsError::ConfigWrite(e.to_string()))?;
    raw.parse::<DocumentMut>()
        .map_err(|e| CpsError::ConfigWrite(e.to_string()))
}