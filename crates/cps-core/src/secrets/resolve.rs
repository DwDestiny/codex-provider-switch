//! GEB-L3
//! Input: api_key reference and app data root for file: paths
//! Output: trimmed secret string
//! Pos: crates/cps-core/src/secrets/resolve.rs

use std::fs;
use std::path::Path;

use crate::error::{CpsError, CpsResult};
use crate::paths::app_data_dir;

pub fn resolve_api_key(api_key: &str) -> CpsResult<String> {
    let trimmed = api_key.trim();
    if let Some(var) = trimmed.strip_prefix("env:") {
        let var = var.trim();
        std::env::var(var).map_err(|_| {
            CpsError::ProfileInvalid(format!("environment variable not set: {var}"))
        })
    } else if let Some(rel) = trimmed.strip_prefix("file:") {
        let rel = rel.trim();
        let path = app_data_dir().join(rel);
        read_secret_file(&path)
    } else if trimmed.is_empty() {
        Err(CpsError::ProfileInvalid("apiKey is empty".into()))
    } else {
        Ok(trimmed.to_string())
    }
}

fn read_secret_file(path: &Path) -> CpsResult<String> {
    let raw = fs::read_to_string(path)
        .map_err(|e| CpsError::ProfileInvalid(format!("read secret {}: {e}", path.display())))?;
    let secret = raw.trim().to_string();
    if secret.is_empty() {
        return Err(CpsError::ProfileInvalid(format!(
            "secret file is empty: {}",
            path.display()
        )));
    }
    Ok(secret)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn resolves_plain_key() {
        assert_eq!(resolve_api_key("sk-test").unwrap(), "sk-test");
    }

    #[test]
    fn rejects_empty() {
        assert!(resolve_api_key("  ").is_err());
    }
}