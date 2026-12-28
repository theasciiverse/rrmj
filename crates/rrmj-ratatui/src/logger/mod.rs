//! The log: appended to the file `--log-file` or `log_file` names, and kept nowhere without
//! one. Never on the terminal, which the game draws on (docs/ARCHITECTURE.md §5).
//!
//! Asciiverse: `LOG_LEVEL=info rrmj 2>rrmj.log` logs a session to standard error, when that
//! isn't the terminal; `debug` adds the keys.

use std::fs::{File, OpenOptions};
use std::io::{self, IsTerminal};
use std::sync::Mutex;

use crate::config::parse_log_level;
use crate::error::AppError;
use crate::settings::Settings;

#[cfg(test)]
mod tests;

/// Installs the subscriber, writing to the log file at the settings' level; with no log
/// file, installs nothing.
///
/// # Errors
///
/// [`AppError::LogFile`] when the log file can't be opened.
pub fn init(settings: &Settings) -> Result<(), AppError> {
    let session = std::env::var("LOG_LEVEL").ok();
    let session = session.and_then(|name| parse_log_level(&name).ok());
    let log = tracing_subscriber::fmt().with_ansi(false);
    if let Some(file) = open(settings)? {
        log.with_max_level(session.unwrap_or(settings.log_level))
            .with_writer(Mutex::new(file))
            .init();
    } else if let Some(level) = session
        && !io::stderr().is_terminal()
    {
        log.with_max_level(level).with_writer(io::stderr).init();
    }
    Ok(())
}

/// The log file, opened to append (created when missing); `None` without one.
///
/// # Errors
///
/// [`AppError::LogFile`], naming the file, when it can't be opened.
pub fn open(settings: &Settings) -> Result<Option<File>, AppError> {
    let Some(path) = &settings.log_file else {
        return Ok(None);
    };
    OpenOptions::new()
        .create(true)
        .append(true)
        .open(path)
        .map(Some)
        .map_err(|source| AppError::LogFile {
            path: path.clone(),
            source,
        })
}
