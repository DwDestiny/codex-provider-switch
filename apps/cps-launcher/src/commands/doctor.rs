//! GEB-L3
//! Input: local Codex install and governance hints
//! Output: stdout diagnostic report
//! Pos: apps/cps-launcher/src/commands/doctor.rs

use anyhow::Result;
use cps_core::{codex_app_path, profiles_path, BRIDGE_PORT, DEFAULT_CDP_PORT, GUARD_PORT};
use cps_inject::cdp_port_open;

use crate::doctor::conflicts::{ensure_no_codex_plus_plus_conflict, port_in_use};
use crate::injector_bundle;

pub fn run() -> Result<()> {
    println!("cps doctor");
    println!("bridge port: {BRIDGE_PORT}");
    println!("guard port: {GUARD_PORT}");
    println!("cdp port (default): {DEFAULT_CDP_PORT}");
    println!("app data dir: {}", cps_core::app_data_dir().display());
    println!("profiles: {}", profiles_path().display());
    println!("codex app: {}", codex_app_path().display());
    println!("injector bundle bytes: {}", injector_bundle::script().len());

    let cdp = tokio::runtime::Runtime::new()?.block_on(cdp_port_open(DEFAULT_CDP_PORT));
    println!("cdp reachable: {cdp}");

    match ensure_no_codex_plus_plus_conflict() {
        Ok(()) => println!("codex++ conflict: none"),
        Err(err) => println!("codex++ conflict: {err:#}"),
    }

    if port_in_use(BRIDGE_PORT) {
        println!("bridge port in use: yes (cps may already be running)");
    } else {
        println!("bridge port in use: no");
    }

    Ok(())
}