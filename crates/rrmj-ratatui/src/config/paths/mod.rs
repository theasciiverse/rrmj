//! Where files live by default: settings, saves, replays and scenarios all in
//! `$XDG_STATE_HOME/rrmj` (or `~/.local/state/rrmj`, on Windows `%LOCALAPPDATA%\rrmj`).

use std::ffi::OsString;
use std::path::{Path, PathBuf};

#[cfg(test)]
mod tests;

/// The default locations, found once from the environment in `main` and passed down, so
/// nothing below reads `HOME` or `XDG_*` and tests point them into a temp dir.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Locations {
    /// `config.toml`.
    pub config: PathBuf,
    /// `keybinds.toml`.
    pub keybinds: PathBuf,
    /// Recordings, unless `recordings_dir` says otherwise.
    pub recordings: PathBuf,
    /// Scenario packs, unless `scenarios_dir` says otherwise.
    pub scenarios: PathBuf,
    /// The home directory a typed `~` stands for; `None` when `HOME` isn't set.
    pub home: Option<PathBuf>,
}

impl Locations {
    /// The locations under `config_dir` and `data_dir` (each `…/rrmj`).
    pub fn in_dirs(config_dir: &Path, data_dir: &Path) -> Self {
        Self {
            config: config_dir.join("config.toml"),
            keybinds: config_dir.join("keybinds.toml"),
            recordings: data_dir.join("recordings"),
            scenarios: data_dir.join("scenarios"),
            home: None,
        }
    }

    /// Everything in one folder: `$XDG_STATE_HOME/rrmj` (or `~/.local/state/rrmj`, on
    /// Windows `%LOCALAPPDATA%\rrmj`).
    pub fn from_env() -> Self {
        let state = state_dir(|name| std::env::var_os(name), cfg!(windows));
        Self {
            home: home(|name| std::env::var_os(name)),
            ..Self::in_dirs(&state, &state)
        }
    }
}

/// The state folder, from the environment `var` reads. The XDG specification has an empty
/// or relative value ignored: it would move with the working directory.
fn state_dir(var: impl Fn(&str) -> Option<OsString>, windows: bool) -> PathBuf {
    let absolute = |name| var(name).map(PathBuf::from).filter(|dir| dir.is_absolute());
    absolute("XDG_STATE_HOME")
        .or_else(|| windows.then(|| absolute("LOCALAPPDATA")).flatten())
        .unwrap_or_else(|| {
            home(&var)
                .unwrap_or_else(|| PathBuf::from("."))
                .join(".local")
                .join("state")
        })
        .join("rrmj")
}

/// The home directory: `HOME`, or what Windows calls it.
fn home(var: impl Fn(&str) -> Option<OsString>) -> Option<PathBuf> {
    var("HOME")
        .or_else(|| var("USERPROFILE"))
        .map(PathBuf::from)
}
