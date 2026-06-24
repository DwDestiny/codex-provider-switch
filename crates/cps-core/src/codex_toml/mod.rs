//! GEB-L3
//! Input: ~/.codex/config.toml path
//! Output: read/write/atomic persist helpers preserving unrelated keys
//! Pos: crates/cps-core/src/codex_toml

mod read;
mod write;

pub use read::read_config;
pub use write::{atomic_write, touch_config};