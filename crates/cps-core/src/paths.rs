//! GEB-L3
//! Input: user home directory conventions
//! Output: ~/.codex-provider-switch paths and bridge port constant
//! Pos: crates/cps-core/src/paths.rs

use std::path::PathBuf;

pub const APP_DIR_NAME: &str = "codex-provider-switch";
pub const BRIDGE_PORT: u16 = 57331;

pub fn app_data_dir() -> PathBuf {
    directories::UserDirs::new()
        .map(|u| u.home_dir().to_path_buf().join(format!(".{APP_DIR_NAME}")))
        .unwrap_or_else(|| PathBuf::from(format!(".{APP_DIR_NAME}")))
}

pub fn bridge_port() -> u16 {
    BRIDGE_PORT
}

pub fn codex_config_path() -> PathBuf {
    directories::UserDirs::new()
        .map(|u| u.home_dir().to_path_buf().join(".codex/config.toml"))
        .unwrap_or_else(|| PathBuf::from(".codex/config.toml"))
}

pub fn profiles_path() -> PathBuf {
    app_data_dir().join("profiles.yaml")
}