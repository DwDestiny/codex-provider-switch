//! GEB-L3
//! Input: backup subcommand
//! Output: list or restore backups
//! Pos: apps/cps-launcher/src/commands/backup_cmd.rs

use std::path::PathBuf;

use anyhow::Result;
use cps_core::backup::{list_backups, restore_backup};
use cps_core::{codex_config_path, CpsError};
use shellexpand::tilde;

use crate::cli::BackupCommands;

pub fn run(command: BackupCommands) -> Result<()> {
    match command {
        BackupCommands::List => list(),
        BackupCommands::Restore { stamp, config } => restore(&stamp, config.as_deref()),
    }
}

fn list() -> Result<()> {
    let stamps = list_backups().map_err(map_cps)?;
    if stamps.is_empty() {
        println!("no backups");
        return Ok(());
    }
    for stamp in stamps {
        println!("{stamp}");
    }
    Ok(())
}

fn restore(stamp: &str, config: Option<&str>) -> Result<()> {
    let target = match config {
        Some(path) => PathBuf::from(tilde(path).as_ref()),
        None => codex_config_path(),
    };
    restore_backup(stamp, &target).map_err(map_cps)?;
    println!("restored backup {stamp} -> {}", target.display());
    Ok(())
}

fn map_cps(err: CpsError) -> anyhow::Error {
    anyhow::anyhow!(err)
}