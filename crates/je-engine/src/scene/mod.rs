//! Scene graph and game object management.

mod transform;
mod scene;
mod manager;

pub use transform::Transform;
pub use scene::{Scene, SceneNode};
pub use manager::SceneManager;

use std::sync::atomic::{AtomicU64, Ordering};

/// Unique identifier for game objects.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct GameObjectId(u64);

impl GameObjectId {
    /// Generate a new unique ID.
    pub fn new() -> Self {
        static COUNTER: AtomicU64 = AtomicU64::new(1);
        Self(COUNTER.fetch_add(1, Ordering::Relaxed))
    }

    /// Get the raw ID value.
    pub fn raw(&self) -> u64 {
        self.0
    }
}

impl Default for GameObjectId {
    fn default() -> Self {
        Self::new()
    }
}

/// Base trait for all game objects.
pub trait GameObject: Send + Sync {
    /// Get the unique identifier of this object.
    fn id(&self) -> GameObjectId;
    
    /// Get the name of this object.
    fn name(&self) -> &str;
    
    /// Set the name of this object.
    fn set_name(&mut self, name: String);
    
    /// Get the transform of this object.
    fn transform(&self) -> &Transform;
    
    /// Get a mutable reference to the transform.
    fn transform_mut(&mut self) -> &mut Transform;
    
    /// Update this object.
    fn update(&mut self, delta_time: f32);
    
    /// Check if this object is active.
    fn is_active(&self) -> bool;
    
    /// Set whether this object is active.
    fn set_active(&mut self, active: bool);
    
    /// Cast to Any for downcasting.
    fn as_any(&self) -> &dyn std::any::Any;
    
    /// Cast to Any for mutable downcasting.
    fn as_any_mut(&mut self) -> &mut dyn std::any::Any;
}

/// A basic game object implementation.
pub struct BasicGameObject {
    id: GameObjectId,
    name: String,
    transform: Transform,
    active: bool,
}

impl BasicGameObject {
    /// Create a new basic game object.
    pub fn new(name: impl Into<String>) -> Self {
        Self {
            id: GameObjectId::new(),
            name: name.into(),
            transform: Transform::default(),
            active: true,
        }
    }
}

impl GameObject for BasicGameObject {
    fn id(&self) -> GameObjectId {
        self.id
    }

    fn name(&self) -> &str {
        &self.name
    }

    fn set_name(&mut self, name: String) {
        self.name = name;
    }

    fn transform(&self) -> &Transform {
        &self.transform
    }

    fn transform_mut(&mut self) -> &mut Transform {
        &mut self.transform
    }

    fn update(&mut self, _delta_time: f32) {
        // Basic objects don't have custom update logic
    }

    fn is_active(&self) -> bool {
        self.active
    }

    fn set_active(&mut self, active: bool) {
        self.active = active;
    }

    fn as_any(&self) -> &dyn std::any::Any {
        self
    }

    fn as_any_mut(&mut self) -> &mut dyn std::any::Any {
        self
    }
}


