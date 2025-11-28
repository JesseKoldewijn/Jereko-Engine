//! Project management for the editor.

use std::path::{Path, PathBuf};
use serde::{Deserialize, Serialize};
use thiserror::Error;

/// Project error types.
#[derive(Error, Debug)]
pub enum ProjectError {
    /// IO error.
    #[error("IO error: {0}")]
    Io(#[from] std::io::Error),
    
    /// Serialization error.
    #[error("Failed to parse project file: {0}")]
    Parse(#[from] toml::de::Error),
    
    /// Serialization error.
    #[error("Failed to serialize project: {0}")]
    Serialize(#[from] toml::ser::Error),
    
    /// Project not found.
    #[error("Project not found at: {0}")]
    NotFound(PathBuf),
    
    /// Invalid project.
    #[error("Invalid project: {0}")]
    Invalid(String),
}

/// A game project.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Project {
    /// Project manifest.
    pub manifest: ProjectManifest,
    
    /// Path to the project directory.
    #[serde(skip)]
    pub path: PathBuf,
}

/// Project manifest (je-project.toml).
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ProjectManifest {
    /// Project name.
    pub name: String,
    
    /// Project version.
    pub version: String,
    
    /// Engine version this project was created with.
    pub engine_version: String,
    
    /// Author(s).
    #[serde(default)]
    pub authors: Vec<String>,
    
    /// Project description.
    #[serde(default)]
    pub description: String,
    
    /// Build configuration.
    #[serde(default)]
    pub build: BuildConfig,
    
    /// Graphics configuration.
    #[serde(default)]
    pub graphics: GraphicsConfig,
}

/// Build configuration.
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct BuildConfig {
    /// Target platforms.
    #[serde(default = "default_targets")]
    pub targets: Vec<String>,
    
    /// Output directory.
    #[serde(default = "default_output_dir")]
    pub output_dir: String,
    
    /// Whether to optimize for size.
    #[serde(default)]
    pub optimize_size: bool,
}

fn default_targets() -> Vec<String> {
    vec!["windows".to_string(), "linux".to_string()]
}

fn default_output_dir() -> String {
    "build".to_string()
}

/// Graphics configuration.
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct GraphicsConfig {
    /// Default window width.
    #[serde(default = "default_width")]
    pub window_width: u32,
    
    /// Default window height.
    #[serde(default = "default_height")]
    pub window_height: u32,
    
    /// Enable VSync by default.
    #[serde(default = "default_true")]
    pub vsync: bool,
    
    /// Preferred upscaler.
    #[serde(default)]
    pub upscaler: String,
}

fn default_width() -> u32 { 1280 }
fn default_height() -> u32 { 720 }
fn default_true() -> bool { true }

impl Project {
    /// Create a new project.
    pub fn create(path: &Path, name: &str) -> Result<Self, ProjectError> {
        // Create project directory
        std::fs::create_dir_all(path)?;
        
        // Create subdirectories
        std::fs::create_dir_all(path.join("assets"))?;
        std::fs::create_dir_all(path.join("assets/textures"))?;
        std::fs::create_dir_all(path.join("assets/models"))?;
        std::fs::create_dir_all(path.join("assets/audio"))?;
        std::fs::create_dir_all(path.join("scenes"))?;
        std::fs::create_dir_all(path.join("scripts"))?;
        
        let manifest = ProjectManifest {
            name: name.to_string(),
            version: "0.1.0".to_string(),
            engine_version: env!("CARGO_PKG_VERSION").to_string(),
            authors: Vec::new(),
            description: String::new(),
            build: BuildConfig::default(),
            graphics: GraphicsConfig::default(),
        };
        
        let project = Self {
            manifest,
            path: path.to_path_buf(),
        };
        
        // Save manifest
        project.save()?;
        
        Ok(project)
    }

    /// Open an existing project.
    pub fn open(path: &Path) -> Result<Self, ProjectError> {
        let manifest_path = path.join("je-project.toml");
        
        if !manifest_path.exists() {
            return Err(ProjectError::NotFound(path.to_path_buf()));
        }
        
        let content = std::fs::read_to_string(&manifest_path)?;
        let manifest: ProjectManifest = toml::from_str(&content)?;
        
        Ok(Self {
            manifest,
            path: path.to_path_buf(),
        })
    }

    /// Save the project manifest.
    pub fn save(&self) -> Result<(), ProjectError> {
        let manifest_path = self.path.join("je-project.toml");
        let content = toml::to_string_pretty(&self.manifest)?;
        std::fs::write(manifest_path, content)?;
        Ok(())
    }

    /// Get the project name.
    pub fn name(&self) -> &str {
        &self.manifest.name
    }

    /// Get the assets directory.
    pub fn assets_dir(&self) -> PathBuf {
        self.path.join("assets")
    }

    /// Get the scenes directory.
    pub fn scenes_dir(&self) -> PathBuf {
        self.path.join("scenes")
    }

    /// Get the scripts directory.
    pub fn scripts_dir(&self) -> PathBuf {
        self.path.join("scripts")
    }
}


