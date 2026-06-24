//! GEB-L3
//! Input: argv
//! Output: dispatches CLI subcommands
//! Pos: apps/cps-launcher/src/main.rs

mod cli;
mod commands;
mod doctor;
mod injector_bundle;

use anyhow::Result;
use clap::Parser;

use cli::Cli;

fn main() -> Result<()> {
    tracing_subscriber::fmt::init();
    let cli = Cli::parse();
    commands::dispatch(cli)
}