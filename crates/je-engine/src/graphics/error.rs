//! Graphics error types.

use thiserror::Error;

/// Graphics-related errors.
#[derive(Error, Debug)]
pub enum GraphicsError {
    /// Failed to create graphics instance.
    #[error("Failed to create graphics instance: {0}")]
    InstanceCreation(String),
    
    /// Failed to find a suitable GPU adapter.
    #[error("No suitable GPU adapter found: {0}")]
    NoAdapter(String),
    
    /// Failed to create device.
    #[error("Failed to create device: {0}")]
    DeviceCreation(#[from] wgpu::RequestDeviceError),
    
    /// Surface error.
    #[error("Surface error: {0}")]
    Surface(#[from] wgpu::SurfaceError),
    
    /// Failed to create surface.
    #[error("Failed to create surface: {0}")]
    SurfaceCreation(#[from] wgpu::CreateSurfaceError),
    
    /// Shader compilation error.
    #[error("Shader error: {0}")]
    Shader(String),
    
    /// Texture error.
    #[error("Texture error: {0}")]
    Texture(String),
    
    /// Pipeline error.
    #[error("Pipeline error: {0}")]
    Pipeline(String),
    
    /// Upscaler error.
    #[error("Upscaler error: {0}")]
    Upscaler(String),
    
    /// Generic graphics error.
    #[error("Graphics error: {0}")]
    Other(String),
}


