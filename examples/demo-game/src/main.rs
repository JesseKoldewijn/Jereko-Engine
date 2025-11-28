//! Demo Game - Showcasing JE Game Engine
//!
//! This example demonstrates:
//! - Engine initialization and configuration
//! - Scene management
//! - Input handling
//! - 2D and 3D rendering concepts
//! - Game object system

mod game;
mod entities;
mod systems;

use game::DemoGame;
use je_engine::{Engine, EngineConfig};
use tracing_subscriber::{layer::SubscriberExt, util::SubscriberInitExt};

fn main() {
    // Initialize logging
    tracing_subscriber::registry()
        .with(tracing_subscriber::fmt::layer())
        .with(
            tracing_subscriber::EnvFilter::from_default_env()
                .add_directive("demo_game=debug".parse().unwrap())
                .add_directive("je_engine=info".parse().unwrap())
                .add_directive("wgpu=warn".parse().unwrap()),
        )
        .init();

    tracing::info!("🎮 JE Engine Demo Game");
    tracing::info!("━━━━━━━━━━━━━━━━━━━━━");
    tracing::info!("Controls:");
    tracing::info!("  WASD/Arrows - Move");
    tracing::info!("  Mouse       - Aim");
    tracing::info!("  Space/LMB   - Shoot");
    tracing::info!("  Tab         - Toggle 2D/3D mode");
    tracing::info!("  P/Escape    - Pause");
    tracing::info!("  F1          - Debug info");
    tracing::info!("  F11/F12     - Toggle fullscreen");
    tracing::info!("━━━━━━━━━━━━━━━━━━━━━");
    tracing::info!("Survive waves of enemies, collect power-ups!");

    // Configure the engine
    let config = EngineConfig::builder()
        .with_title("JE Engine Demo")
        .with_size(1280, 720)
        .with_resizable(true)
        .with_vsync(true)
        .build();

    // Create and run the engine
    match Engine::new(config) {
        Ok(engine) => {
            let game = DemoGame::new();
            if let Err(e) = engine.run(game) {
                tracing::error!("Game crashed: {}", e);
                std::process::exit(1);
            }
        }
        Err(e) => {
            tracing::error!("Failed to initialize engine: {}", e);
            std::process::exit(1);
        }
    }
}

