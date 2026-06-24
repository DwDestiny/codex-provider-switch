//! GEB-L3
//! Input: parsed Cli
//! Output: command execution and exit code
//! Pos: apps/cps-launcher/src/commands

mod backup_cmd;
mod doctor;
mod launch;
mod official_cmd;
mod profiles_validate;
mod switch_cmd;

use anyhow::Result;

use crate::cli::{Cli, Commands};

pub fn dispatch(cli: Cli) -> Result<()> {
    match cli.command {
        Some(Commands::Launch) => launch::run(),
        Some(Commands::ProfilesValidate { path }) => profiles_validate::run(&path),
        Some(Commands::Switch {
            profile_id,
            model_id,
            config,
            profiles,
        }) => switch_cmd::run(&profile_id, &model_id, config.as_deref(), &profiles),
        Some(Commands::Official {
            model_id,
            config,
            profiles,
        }) => official_cmd::run(&model_id, config.as_deref(), &profiles),
        Some(Commands::Backup { command }) => backup_cmd::run(command),
        Some(Commands::Doctor) | None => doctor::run(),
    }
}