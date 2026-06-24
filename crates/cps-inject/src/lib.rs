//! GEB-L3
//! Input: Codex CDP endpoint and embedded injector bundle
//! Output: injection session with retry and version adapter selection
//! Pos: crates/cps-inject crate root

mod adapter;
mod cdp;
mod codex_launch;
mod inject;
mod target;

pub use adapter::AdapterManifest;
pub use codex_launch::ensure_cdp_ready;
pub use inject::inject_into_target;
pub use target::{cdp_port_open, find_codex_page_target, list_targets, PageTarget};

pub const INJECTOR_ASSET_NAME: &str = "injector.bundle.js";