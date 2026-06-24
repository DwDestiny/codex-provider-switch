//! GEB-L3
//! Input: SwitchToApiParams with profile + model + codex config path
//! Output: writes api provider block and sets model_provider
//! Pos: crates/cps-core/src/switcher/to_api.rs

use crate::backup::backup_config;
use crate::codex_toml::{apply_api_provider, atomic_write, read_config};
use crate::error::CpsResult;
use crate::profile::ApiProfile;
use crate::secrets::resolve_api_key;
use crate::state::{save_state, AppState};

#[derive(Debug, Clone)]
pub struct SwitchToApiParams<'a> {
    pub config_path: &'a std::path::Path,
    pub profile: &'a ApiProfile,
    pub model_id: &'a str,
}

pub fn switch_to_api(params: SwitchToApiParams<'_>) -> CpsResult<()> {
    profile_has_model(params.profile, params.model_id)?;
    backup_config(params.config_path)?;
    let api_key = resolve_api_key(&params.profile.api_key)?;
    let mut doc = read_config(params.config_path)?;
    apply_api_provider(&mut doc, params.profile, &api_key, params.model_id);
    atomic_write(params.config_path, &doc)?;
    save_state(&AppState {
        active_profile_id: Some(params.profile.id.clone()),
        active_model_id: Some(params.model_id.to_string()),
    })?;
    Ok(())
}

fn profile_has_model(profile: &ApiProfile, model_id: &str) -> CpsResult<()> {
    if profile.models.iter().any(|m| m.id == model_id) {
        Ok(())
    } else {
        Err(crate::error::CpsError::ProfileInvalid(format!(
            "model {model_id} not in profile {}",
            profile.id
        )))
    }
}