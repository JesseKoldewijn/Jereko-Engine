//! CLI configuration management.

use anyhow::Result;
use directories::ProjectDirs;
use serde::{Deserialize, Serialize};
use std::path::PathBuf;

/// CLI configuration.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CliConfig {
    /// Default build target.
    pub default_target: String,
    
    /// Number of parallel builds.
    pub parallel_builds: usize,
    
    /// Default build profile.
    pub default_profile: String,
    
    /// Auto-update check.
    pub auto_update_check: bool,
    
    /// Telemetry enabled.
    pub telemetry: bool,
}

impl Default for CliConfig {
    fn default() -> Self {
        Self {
            default_target: "native".to_string(),
            parallel_builds: num_cpus(),
            default_profile: "debug".to_string(),
            auto_update_check: true,
            telemetry: false,
        }
    }
}

impl CliConfig {
    /// Get the configuration file path.
    pub fn config_path() -> Option<PathBuf> {
        ProjectDirs::from("com", "je-engine", "je-cli")
            .map(|dirs| dirs.config_dir().join("config.toml"))
    }

    /// Load configuration from file.
    pub fn load() -> Result<Self> {
        if let Some(path) = Self::config_path() {
            if path.exists() {
                let content = std::fs::read_to_string(&path)?;
                return Ok(toml::from_str(&content)?);
            }
        }
        Ok(Self::default())
    }

    /// Save configuration to file.
    pub fn save(&self) -> Result<()> {
        if let Some(path) = Self::config_path() {
            if let Some(parent) = path.parent() {
                std::fs::create_dir_all(parent)?;
            }
            let content = toml::to_string_pretty(self)?;
            std::fs::write(&path, content)?;
        }
        Ok(())
    }
}

fn num_cpus() -> usize {
    std::thread::available_parallelism()
        .map(|n| n.get())
        .unwrap_or(4)
}


