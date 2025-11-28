//! Asset management system.

mod manager;
mod loader;
mod error;

pub use manager::AssetManager;
pub use loader::{AssetLoader, TextureLoader, MeshLoader};
pub use error::AssetError;

use std::sync::atomic::{AtomicU64, Ordering};

/// Unique identifier for assets.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct AssetId(u64);

impl AssetId {
    /// Generate a new unique asset ID.
    pub fn new() -> Self {
        static COUNTER: AtomicU64 = AtomicU64::new(1);
        Self(COUNTER.fetch_add(1, Ordering::Relaxed))
    }

    /// Get the raw ID value.
    pub fn raw(&self) -> u64 {
        self.0
    }
}

impl Default for AssetId {
    fn default() -> Self {
        Self::new()
    }
}

/// Asset state.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum AssetState {
    /// Asset is not loaded.
    Unloaded,
    /// Asset is currently loading.
    Loading,
    /// Asset is loaded and ready to use.
    Loaded,
    /// Asset failed to load.
    Failed,
}

/// Asset metadata.
#[derive(Debug, Clone)]
pub struct AssetMeta {
    /// Unique identifier.
    pub id: AssetId,
    
    /// Asset name/path.
    pub path: String,
    
    /// Current state.
    pub state: AssetState,
    
    /// Size in bytes (if known).
    pub size: Option<usize>,
}


