//! Scene graph implementation.

use std::collections::HashMap;
use super::{GameObject, GameObjectId};

/// A scene containing game objects in a hierarchical structure.
pub struct Scene {
    /// Name of the scene.
    name: String,
    
    /// Root nodes of the scene.
    root_nodes: Vec<SceneNode>,
    
    /// All objects by ID for quick lookup.
    objects: HashMap<GameObjectId, Box<dyn GameObject>>,
    
    /// Parent-child relationships.
    hierarchy: HashMap<GameObjectId, GameObjectId>,
}

impl Scene {
    /// Create a new empty scene.
    pub fn new(name: impl Into<String>) -> Self {
        Self {
            name: name.into(),
            root_nodes: Vec::new(),
            objects: HashMap::new(),
            hierarchy: HashMap::new(),
        }
    }

    /// Get the name of the scene.
    pub fn name(&self) -> &str {
        &self.name
    }

    /// Set the name of the scene.
    pub fn set_name(&mut self, name: impl Into<String>) {
        self.name = name.into();
    }

    /// Add a game object to the scene at the root level.
    pub fn add_object(&mut self, object: Box<dyn GameObject>) -> GameObjectId {
        let id = object.id();
        self.root_nodes.push(SceneNode {
            object_id: id,
            children: Vec::new(),
        });
        self.objects.insert(id, object);
        id
    }

    /// Add a game object as a child of another.
    pub fn add_child(&mut self, parent_id: GameObjectId, object: Box<dyn GameObject>) -> Option<GameObjectId> {
        let child_id = object.id();
        
        // Find and update parent node
        if Self::add_child_to_nodes(&mut self.root_nodes, parent_id, child_id) {
            self.hierarchy.insert(child_id, parent_id);
            self.objects.insert(child_id, object);
            Some(child_id)
        } else {
            None
        }
    }

    fn add_child_to_nodes(nodes: &mut Vec<SceneNode>, parent_id: GameObjectId, child_id: GameObjectId) -> bool {
        for node in nodes {
            if node.object_id == parent_id {
                node.children.push(SceneNode {
                    object_id: child_id,
                    children: Vec::new(),
                });
                return true;
            }
            // Recursively search children
            if Self::add_child_to_nodes(&mut node.children, parent_id, child_id) {
                return true;
            }
        }
        false
    }

    /// Get an object by ID.
    pub fn get_object(&self, id: GameObjectId) -> Option<&dyn GameObject> {
        self.objects.get(&id).map(|o| o.as_ref())
    }

    /// Get a mutable reference to an object by ID.
    pub fn get_object_mut(&mut self, id: GameObjectId) -> Option<&mut Box<dyn GameObject>> {
        self.objects.get_mut(&id)
    }

    /// Remove an object from the scene.
    pub fn remove_object(&mut self, id: GameObjectId) -> Option<Box<dyn GameObject>> {
        // Remove from hierarchy
        self.hierarchy.remove(&id);
        
        // Remove from parent's children
        Self::remove_from_nodes(&mut self.root_nodes, id);
        
        // Remove and return the object
        self.objects.remove(&id)
    }

    fn remove_from_nodes(nodes: &mut Vec<SceneNode>, id: GameObjectId) -> bool {
        if let Some(pos) = nodes.iter().position(|n| n.object_id == id) {
            nodes.remove(pos);
            return true;
        }
        
        for node in nodes {
            if Self::remove_from_nodes(&mut node.children, id) {
                return true;
            }
        }
        
        false
    }

    /// Get the parent of an object.
    pub fn get_parent(&self, id: GameObjectId) -> Option<GameObjectId> {
        self.hierarchy.get(&id).copied()
    }

    /// Get all root nodes.
    pub fn root_nodes(&self) -> &[SceneNode] {
        &self.root_nodes
    }

    /// Get the number of objects in the scene.
    pub fn object_count(&self) -> usize {
        self.objects.len()
    }

    /// Update all objects in the scene.
    pub fn update(&mut self, delta_time: f32) {
        for object in self.objects.values_mut() {
            if object.is_active() {
                object.update(delta_time);
            }
        }
    }

    /// Find objects by name.
    pub fn find_by_name(&self, name: &str) -> Vec<GameObjectId> {
        self.objects
            .iter()
            .filter(|(_, obj)| obj.name() == name)
            .map(|(id, _)| *id)
            .collect()
    }

    /// Iterate over all objects.
    pub fn iter(&self) -> impl Iterator<Item = &dyn GameObject> {
        self.objects.values().map(|o| o.as_ref())
    }

    /// Iterate over all objects mutably.
    pub fn iter_mut(&mut self) -> impl Iterator<Item = &mut Box<dyn GameObject>> {
        self.objects.values_mut()
    }
}

/// A node in the scene hierarchy.
#[derive(Debug, Clone)]
pub struct SceneNode {
    /// The object at this node.
    pub object_id: GameObjectId,
    
    /// Child nodes.
    pub children: Vec<SceneNode>,
}

impl SceneNode {
    /// Create a new scene node.
    pub fn new(object_id: GameObjectId) -> Self {
        Self {
            object_id,
            children: Vec::new(),
        }
    }
}

