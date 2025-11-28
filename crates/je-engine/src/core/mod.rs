//! Core engine functionality.

mod engine;
pub mod config;
mod error;
mod time;

pub use engine::Engine;
pub use config::{EngineConfig, EngineConfigBuilder, GraphicsBackend, UpscalerConfig, UpscalerTechnology, UpscalerQuality};
pub use error::EngineError;
pub use time::Time;

