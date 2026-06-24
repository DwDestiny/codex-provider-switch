//! GEB-L3
//! Input: profiles.yaml on disk
//! Output: validated ProfileStore and schema types
//! Pos: crates/cps-core/src/profile

mod load;
mod schema;
mod validate;

pub use load::{find_profile, load_profiles};
pub use schema::{ApiProfile, ProfileFile, ProfileKind, ProfileModel, Protocol};
pub use validate::validate_profiles;