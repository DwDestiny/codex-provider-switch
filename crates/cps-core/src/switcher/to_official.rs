//! GEB-L3
//! Input: SwitchToOfficialParams with gpt model id
//! Output: clears custom model_provider while keeping chatgpt auth fields
//! Pos: crates/cps-core/src/switcher/to_official.rs

use crate::backup::backup_config;
use crate::codex_toml::{apply_official, atomic_write, read_config};
use crate::error::CpsResult;
use crate::state::{save_state, AppState};

#[derive(Debug, Clone)]
pub struct SwitchToOfficialParams<'a> {
    pub config_path: &'a std::path::Path,
    pub model_id: &'a str,
    pub managed_provider_ids: &'a [String],
}

pub fn switch_to_official(params: SwitchToOfficialParams<'_>) -> CpsResult<()> {
    backup_config(params.config_path)?;
    let mut doc = read_config(params.config_path)?;
    apply_official(&mut doc, params.model_id, params.managed_provider_ids);
    atomic_write(params.config_path, &doc)?;
    save_state(&AppState {
        active_profile_id: None,
        active_model_id: Some(params.model_id.to_string()),
    })?;
    Ok(())
}