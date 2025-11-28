//! Asset error types.

use thiserror::Error;

/// Asset-related errors.
#[derive(Error, Debug)]
pub enum AssetError {
    /// Asset not found.
    #[error("Asset not found: {0}")]
    NotFound(String),
    
    /// Failed to load asset.
    #[error("Failed to load asset '{path}': {reason}")]
    LoadFailed {
        path: String,
        reason: String,
    },
    
    /// Invalid asset format.
    #[error("Invalid asset format for '{path}': {reason}")]
    InvalidFormat {
        path: String,
        reason: String,
    },
    
    /// IO error.
    #[error("IO error: {0}")]
    Io(#[from] std::io::Error),
    
    /// Image loading error.
    #[error("Image error: {0}")]
    Image(#[from] image::ImageError),
}


