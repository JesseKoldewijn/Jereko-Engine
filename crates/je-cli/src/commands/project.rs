//! Project management commands.

use anyhow::Result;
use console::style;
use std::path::Path;

/// Create the project structure.
pub fn create_project_structure(path: &Path, name: &str, template: &str) -> Result<()> {
    // Create directories
    std::fs::create_dir_all(path)?;
    std::fs::create_dir_all(path.join("src"))?;
    std::fs::create_dir_all(path.join("assets"))?;
    std::fs::create_dir_all(path.join("assets/textures"))?;
    std::fs::create_dir_all(path.join("assets/models"))?;
    std::fs::create_dir_all(path.join("assets/audio"))?;
    std::fs::create_dir_all(path.join("assets/shaders"))?;
    std::fs::create_dir_all(path.join("scenes"))?;

    // Create Cargo.toml
    let cargo_toml = generate_cargo_toml(name);
    std::fs::write(path.join("Cargo.toml"), cargo_toml)?;

    // Create project manifest
    let project_toml = generate_project_toml(name);
    std::fs::write(path.join("je-project.toml"), project_toml)?;

    // Create main.rs based on template
    let main_rs = match template {
        "2d" => generate_main_rs_2d(name),
        "3d" => generate_main_rs_3d(name),
        _ => generate_main_rs_default(name),
    };
    std::fs::write(path.join("src/main.rs"), main_rs)?;

    // Create .gitignore
    let gitignore = generate_gitignore();
    std::fs::write(path.join(".gitignore"), gitignore)?;

    // Create README
    let readme = generate_readme(name);
    std::fs::write(path.join("README.md"), readme)?;

    Ok(())
}

fn generate_cargo_toml(name: &str) -> String {
    format!(
        r#"[package]
name = "{}"
version = "0.1.0"
edition = "2024"

[dependencies]
je-engine = {{ git = "https://github.com/jesse/je-game-engine", features = ["windowed"] }}

# For local development, uncomment this:
# je-engine = {{ path = "../je-game-engine/crates/je-engine", features = ["windowed"] }}

[profile.release]
lto = true
codegen-units = 1
opt-level = 3
"#,
        name
    )
}

fn generate_project_toml(name: &str) -> String {
    format!(
        r#"# JE Game Engine Project Configuration

name = "{}"
version = "0.1.0"
engine_version = "0.1.0"

[build]
targets = ["windows", "linux", "web"]
output_dir = "build"

[graphics]
window_width = 1280
window_height = 720
vsync = true
upscaler = "auto"
"#,
        name
    )
}

fn generate_main_rs_default(name: &str) -> String {
    format!(
        r#"//! {} - A game built with JE Engine

use je_engine::prelude::*;

struct MyGame {{
    // Add your game state here
}}

impl MyGame {{
    fn new() -> Self {{
        Self {{}}
    }}
}}

impl Game for MyGame {{
    fn init(&mut self, engine: &mut Engine) {{
        println!("Game initialized!");
        
        // Create a scene
        engine.scenes.create_scene("Main");
        engine.scenes.set_active("Main");
    }}

    fn update(&mut self, engine: &mut Engine, delta_time: f32) {{
        // Handle input
        if engine.input.is_key_just_pressed(KeyCode::Escape) {{
            engine.quit();
        }}
        
        // Update game logic here
    }}

    fn render(&mut self, engine: &mut Engine) {{
        // Render your game here
    }}
}}

fn main() {{
    let config = EngineConfig::builder()
        .with_title("{}")
        .with_size(1280, 720)
        .with_vsync(true)
        .build();

    let engine = Engine::new(config).expect("Failed to create engine");
    let game = MyGame::new();
    
    engine.run(game).expect("Game crashed");
}}
"#,
        name, name
    )
}

fn generate_main_rs_2d(name: &str) -> String {
    format!(
        r#"//! {} - A 2D game built with JE Engine

use je_engine::prelude::*;

struct MyGame {{
    player_pos: Vec2,
    player_speed: f32,
}}

impl MyGame {{
    fn new() -> Self {{
        Self {{
            player_pos: Vec2::new(640.0, 360.0),
            player_speed: 200.0,
        }}
    }}
}}

impl Game for MyGame {{
    fn init(&mut self, engine: &mut Engine) {{
        println!("2D Game initialized!");
        
        engine.scenes.create_scene("Main");
        engine.scenes.set_active("Main");
    }}

    fn update(&mut self, engine: &mut Engine, delta_time: f32) {{
        // Movement
        let mut movement = Vec2::ZERO;
        
        if engine.input.is_key_pressed(KeyCode::W) || engine.input.is_key_pressed(KeyCode::Up) {{
            movement.y -= 1.0;
        }}
        if engine.input.is_key_pressed(KeyCode::S) || engine.input.is_key_pressed(KeyCode::Down) {{
            movement.y += 1.0;
        }}
        if engine.input.is_key_pressed(KeyCode::A) || engine.input.is_key_pressed(KeyCode::Left) {{
            movement.x -= 1.0;
        }}
        if engine.input.is_key_pressed(KeyCode::D) || engine.input.is_key_pressed(KeyCode::Right) {{
            movement.x += 1.0;
        }}
        
        if movement.length_squared() > 0.0 {{
            self.player_pos += movement.normalize() * self.player_speed * delta_time;
        }}
        
        if engine.input.is_key_just_pressed(KeyCode::Escape) {{
            engine.quit();
        }}
    }}

    fn render(&mut self, engine: &mut Engine) {{
        if let Some(graphics) = engine.graphics_mut() {{
            // Draw player as a rectangle
            graphics.renderer_mut().renderer_2d_mut().draw_rect(
                self.player_pos - Vec2::new(25.0, 25.0),
                Vec2::new(50.0, 50.0),
                Vec4::new(0.2, 0.6, 1.0, 1.0),
            );
        }}
    }}
}}

fn main() {{
    let config = EngineConfig::builder()
        .with_title("{}")
        .with_size(1280, 720)
        .with_vsync(true)
        .build();

    let engine = Engine::new(config).expect("Failed to create engine");
    let game = MyGame::new();
    
    engine.run(game).expect("Game crashed");
}}
"#,
        name, name
    )
}

