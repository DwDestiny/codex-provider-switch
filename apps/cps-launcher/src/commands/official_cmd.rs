//! GEB-L3
//! Input: official model id and optional paths
//! Output: official switch via cps-core
//! Pos: apps/cps-launcher/src/commands/official_cmd.rs

use std::path::PathBuf;

use anyhow::Result;
use cps_core::profile::load_profiles;
use cps_core::switcher::{switch_to_official, SwitchToOfficialParams};
use cps_core::{codex_config_path, CpsError};
use shellexpand::tilde;

pub fn run(model_id: &str, config: Option<&str>, profiles: &str) -> Result<()> {
    let config_path = resolve_config(config)?;
    let profiles_path = PathBuf::from(tilde(profiles).as_ref());
    let file = load_profiles(&profiles_path).map_err(map_cps)?;
    let managed_ids: Vec<String> = file.profiles.iter().map(|p| p.id.clone()).collect();
    switch_to_official(SwitchToOfficialParams {
        config_path: &config_path,
        model_id,
        managed_provider_ids: &managed_ids,
    })
    .map_err(map_cps)?;
    println!("switched to official / {model_id}");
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