//! GEB-L3
//! Input: switch events
//! Output: ~/.codex-provider-switch/state.json persistence
//! Pos: crates/cps-core/src/state.rs

use std::fs;
use std::path::PathBuf;

use serde::{Deserialize, Serialize};

use crate::error::{CpsError, CpsResult};
use crate::paths::app_data_dir;

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct AppState {
    pub active_profile_id: Option<String>,
    pub active_model_id: Option<String>,
}

pub fn state_path() -> PathBuf {
    app_data_dir().join("state.json")
}

pub fn load_state() -> CpsResult<AppState> {
    let path = state_path();
    if !path.exists() {
        return Ok(AppState::default());
    }
    let raw = fs::read_to_string(&path).map_err(CpsError::Io)?;
    serde_json::from_str(&raw).map_err(|e| CpsError::ConfigWrite(format!("parse state: {e}")))
}

pub fn save_state(state: &AppState) -> CpsResult<()> {
    let path = state_path();
    if let Some(parent) = path.parent() {
        fs::create_dir_all(parent)?;
    }
    let raw = serde_json::to_string_pretty(state)
        .map_err(|e| CpsError::ConfigWrite(format!("serialize state: {e}")))?;
    fs::write(&path, raw).map_err(CpsError::Io)?;
    Ok(())
}