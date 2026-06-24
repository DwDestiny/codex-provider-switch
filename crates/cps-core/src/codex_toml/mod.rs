//! GEB-L3
//! Input: ~/.codex/config.toml path
//! Output: read/write/atomic persist helpers preserving unrelated keys
//! Pos: crates/cps-core/src/codex_toml

mod map;
mod read;
mod write;

pub use map::{apply_api_provider, apply_official};
pub use read::read_config;
pub use write::atomic_write;