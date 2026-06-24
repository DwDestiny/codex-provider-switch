//! GEB-L3
//! Input: apiKey field from profile (env:/file:/plain)
//! Output: resolved bearer token string
//! Pos: crates/cps-core/src/secrets

mod resolve;

pub use resolve::resolve_api_key;