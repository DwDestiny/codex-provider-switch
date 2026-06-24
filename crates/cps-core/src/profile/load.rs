//! GEB-L3
//! Input: path to profiles.yaml
//! Output: validated ProfileFile
//! Pos: crates/cps-core/src/profile/load.rs

use std::fs;
use std::path::Path;

use super::schema::ProfileFile;
use super::validate::validate_profiles;
use crate::error::{CpsError, CpsResult};

pub fn load_profiles(path: &Path) -> CpsResult<ProfileFile> {
    let raw = fs::read_to_string(path)
        .map_err(|e| CpsError::ProfileInvalid(format!("read {}: {e}", path.display())))?;
    let file: ProfileFile = serde_yaml::from_str(&raw)
        .map_err(|e| CpsError::ProfileInvalid(format!("parse yaml: {e}")))?;
    validate_profiles(&file)?;
    Ok(file)
}

pub fn find_profile<'a>(file: &'a ProfileFile, profile_id: &str) -> CpsResult<&'a super::schema::ApiProfile> {
    file.profiles
        .iter()
        .find(|p| p.id == profile_id)
        .ok_or_else(|| CpsError::ProfileInvalid(format!("unknown profile: {profile_id}")))
}