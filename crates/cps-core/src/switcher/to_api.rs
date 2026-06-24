//! GEB-L3
//! Input: SwitchToApiParams with profile + model + codex config path
//! Output: writes api provider block and sets model_provider
//! Pos: crates/cps-core/src/switcher/to_api.rs

use crate::codex_toml;
use crate::error::CpsResult;
use crate::profile::ApiProfile;

#[derive(Debug, Clone)]
pub struct SwitchToApiParams<'a> {
    pub config_path: &'a std::path::Path,
    pub profile: &'a ApiProfile,
    pub model_id: &'a str,
}

pub fn switch_to_api(params: SwitchToApiParams<'_>) -> CpsResult<()> {
    let _ = params;
    // M1: backup + toml_edit mapping
    codex_toml::touch_config(params.config_path)?;
    Ok(())
}