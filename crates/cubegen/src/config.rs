use std::{
    fs,
    io::ErrorKind,
    path::{Path, PathBuf},
};

use color_eyre::eyre::{Result, WrapErr};
use cubegen_core::TimerConfig;
use directories::ProjectDirs;
use serde::Deserialize;

use crate::ui::{DisplayConfig, Theme};

#[derive(Default, Deserialize)]
#[serde(default, deny_unknown_fields)]
pub struct Config {
    pub timer: TimerConfig,
    pub display: DisplayConfig,
    pub theme: Theme,
}

impl Config {
    pub fn path() -> Option<PathBuf> {
        ProjectDirs::from("", "", "cubegen").map(|dirs| dirs.config_dir().join("config.toml"))
    }

    /// Reads `config.toml` from the platform's config directory.
    /// Anything not set (including a missing file) falls back to the default.
    pub fn load() -> Result<Self> {
        match Self::path() {
            Some(path) => Self::load_from(&path),
            None => Ok(Self::default()),
        }
    }

    fn load_from(path: &Path) -> Result<Self> {
        let text = match fs::read_to_string(path) {
            Ok(text) => text,
            Err(err) if err.kind() == ErrorKind::NotFound => return Ok(Self::default()),
            Err(err) => {
                return Err(err).wrap_err_with(|| format!("failed to read {}", path.display()));
            }
        };

        toml::from_str(&text).wrap_err_with(|| format!("invalid config in {}", path.display()))
    }
}
