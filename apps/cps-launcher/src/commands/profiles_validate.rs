//! GEB-L3
//! Input: path to profiles.yaml
//! Output: validation result or error message
//! Pos: apps/cps-launcher/src/commands/profiles_validate.rs

use std::fs;
use std::path::Path;

use anyhow::{Context, Result};
use cps_core::profile::{validate_profiles, ProfileFile};

pub fn run(path: &str) -> Result<()> {
    let expanded = shellexpand::tilde(path);
    let path = Path::new(expanded.as_ref());
    let raw = fs::read_to_string(path).with_context(|| format!("read {}", path.display()))?;
    let file: ProfileFile = serde_yaml::from_str(&raw).context("parse yaml")?;
    validate_profiles(&file).map_err(|e| anyhow::anyhow!(e))?;
    println!("profiles valid: {} profile(s)", file.profiles.len());
    Ok(())
}