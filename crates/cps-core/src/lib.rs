//! GEB-L3
//! Input: profiles.yaml paths, codex home config.toml
//! Output: public switcher, profile, backup APIs
//! Pos: crates/cps-core — pure domain logic crate root

pub mod backup;
pub mod codex_toml;
pub mod error;
pub mod paths;
pub mod profile;
pub mod secrets;
pub mod state;
pub mod switcher;

pub use error::CpsError;
pub use paths::{
    app_data_dir, bridge_port, codex_app_binary, codex_app_path, codex_config_path, profiles_path,
    APP_DIR_NAME, BRIDGE_PORT, DEFAULT_CDP_PORT, GUARD_PORT,
};