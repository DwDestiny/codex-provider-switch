//! GEB-L3
//! Input: Codex CDP endpoint and embedded injector bundle
//! Output: injection session with retry and version adapter selection
//! Pos: crates/cps-inject crate root

mod adapter;
mod cdp;
mod target;

pub use adapter::AdapterManifest;
pub use cdp::CdpClient;
pub use target::find_codex_page_target;

pub const INJECTOR_ASSET_NAME: &str = "injector.bundle.js";