fn generate_main_rs_3d(name: &str) -> String {
    format!(
        r#"//! {} - A 3D game built with JE Engine

use je_engine::prelude::*;

struct MyGame {{
    camera_pos: Vec3,
    camera_yaw: f32,
    camera_pitch: f32,
}}

impl MyGame {{
    fn new() -> Self {{
        Self {{
            camera_pos: Vec3::new(0.0, 2.0, 5.0),
            camera_yaw: 0.0,
            camera_pitch: 0.0,
        }}
    }}
}}

impl Game for MyGame {{
    fn init(&mut self, engine: &mut Engine) {{
        println!("3D Game initialized!");
        
        engine.scenes.create_scene("Main");
        engine.scenes.set_active("Main");
    }}

    fn update(&mut self, engine: &mut Engine, delta_time: f32) {{
        let move_speed = 5.0 * delta_time;
        let look_speed = 2.0 * delta_time;
        
        // Camera rotation
        if engine.input.is_key_pressed(KeyCode::Left) {{
            self.camera_yaw += look_speed;
        }}
        if engine.input.is_key_pressed(KeyCode::Right) {{
            self.camera_yaw -= look_speed;
        }}
        if engine.input.is_key_pressed(KeyCode::Up) {{
            self.camera_pitch = (self.camera_pitch + look_speed).min(1.5);
        }}
        if engine.input.is_key_pressed(KeyCode::Down) {{
            self.camera_pitch = (self.camera_pitch - look_speed).max(-1.5);
        }}
        
        // Calculate forward and right vectors
        let forward = Vec3::new(
            self.camera_yaw.sin() * self.camera_pitch.cos(),
            self.camera_pitch.sin(),
            -self.camera_yaw.cos() * self.camera_pitch.cos(),
        ).normalize();
        let right = forward.cross(Vec3::Y).normalize();
        
        // Camera movement
        if engine.input.is_key_pressed(KeyCode::W) {{
            self.camera_pos += forward * move_speed;
        }}
        if engine.input.is_key_pressed(KeyCode::S) {{
            self.camera_pos -= forward * move_speed;
        }}
        if engine.input.is_key_pressed(KeyCode::A) {{
            self.camera_pos -= right * move_speed;
        }}
        if engine.input.is_key_pressed(KeyCode::D) {{
            self.camera_pos += right * move_speed;
        }}
        
        if engine.input.is_key_just_pressed(KeyCode::Escape) {{
            engine.quit();
        }}
    }}

    fn render(&mut self, engine: &mut Engine) {{
        if let Some(graphics) = engine.graphics_mut() {{
            // Set up camera
            let forward = Vec3::new(
                self.camera_yaw.sin() * self.camera_pitch.cos(),
                self.camera_pitch.sin(),
                -self.camera_yaw.cos() * self.camera_pitch.cos(),
            ).normalize();
            
            let view = Mat4::look_at_rh(
                self.camera_pos,
                self.camera_pos + forward,
                Vec3::Y,
            );
            
            let (width, height) = graphics.size();
            let projection = Mat4::perspective_rh(
                60.0_f32.to_radians(),
                width as f32 / height as f32,
                0.1,
                1000.0,
            );
            
            graphics.renderer_mut().renderer_3d_mut().set_camera(view, projection);
        }}
    }}
}}

fn main() {{
    let config = EngineConfig::builder()
        .with_title("{}")
        .with_size(1280, 720)
        .with_vsync(true)
        .build();

    let engine = Engine::new(config).expect("Failed to create engine");
    let game = MyGame::new();
    
    engine.run(game).expect("Game crashed");
}}
"#,
        name, name
    )
}

fn generate_gitignore() -> &'static str {
    r#"# Build artifacts
/target/
/build/
/dist/

# IDE
.idea/
.vscode/
*.swp
*.swo

# OS
.DS_Store
Thumbs.db

# Logs
*.log

# Temporary files
*.tmp
*.temp
"#
}

fn generate_readme(name: &str) -> String {
    format!(
        r#"# {}

A game built with [JE Game Engine](https://github.com/jesse/je-game-engine).

## Getting Started

### Prerequisites

- [Rust](https://rustup.rs/) (latest stable)
- JE CLI: `cargo install --git https://github.com/jesse/je-game-engine je-cli`

### Running the Game

```bash
# Development mode
je run

# Release mode (optimized)
je run --release
```

### Building for Distribution

```bash
# Build for your current platform
je build --release

# Build for all platforms
je build --release --target all

# Package for distribution
je package --target all
```

### Opening the Editor

```bash
je editor
```

## Project Structure

```
{}/
├── src/           # Game source code
├── assets/        # Game assets
│   ├── textures/
│   ├── models/
│   ├── audio/
│   └── shaders/
├── scenes/        # Scene files
├── Cargo.toml     # Rust dependencies
└── je-project.toml # JE Engine project config
```

## License

MIT
"#,
        name, name
    )
}


