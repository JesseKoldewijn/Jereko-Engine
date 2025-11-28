//! Asset manager implementation.

use std::collections::HashMap;
use std::path::{Path, PathBuf};
use std::sync::Arc;

use super::{AssetId, AssetMeta, AssetState, AssetError};
use crate::graphics::{Texture, Mesh, Vertex3D};

/// Manages loading and caching of game assets.
pub struct AssetManager {
    /// Base path for assets.
    base_path: PathBuf,
    
    /// Loaded textures.
    textures: HashMap<AssetId, Arc<Texture>>,
    
    /// Texture path to ID mapping.
    texture_paths: HashMap<String, AssetId>,
    
    /// Loaded meshes.
    meshes: HashMap<AssetId, Arc<Mesh>>,
    
    /// Mesh path to ID mapping.
    mesh_paths: HashMap<String, AssetId>,
    
    /// Asset metadata.
    metadata: HashMap<AssetId, AssetMeta>,
}

impl Default for AssetManager {
    fn default() -> Self {
        Self::new()
    }
}

impl AssetManager {
    /// Create a new asset manager.
    pub fn new() -> Self {
        Self {
            base_path: PathBuf::from("assets"),
            textures: HashMap::new(),
            texture_paths: HashMap::new(),
            meshes: HashMap::new(),
            mesh_paths: HashMap::new(),
            metadata: HashMap::new(),
        }
    }

    /// Set the base path for assets.
    pub fn set_base_path(&mut self, path: impl Into<PathBuf>) {
        self.base_path = path.into();
    }

    /// Get the base path for assets.
    pub fn base_path(&self) -> &Path {
        &self.base_path
    }

    /// Resolve a relative asset path to an absolute path.
    pub fn resolve_path(&self, path: &str) -> PathBuf {
        self.base_path.join(path)
    }

    /// Load a texture from a file.
    pub fn load_texture(
        &mut self,
        device: &wgpu::Device,
        queue: &wgpu::Queue,
        path: &str,
    ) -> Result<AssetId, AssetError> {
        // Check if already loaded
        if let Some(&id) = self.texture_paths.get(path) {
            return Ok(id);
        }

        let full_path = self.resolve_path(path);
        let bytes = std::fs::read(&full_path)?;
        
        let texture = Texture::from_bytes(device, queue, &bytes, path)?;
        
        let id = AssetId::new();
        let meta = AssetMeta {
            id,
            path: path.to_string(),
            state: AssetState::Loaded,
            size: Some(bytes.len()),
        };

        self.textures.insert(id, Arc::new(texture));
        self.texture_paths.insert(path.to_string(), id);
        self.metadata.insert(id, meta);

        tracing::debug!("Loaded texture: {}", path);
        Ok(id)
    }

    /// Load a texture from bytes (for embedded assets).
    pub fn load_texture_from_bytes(
        &mut self,
        device: &wgpu::Device,
        queue: &wgpu::Queue,
        bytes: &[u8],
        name: &str,
    ) -> Result<AssetId, AssetError> {
        // Check if already loaded
        if let Some(&id) = self.texture_paths.get(name) {
            return Ok(id);
        }

        let texture = Texture::from_bytes(device, queue, bytes, name)?;
        
        let id = AssetId::new();
        let meta = AssetMeta {
            id,
            path: name.to_string(),
            state: AssetState::Loaded,
            size: Some(bytes.len()),
        };

        self.textures.insert(id, Arc::new(texture));
        self.texture_paths.insert(name.to_string(), id);
        self.metadata.insert(id, meta);

        tracing::debug!("Loaded texture from bytes: {}", name);
        Ok(id)
    }

    /// Get a loaded texture by ID.
    pub fn get_texture(&self, id: AssetId) -> Option<Arc<Texture>> {
        self.textures.get(&id).cloned()
    }

    /// Get a texture by path.
    pub fn get_texture_by_path(&self, path: &str) -> Option<Arc<Texture>> {
        self.texture_paths.get(path).and_then(|id| self.textures.get(id).cloned())
    }

    /// Unload a texture.
    pub fn unload_texture(&mut self, id: AssetId) -> bool {
        if let Some(meta) = self.metadata.remove(&id) {
            self.texture_paths.remove(&meta.path);
            self.textures.remove(&id);
            true
        } else {
            false
        }
    }

    /// Load a mesh from vertices and indices.
    pub fn create_mesh(
        &mut self,
        device: &wgpu::Device,
        vertices: &[Vertex3D],
        indices: &[u32],
        name: &str,
    ) -> AssetId {
        let mesh = Mesh::new(
            device,
            bytemuck::cast_slice(vertices),
            indices,
            name,
        );
        
        let id = AssetId::new();
        let meta = AssetMeta {
            id,
            path: name.to_string(),
            state: AssetState::Loaded,
            size: Some(std::mem::size_of_val(vertices) + std::mem::size_of_val(indices)),
        };

        self.meshes.insert(id, Arc::new(mesh));
        self.mesh_paths.insert(name.to_string(), id);
        self.metadata.insert(id, meta);

        tracing::debug!("Created mesh: {}", name);
        id
    }

    /// Get a loaded mesh by ID.
    pub fn get_mesh(&self, id: AssetId) -> Option<Arc<Mesh>> {
        self.meshes.get(&id).cloned()
    }

    /// Get a mesh by path.
    pub fn get_mesh_by_path(&self, path: &str) -> Option<Arc<Mesh>> {
        self.mesh_paths.get(path).and_then(|id| self.meshes.get(id).cloned())
    }

    /// Get asset metadata.
    pub fn get_metadata(&self, id: AssetId) -> Option<&AssetMeta> {
        self.metadata.get(&id)
    }

    /// Get the number of loaded assets.
    pub fn asset_count(&self) -> usize {
        self.metadata.len()
    }

    /// Get memory usage estimate in bytes.
    pub fn memory_usage(&self) -> usize {
        self.metadata.values()
            .filter_map(|m| m.size)
            .sum()
    }

    /// Clear all loaded assets.
    pub fn clear(&mut self) {
        self.textures.clear();
        self.texture_paths.clear();
        self.meshes.clear();
        self.mesh_paths.clear();
        self.metadata.clear();
        tracing::info!("Cleared all assets");
    }

    /// List all loaded asset paths.
    pub fn list_assets(&self) -> Vec<&str> {
        self.metadata.values()
            .map(|m| m.path.as_str())
            .collect()
    }
}
