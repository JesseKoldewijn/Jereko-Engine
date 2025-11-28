//! Engine error types.

use thiserror::Error;

/// Main error type for the engine.
#[derive(Error, Debug)]
pub enum EngineError {
    /// Graphics-related error.
    #[error("Graphics error: {0}")]
    Graphics(#[from] crate::graphics::GraphicsError),
    
    /// Window creation or management error.
    #[error("Window error: {0}")]
    Window(String),
    
    /// Asset loading error.
    #[error("Asset error: {0}")]
    Asset(#[from] crate::asset::AssetError),
    
    /// Platform-specific error.
    #[error("Platform error: {0}")]
    Platform(String),
    
    /// Configuration error.
    #[error("Configuration error: {0}")]
    Config(String),
    
    /// Generic internal error.
    #[error("Internal error: {0}")]
    Internal(String),
}


