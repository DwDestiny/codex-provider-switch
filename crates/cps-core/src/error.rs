//! GEB-L3
//! Input: operational failures from profile/switch/backup/io
//! Output: CpsError enum for typed error propagation
//! Pos: crates/cps-core/src/error.rs

use thiserror::Error;

#[derive(Debug, Error)]
pub enum CpsError {
    #[error("profile validation failed: {0}")]
    ProfileInvalid(String),

    #[error("config write failed: {0}")]
    ConfigWrite(String),

    #[error("backup failed: {0}")]
    Backup(String),

    #[error("io error: {0}")]
    Io(#[from] std::io::Error),
}

pub type CpsResult<T> = Result<T, CpsError>;