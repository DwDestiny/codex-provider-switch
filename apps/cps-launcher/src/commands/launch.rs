//! GEB-L3
//! Input: profiles, Codex process, injector bundle
//! Output: long-running launcher with bridge + CDP inject loop
//! Pos: apps/cps-launcher/src/commands/launch.rs

use std::time::Duration;

use anyhow::{Context, Result};
use cps_bridge::{serve, AppState};
use cps_core::profile::load_profiles;
use cps_core::{
    codex_app_binary, codex_config_path, profiles_path, BRIDGE_PORT, DEFAULT_CDP_PORT,
};
use cps_inject::{ensure_cdp_ready, find_codex_page_target, inject_into_target};
use tokio::time::sleep;

use crate::doctor::conflicts::ensure_no_codex_plus_plus_conflict;
use crate::injector_bundle;

pub fn run() -> Result<()> {
    ensure_no_codex_plus_plus_conflict()?;
    let rt = tokio::runtime::Runtime::new().context("tokio runtime")?;
    rt.block_on(run_async())
}

async fn run_async() -> Result<()> {
    let profiles_path = profiles_path();
    let profiles = load_profiles(&profiles_path).map_err(|e| anyhow::anyhow!(e))?;
    let state = AppState::new(profiles, codex_config_path());

    tokio::spawn(async move {
        if let Err(err) = serve(state, BRIDGE_PORT).await {
            tracing::error!("bridge stopped: {err:#}");
        }
    });

    let script = injector_bundle::script();
    let binary = codex_app_binary();
    let debug_port = DEFAULT_CDP_PORT;

    loop {
        match injection_once(&binary, debug_port, script).await {
            Ok(target) => tracing::info!("injected flyouts into {}", target.title),
            Err(err) => tracing::warn!("inject retry: {err:#}"),
        }
        sleep(Duration::from_secs(5)).await;
    }
}

async fn injection_once(
    binary: &std::path::Path,
    debug_port: u16,
    script: &str,
) -> Result<cps_inject::PageTarget> {
    ensure_cdp_ready(binary, debug_port).await?;
    let target = find_codex_page_target(debug_port).await?;
    inject_into_target(&target, script).await?;
    Ok(target)
}