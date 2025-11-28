# Demo Game

A demonstration game showcasing the JE Game Engine capabilities.

## Features Demonstrated

- ✅ Engine initialization and configuration
- ✅ Scene management
- ✅ Input handling (keyboard and mouse)
- ✅ 2D and 3D rendering setup
- ✅ Game object system
- ✅ Basic collision detection
- ✅ Entity management (player, enemies, projectiles)
- ✅ Game loop with delta time
- ✅ Mode switching (2D/3D)

## Controls

| Key | Action |
|-----|--------|
| **WASD** | Move player |
| **Arrow Keys** | Look around (3D mode) |
| **Space** | Shoot projectile |
| **Left Click** | Shoot projectile |
| **Tab** | Switch between 2D and 3D mode |
| **F1** | Toggle debug info |
| **Escape** | Quit game |

## Running the Demo

### Using the CLI

```bash
# From the engine root directory
cd examples/demo-game
je run

# Or in release mode
je run --release
```

### Using Cargo Directly

```bash
# From the engine root directory
cargo run -p demo-game

# Or in release mode
cargo run -p demo-game --release
```

### From the Engine Workspace

```bash
# Add the example to workspace
cargo run --example demo-game
```

## Game Modes

### 2D Mode (Default)
- Top-down view
- Player is a green square
- Enemies are red circles
- Projectiles are yellow circles
- Enemies spawn from screen edges and chase the player

### 3D Mode
- First-person perspective
- WASD for movement
- Arrow keys for camera control
- Same shooting mechanics

## Project Structure

```
demo-game/
├── Cargo.toml           # Project dependencies
├── je-project.toml      # JE Engine project config
├── README.md            # This file
└── src/
    ├── main.rs          # Entry point
    ├── game.rs          # Main game logic
    ├── entities/        # Game entities
    │   ├── mod.rs
    │   ├── player.rs
    │   ├── enemy.rs
    │   └── projectile.rs
    └── systems/         # Game systems
        └── mod.rs
```

## Building for Distribution

```bash
# Using the CLI
je package --target all

# Output will be in ./dist/
```

## Customization

This demo is designed to be a starting point. You can:

1. **Add more enemy types** - Extend the `Enemy` struct or create new entity types
2. **Add power-ups** - Create a new entity type for collectibles
3. **Add levels** - Use the scene system to create multiple levels
4. **Add sound** - When audio is implemented in the engine
5. **Add particles** - When the particle system is implemented

## License

MIT - Same as the JE Game Engine



