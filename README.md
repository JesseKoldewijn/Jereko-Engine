# JE Game Engine

A cross-platform game engine built in Rust with support for 2D and 3D graphics, targeting Windows (Vulkan/DX12), Linux (Vulkan), and Web (WebGPU).

## Features

-   **Cross-Platform Rendering**
    -   Vulkan on Windows and Linux
    -   DirectX 12 on Windows
    -   WebGPU on Web (WASM)
-   **2D & 3D Graphics**
    -   Unified rendering pipeline
    -   Sprite and mesh rendering
    -   Material system
-   **Upscaling Technologies**

    -   NVIDIA DLSS (on supported hardware)
    -   AMD FSR (works everywhere, including web)
    -   Intel XeSS (on supported hardware)

-   **Developer Tools**
    -   Visual Editor (`je-editor`)
    -   Command-line interface (`je`)
    -   Hot-reload support

## Project Structure

```
je-game-engine/
├── crates/
│   ├── je-engine/     # Core engine library
│   ├── je-editor/     # Visual editor application
│   └── je-cli/        # Command-line interface
├── examples/          # Example games
└── assets/            # Shared development assets
```

## Quick Start

### Prerequisites

-   [Rust](https://rustup.rs/) (stable, 1.75+)
-   For Linux: Vulkan SDK
-   For Web: `wasm-bindgen-cli` (`cargo install wasm-bindgen-cli`)

### Installation

```bash
# Clone the repository
git clone https://github.com/jesse/je-game-engine.git
cd je-game-engine

# Install the CLI globally
cargo install --path crates/je-cli

# Or run directly from the workspace
cargo cli --help
```

### Creating a New Game

```bash
# Create a new project
je new my-awesome-game

# Or with a specific template
je new my-2d-game --template 2d
je new my-3d-game --template 3d

cd my-awesome-game
```

### Running Your Game

```bash
# Development mode
je run

# Release mode (optimized)
je run --release
```

### Opening the Editor

```bash
je editor
```

### Building for Distribution

```bash
# Build for your current platform
je build --release

# Build for all platforms
je build --release --target all

# Package for distribution
je package --target all --output dist/
```

## CLI Commands

```
je new <name>          Create a new game project
je init                Initialize a project in current directory
je run [--release]     Run the game
je build [--target]    Build the game
je editor              Open the visual editor
je package             Package for distribution
je assets import       Import assets
je assets list         List project assets
je clean               Clean build artifacts
je check               Check for issues
je update              Update dependencies
je info                Show project/environment info
je config              Manage CLI configuration
```

## Using as a Library

You can use `je-engine` directly as a library in your Rust project:

```toml
[dependencies]
je-engine = { git = "https://github.com/jesse/je-game-engine" }
```

```rust
use je_engine::prelude::*;

struct MyGame {
    // Your game state
}

impl Game for MyGame {
    fn init(&mut self, engine: &mut Engine) {
        // Initialize your game
    }

    fn update(&mut self, engine: &mut Engine, delta_time: f32) {
        // Update game logic
    }

    fn render(&mut self, engine: &mut Engine) {
        // Render your game
    }
}

fn main() {
    let config = EngineConfig::builder()
        .with_title("My Game")
        .with_size(1280, 720)
        .build();

    let engine = Engine::new(config).expect("Failed to create engine");
    engine.run(MyGame {}).expect("Game crashed");
}
```

### Headless Mode

For servers, testing, or custom pipelines:

```rust
let config = EngineConfig::builder()
    .headless()
    .build();

let mut engine = Engine::new(config)?;
let mut game = MyGame::new();

// Manual game loop
loop {
    engine.tick(&mut game)?;
    // Custom logic here
}
```

## Platform Support

| Platform | Graphics API | DLSS | FSR  | XeSS |
| -------- | ------------ | ---- | ---- | ---- |
| Windows  | Vulkan/DX12  | ✅   | ✅   | ✅   |
| Linux    | Vulkan       | ✅   | ✅   | ❌   |
| Web      | WebGPU       | ❌   | ✅\* | ❌   |

\*FSR on web uses a compute shader implementation

## Development

### Building the Engine

```bash
# Build all crates
cargo build

# Run tests
cargo test

# Run the editor in development mode
cargo editor

# Build for web
cargo build-web
```

### Project Configuration

Each game project has a `je-project.toml` file:

```toml
name = "my-game"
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
```

## Architecture

### Engine Core (`je-engine`)

-   **Graphics**: wgpu-based rendering abstraction
-   **Input**: Keyboard, mouse, and gamepad input
-   **Scene**: Hierarchical scene graph with game objects
-   **Assets**: Texture, mesh, and audio loading
-   **Platform**: OS-specific integrations

### Editor (`je-editor`)

-   Scene hierarchy and inspector panels
-   3D viewport with camera controls
-   Asset browser
-   Project management

### CLI (`je-cli`)

-   Project scaffolding
-   Build automation
-   Asset pipeline
-   Packaging and distribution

## License

MIT OR Apache-2.0
