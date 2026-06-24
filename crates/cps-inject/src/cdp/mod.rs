//! GEB-L3
//! Input: CDP WebSocket URL
//! Output: JSON-RPC command/response helpers
//! Pos: crates/cps-inject/src/cdp

mod session;

pub use session::CdpSession;