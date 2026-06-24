//! GEB-L3
//! Input: loaded profiles and active switch metadata
//! Output: Clone-friendly state for axum handlers
//! Pos: crates/cps-bridge/src/state.rs

use std::path::PathBuf;
use std::sync::Arc;

use cps_core::profile::ProfileFile;

#[derive(Clone)]
pub struct AppState {
    pub inner: Arc<AppStateInner>,
}

pub struct AppStateInner {
    pub profiles: ProfileFile,
    pub codex_config_path: PathBuf,
}

impl AppState {
    pub fn new(profiles: ProfileFile, codex_config_path: PathBuf) -> Self {
        Self {
            inner: Arc::new(AppStateInner {
                profiles,
                codex_config_path,
            }),
        }
    }
}