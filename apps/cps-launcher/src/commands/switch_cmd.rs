//! GEB-L3
//! Input: profile_id, model_id, config and profiles paths
//! Output: api switch via cps-core
//! Pos: apps/cps-launcher/src/commands/switch_cmd.rs

use std::path::PathBuf;

use anyhow::Result;
use cps_core::profile::{find_profile, load_profiles};
use cps_core::switcher::{switch_to_api, SwitchToApiParams};
use cps_core::{codex_config_path, CpsError};
use shellexpand::tilde;

pub fn run(profile_id: &str, model_id: &str, config: Option<&str>, profiles: &str) -> Result<()> {
    let config_path = resolve_config(config)?;
    let profiles_path = PathBuf::from(tilde(profiles).as_ref());
    let file = load_profiles(&profiles_path).map_err(map_cps)?;
    let profile = find_profile(&file, profile_id).map_err(map_cps)?;
    switch_to_api(SwitchToApiParams {
        config_path: &config_path,
        profile,
        model_id,
    })
    .map_err(map_cps)?;
    println!("switched to {profile_id} / {model_id}");
    Ok(())
}

fn resolve_config(config: Option<&str>) -> Result<PathBuf> {
    Ok(match config {
        Some(path) => PathBuf::from(tilde(path).as_ref()),
        None => codex_config_path(),
    })
}

fn map_cps(err: CpsError) -> anyhow::Error {
    anyhow::anyhow!(err)
}