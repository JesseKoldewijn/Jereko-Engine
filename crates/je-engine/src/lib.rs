//! # JE Game Engine
//!
//! A cross-platform game engine supporting 2D and 3D graphics with Vulkan, DX12, and WebGPU backends.
//!
//! ## Features
//!
//! - **Cross-platform**: Windows (Vulkan/DX12), Linux (Vulkan), Web (WebGPU)
//! - **2D & 3D Rendering**: Unified rendering pipeline for both 2D and 3D graphics
//! - **Upscaling**: DLSS, FSR, and XeSS support where available
//! - **Headless Mode**: Run without a window for servers or testing
//!
//! ## Quick Start
//!
//! ```rust,ignore
//! use je_engine::{Engine, EngineConfig, Game};
//!
//! struct MyGame;
//!
//! impl Game for MyGame {
//!     fn init(&mut self, engine: &mut Engine) {
//!         // Initialize your game
//!     }
//!
//!     fn update(&mut self, engine: &mut Engine, delta_time: f32) {
//!         // Update game logic
//!     }
//!
//!     fn render(&mut self, engine: &mut Engine) {
//!         // Render your game
//!     }
//! }
//!
//! fn main() {
//!     let config = EngineConfig::default();
//!     let mut engine = Engine::new(config).expect("Failed to create engine");
//!     let mut game = MyGame;
//!     engine.run(&mut game).expect("Game crashed");
//! }
//! ```

#![warn(missing_docs)]
#![warn(clippy::all)]

pub mod core;
pub mod graphics;
pub mod input;
pub mod scene;
pub mod asset;
pub mod platform;

// Re-exports for convenience
pub use core::{Engine, EngineConfig, EngineError};
pub use graphics::{GraphicsContext, Renderer};
pub use scene::{Scene, SceneManager, GameObject, GameObjectId, Transform};
pub use input::{InputManager, InputEvent, KeyCode, MouseButton};

/// The main game trait that users implement to create their game.
pub trait Game {
    /// Called once when the engine starts, before the main loop.
    fn init(&mut self, engine: &mut Engine);

    /// Called every frame to update game logic.
    /// 
    /// # Arguments
    /// * `engine` - Mutable reference to the engine
    /// * `delta_time` - Time elapsed since the last frame in seconds
    fn update(&mut self, engine: &mut Engine, delta_time: f32);

    /// Called every frame to render the game.
    fn render(&mut self, engine: &mut Engine);

    /// Called when the engine is shutting down.
    fn shutdown(&mut self, _engine: &mut Engine) {}

    /// Called when the window is resized.
    fn on_resize(&mut self, _engine: &mut Engine, _width: u32, _height: u32) {}
}

/// Prelude module for common imports.
pub mod prelude {
    pub use crate::{
        Engine, EngineConfig, Game,
        graphics::{GraphicsContext, Renderer},
        scene::{Scene, GameObject, Transform},
        input::{InputManager, KeyCode, MouseButton},
    };
    pub use glam::{Vec2, Vec3, Vec4, Mat4, Quat};
}


