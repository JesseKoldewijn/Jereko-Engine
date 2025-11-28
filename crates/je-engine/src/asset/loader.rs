//! Asset loaders for different asset types.

use std::path::Path;
use super::AssetError;

/// Trait for asset loaders.
pub trait AssetLoader {
    /// The type of asset this loader produces.
    type Asset;
    
    /// Load an asset from bytes.
    fn load_from_bytes(&self, bytes: &[u8], path: &str) -> Result<Self::Asset, AssetError>;
    
    /// Get the supported file extensions.
    fn extensions(&self) -> &[&str];
    
    /// Check if this loader supports a given file extension.
    fn supports(&self, path: &str) -> bool {
        let ext = Path::new(path)
            .extension()
            .and_then(|e| e.to_str())
            .unwrap_or("");
        self.extensions().iter().any(|&e| e.eq_ignore_ascii_case(ext))
    }
}

/// Loader for texture assets.
pub struct TextureLoader;

impl TextureLoader {
    /// Create a new texture loader.
    pub fn new() -> Self {
        Self
    }
}

impl Default for TextureLoader {
    fn default() -> Self {
        Self::new()
    }
}

impl AssetLoader for TextureLoader {
    type Asset = image::DynamicImage;

    fn load_from_bytes(&self, bytes: &[u8], path: &str) -> Result<Self::Asset, AssetError> {
        image::load_from_memory(bytes).map_err(|e| AssetError::LoadFailed {
            path: path.to_string(),
            reason: e.to_string(),
        })
    }

    fn extensions(&self) -> &[&str] {
        &["png", "jpg", "jpeg", "webp", "gif", "bmp"]
    }
}

/// Loader for mesh assets.
pub struct MeshLoader;

impl MeshLoader {
    /// Create a new mesh loader.
    pub fn new() -> Self {
        Self
    }
}

impl Default for MeshLoader {
    fn default() -> Self {
        Self::new()
    }
}

impl AssetLoader for MeshLoader {
    type Asset = MeshData;

    fn load_from_bytes(&self, bytes: &[u8], path: &str) -> Result<Self::Asset, AssetError> {
        // TODO: Implement actual mesh loading (glTF, OBJ, etc.)
        Err(AssetError::LoadFailed {
            path: path.to_string(),
            reason: "Mesh loading not yet implemented".to_string(),
        })
    }

    fn extensions(&self) -> &[&str] {
        &["gltf", "glb", "obj", "fbx"]
    }
}

/// Raw mesh data from a loaded file.
#[derive(Debug, Clone)]
pub struct MeshData {
    /// Vertex positions.
    pub positions: Vec<[f32; 3]>,
    /// Vertex normals.
    pub normals: Vec<[f32; 3]>,
    /// Texture coordinates.
    pub tex_coords: Vec<[f32; 2]>,
    /// Indices.
    pub indices: Vec<u32>,
}


