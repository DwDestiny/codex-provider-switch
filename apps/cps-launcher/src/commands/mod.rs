//! GEB-L3
//! Input: parsed Cli
//! Output: command execution and exit code
//! Pos: apps/cps-launcher/src/commands

mod doctor;
mod launch;
mod profiles_validate;

use anyhow::Result;

use crate::cli::{Cli, Commands};

pub fn dispatch(cli: Cli) -> Result<()> {
    match cli.command {
        Some(Commands::Launch) => launch::run(),
        Some(Commands::ProfilesValidate { path }) => profiles_validate::run(&path),
        Some(Commands::Doctor) | None => doctor::run(),
    }
}