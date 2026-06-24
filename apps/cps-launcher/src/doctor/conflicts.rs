//! GEB-L3
//! Input: loopback ports and Codex++ state paths
//! Output: error if Codex++ conflict detected
//! Pos: apps/cps-launcher/src/doctor/conflicts.rs

use std::net::{SocketAddr, TcpListener};
use anyhow::{bail, Result};

const CODEX_PLUS_PLUS_PORT: u16 = 57321;
const CODEX_PLUS_PLUS_STATE: &str = ".codex-session-delete/latest-status.json";

pub fn ensure_no_codex_plus_plus_conflict() -> Result<()> {
    if port_in_use(CODEX_PLUS_PLUS_PORT) {
        bail!(
            "Codex++ bridge is active on port {CODEX_PLUS_PLUS_PORT}; quit Codex++ before `cps launch`"
        );
    }
    if codex_plus_plus_running() {
        bail!("Codex++ launcher state is running; quit Codex++ before `cps launch`");
    }
    Ok(())
}

pub fn port_in_use(port: u16) -> bool {
    TcpListener::bind(SocketAddr::from(([127, 0, 0, 1], port))).is_err()
}

fn codex_plus_plus_running() -> bool {
    let home = directories::UserDirs::new().map(|u| u.home_dir().to_path_buf());
    let Some(home) = home else {
        return false;
    };
    let path = home.join(CODEX_PLUS_PLUS_STATE);
    if !path.exists() {
        return false;
    }
    std::fs::read_to_string(&path)
        .ok()
        .is_some_and(|raw| raw.contains("\"status\": \"running\"") || raw.contains("\"status\":\"running\""))
}