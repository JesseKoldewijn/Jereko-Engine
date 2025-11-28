//! Scene manager for handling multiple scenes.

use super::Scene;
use std::collections::HashMap;

/// Manages multiple scenes and scene transitions.
pub struct SceneManager {
    /// All loaded scenes.
    scenes: HashMap<String, Scene>,

    /// The currently active scene.
    active_scene: Option<String>,
}

impl Default for SceneManager {
    fn default() -> Self {
        Self::new()
    }
}

impl SceneManager {
    /// Create a new scene manager.
    pub fn new() -> Self {
        Self {
            scenes: HashMap::new(),
            active_scene: None,
        }
    }

    /// Create a new scene and add it to the manager.
    pub fn create_scene(&mut self, name: impl Into<String>) -> &mut Scene {
        let name = name.into();
        self.scenes.insert(name.clone(), Scene::new(&name));
        self.scenes.get_mut(&name).unwrap()
    }

    /// Add an existing scene to the manager.
    pub fn add_scene(&mut self, scene: Scene) {
        let name = scene.name().to_string();
        self.scenes.insert(name, scene);
    }

    /// Remove a scene from the manager.
    pub fn remove_scene(&mut self, name: &str) -> Option<Scene> {
        if self.active_scene.as_deref() == Some(name) {
            self.active_scene = None;
        }
        self.scenes.remove(name)
    }

    /// Set the active scene.
    pub fn set_active(&mut self, name: &str) -> bool {
        if self.scenes.contains_key(name) {
            self.active_scene = Some(name.to_string());
            true
        } else {
            false
        }
    }

    /// Get the active scene.
    pub fn active(&self) -> Option<&Scene> {
        self.active_scene
            .as_ref()
            .and_then(|name| self.scenes.get(name))
    }

    /// Get the active scene mutably.
    pub fn active_mut(&mut self) -> Option<&mut Scene> {
        if let Some(name) = &self.active_scene {
            self.scenes.get_mut(name)
        } else {
            None
        }
    }

    /// Get a scene by name.
    pub fn get(&self, name: &str) -> Option<&Scene> {
        self.scenes.get(name)
    }

    /// Get a scene by name mutably.
    pub fn get_mut(&mut self, name: &str) -> Option<&mut Scene> {
        self.scenes.get_mut(name)
    }

    /// Check if a scene exists.
    pub fn has_scene(&self, name: &str) -> bool {
        self.scenes.contains_key(name)
    }

    /// Get the names of all loaded scenes.
    pub fn scene_names(&self) -> impl Iterator<Item = &str> {
        self.scenes.keys().map(|s| s.as_str())
    }

    /// Get the number of loaded scenes.
    pub fn scene_count(&self) -> usize {
        self.scenes.len()
    }

    /// Update the active scene.
    pub fn update(&mut self, delta_time: f32) {
        if let Some(scene) = self.active_mut() {
            scene.update(delta_time);
        }
    }
}


