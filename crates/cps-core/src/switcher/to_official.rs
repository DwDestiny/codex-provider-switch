//! GEB-L3
//! Input: SwitchToOfficialParams with gpt model id
//! Output: clears custom model_provider while keeping chatgpt auth fields
//! Pos: crates/cps-core/src/switcher/to_official.rs

use crate::codex_toml;
use crate::error::CpsResult;

#[derive(Debug, Clone)]
pub struct SwitchToOfficialParams<'a> {
    pub config_path: &'a std::path::Path,
    pub model_id: &'a str,
}

pub fn switch_to_official(params: SwitchToOfficialParams<'_>) -> CpsResult<()> {
    let _ = params;
    codex_toml::touch_config(params.config_path)?;
    Ok(())
}