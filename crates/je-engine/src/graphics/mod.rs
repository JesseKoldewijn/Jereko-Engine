//! Graphics abstraction layer.
//!
//! This module provides a unified graphics API that works across Vulkan, DX12, and WebGPU.

mod context;
mod error;
mod renderer;
mod resources;
pub mod shaders;
mod upscaling;

pub use context::GraphicsContext;
pub use error::GraphicsError;
pub use renderer::{Renderer, Renderer2D, Renderer3D, RenderPass, Vertex2D, Vertex3D, GpuMesh, DrawCommand3D};
pub use resources::{Texture, TextureFormat, Mesh, Material, Shader};
pub use upscaling::{Upscaler, UpscalerType};
