//! GEB-L3
//! Input: profiles.yaml on disk
//! Output: validated ProfileStore and schema types
//! Pos: crates/cps-core/src/profile

mod schema;
mod validate;

pub use schema::{ApiProfile, ProfileFile, Protocol};
pub use validate::validate_profiles;