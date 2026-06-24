//! GEB-L3
//! Input: Codex.app path and debug port
//! Output: spawn Codex with remote-debugging-port when CDP is unavailable
//! Pos: crates/cps-inject/src/codex_launch.rs

use std::process::Command;
use std::time::Duration;

use anyhow::{Context, Result};
use tokio::time::sleep;

use crate::target::cdp_port_open;

pub async fn ensure_cdp_ready(app_binary: &std::path::Path, debug_port: u16) -> Result<()> {
    if cdp_port_open(debug_port).await {
        return Ok(());
    }
    if !app_binary.exists() {
        anyhow::bail!("Codex binary not found: {}", app_binary.display());
    }
    Command::new(app_binary)
        .arg(format!("--remote-debugging-port={debug_port}"))
        .spawn()
        .with_context(|| format!("spawn {}", app_binary.display()))?;
    for _ in 0..20 {
        sleep(Duration::from_millis(500)).await;
        if cdp_port_open(debug_port).await {
            return Ok(());
        }
    }
    anyhow::bail!(
        "CDP port {debug_port} not ready — quit Codex and run `cps launch` again"
    )
}