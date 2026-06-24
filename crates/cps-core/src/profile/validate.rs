//! GEB-L3
//! Input: ProfileFile parsed from YAML
//! Output: Ok(()) or CpsError::ProfileInvalid with reason
//! Pos: crates/cps-core/src/profile/validate.rs

use super::schema::ProfileFile;
use crate::error::{CpsError, CpsResult};

pub fn validate_profiles(file: &ProfileFile) -> CpsResult<()> {
    if file.version != 1 {
        return Err(CpsError::ProfileInvalid(format!(
            "unsupported version {}",
            file.version
        )));
    }

    let mut seen = std::collections::HashSet::new();
    for profile in &file.profiles {
        if profile.id.trim().is_empty() {
            return Err(CpsError::ProfileInvalid("profile id is empty".into()));
        }
        if !seen.insert(profile.id.clone()) {
            return Err(CpsError::ProfileInvalid(format!(
                "duplicate profile id: {}",
                profile.id
            )));
        }
        if profile.models.is_empty() {
            return Err(CpsError::ProfileInvalid(format!(
                "profile {} has no models",
                profile.id
            )));
        }
    }

    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::profile::schema::{ApiProfile, ProfileModel, Protocol};

    fn sample() -> ProfileFile {
        use crate::profile::ProfileKind;
        ProfileFile {
            version: 1,
            profiles: vec![ApiProfile {
                kind: ProfileKind::Api,
                id: "p1".into(),
                display_name: "P1".into(),
                base_url: "https://example.com/v1".into(),
                api_key: "env:KEY".into(),
                protocol: Protocol::Responses,
                models: vec![ProfileModel {
                    id: "m1".into(),
                    label: "M1".into(),
                }],
            }],
        }
    }

    #[test]
    fn accepts_valid_file() {
        validate_profiles(&sample()).unwrap();
    }

    #[test]
    fn rejects_duplicate_ids() {
        let mut file = sample();
        file.profiles.push(file.profiles[0].clone());
        assert!(validate_profiles(&file).is_err());
    }
}