// src-tauri/src/config.rs

use serde::{Deserialize, Serialize};
use std::fs;
use std::path::Path;

#[derive(Debug, Clone, Deserialize, Serialize)]
pub struct Config {
    pub obsidian_vault_path: String,
    pub lm_studio_url: String,
    pub capture_interval_seconds: u64,
    pub excluded_apps: Vec<String>,
}

impl Default for Config {
    fn default() -> Self {
        Self {
            obsidian_vault_path: "".to_string(),
            lm_studio_url: "http://localhost:1234/v1".to_string(),
            capture_interval_seconds: 5,
            excluded_apps: vec!["bitwarden".to_string(), "1password".to_string()],
        }
    }
}

impl Config {
    pub fn load() -> Result<Self, Box<dyn std::error::Error>> {
        let config_path = Path::new("config.toml");
        if config_path.exists() {
            let contents = fs::read_to_string(config_path)?;
            toml::from_str(&contents).map_err(|e| e.into())
        } else {
            // Create default config file
            let config = Self::default();
            let contents = toml::to_string_pretty(&config)?;
            fs::write(config_path, contents)?;
            Ok(config)
        }
    }

    pub fn save(&self) -> Result<(), Box<dyn std::error::Error>> {
        let contents = toml::to_string_pretty(self)?;
        fs::write("config.toml", contents)?;
        Ok(())
    }
}