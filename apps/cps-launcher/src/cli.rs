//! GEB-L3
//! Input: argv via clap
//! Output: parsed Cli and Commands enum
//! Pos: apps/cps-launcher/src/cli.rs

use clap::{Parser, Subcommand};

#[derive(Parser)]
#[command(name = "cps", about = "Codex Provider Switch")]
pub struct Cli {
    #[command(subcommand)]
    pub command: Option<Commands>,
}

#[derive(Subcommand)]
pub enum Commands {
    /// Start launcher daemon and inject flyouts
    Launch,
    /// Environment and compatibility diagnostics
    Doctor,
    /// Validate profiles.yaml
    ProfilesValidate {
        #[arg(long, default_value = "~/.codex-provider-switch/profiles.yaml")]
        path: String,
    },
}