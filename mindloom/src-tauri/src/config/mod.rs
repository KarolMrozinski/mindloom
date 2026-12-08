// src-tauri/src/config/mod.rs

use serde::{Deserialize, Serialize};
use std::fs;
use std::path::Path;

#[derive(Debug, Clone, Deserialize, Serialize)]
pub struct Config {
    pub obsidian_vault_path: String,
    pub lm_studio_base_url: String,
    pub capture_interval_seconds: u64,
    pub excluded_apps: Vec<String>,
}

impl Default for Config {
    fn default() -> Self {
        Self {
            obsidian_vault_path: "".to_string(),
            lm_studio_base_url: "http://localhost:1234/v1".to_string(),
            capture_interval_seconds: 5,
            excluded_apps: vec![
                "bitwarden.exe".to_string(),
                "1password.exe".to_string(),
                "firefox.exe".to_string(),
                "chrome.exe".to_string(),
                "msedge.exe".to_string(),
            ],
        }
    }
}

impl Config {
    pub fn load() -> Result<Self, Box<dyn std::error::Error>> {
        let config_path = Path::new("mindloom_config.json");
        
        if config_path.exists() {
            let contents = fs::read_to_string(config_path)?;
            Ok(serde_json::from_str(&contents)?)
        } else {
            // Return default configuration
            Ok(Self::default())
        }
    }

    pub fn save(&self) -> Result<(), Box<dyn std::error::Error>> {
        let config_path = Path::new("mindloom_config.json");
        let contents = serde_json::to_string_pretty(self)?;
        fs::write(config_path, contents)?;
        Ok(())
    }
}