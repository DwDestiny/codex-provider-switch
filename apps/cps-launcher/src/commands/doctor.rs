//! GEB-L3
//! Input: local Codex install and governance hints
//! Output: stdout diagnostic report
//! Pos: apps/cps-launcher/src/commands/doctor.rs

use anyhow::Result;

pub fn run() -> Result<()> {
    println!("cps doctor");
    println!("bridge port: {}", cps_core::BRIDGE_PORT);
    println!("app data dir: {}", cps_core::app_data_dir().display());
    println!("status: scaffold ok — run `make governance` before feature work");
    Ok(())
}