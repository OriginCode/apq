use anyhow::{Context, Result};
use log::debug;
use serde::Deserialize;
use std::path::PathBuf;

#[derive(Debug, Default, Deserialize)]
#[serde(default)]
pub struct Config {
    pub abbs: PathBuf,
}

impl Config {
    pub fn load() -> Result<Self> {
        debug!("loading configuration");
        let config_file = dirs::config_dir()
            .ok_or_else(|| anyhow::anyhow!("Failed to read config folder."))?
            .join("apq.toml");
        let config = std::fs::read_to_string(&config_file).with_context(|| {
            format!(
                "Failed to read configuration file {}",
                config_file.display()
            )
        })?;

        Ok(toml::from_str(&config).unwrap())
    }
}
