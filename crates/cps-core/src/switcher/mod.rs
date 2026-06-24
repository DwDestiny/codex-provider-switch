//! GEB-L3
//! Input: ApiProfile + model id, or official model id
//! Output: mutated config document ready for atomic write
//! Pos: crates/cps-core/src/switcher

mod to_api;
mod to_official;

pub use to_api::{switch_to_api, SwitchToApiParams};
pub use to_official::{switch_to_official, SwitchToOfficialParams};