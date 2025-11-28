//! Main game state and logic.

use glam::{Vec2, Vec3, Vec4};
use je_engine::{
    Engine, Game,
    input::{KeyCode, MouseButton},
    scene::BasicGameObject,
};

use crate::entities::{Enemy, Player, Projectile};

/// The main demo game state.
pub struct DemoGame {
    /// Player state.
    player: Player,

    /// Enemies in the game.
    enemies: Vec<Enemy>,

    /// Active projectiles.
    projectiles: Vec<Projectile>,

    /// Visual effects (explosions, particles).
    effects: Vec<Effect>,

    /// Power-ups on screen.
    powerups: Vec<PowerUp>,

    /// Current game mode (2D or 3D).
    mode: GameMode,

    /// Show debug information.
    show_debug: bool,

    /// Game score.
    score: u32,

    /// High score.
    high_score: u32,

    /// Time since game start.
    game_time: f32,

    /// Spawn timer for enemies.
    spawn_timer: f32,

    /// Power-up spawn timer.
    powerup_timer: f32,

    /// Current wave number.
    wave: u32,

    /// Enemies killed this wave.
    wave_kills: u32,

    /// Game state.
    state: GameState,

    /// Screen shake intensity.
    screen_shake: f32,

    /// Combo counter.
    combo: u32,

    /// Combo timer.
    combo_timer: f32,

    /// Window size.
    window_size: (u32, u32),

    /// Shoot cooldown.
    shoot_cooldown: f32,
}

/// Game rendering mode.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum GameMode {
    /// 2D top-down mode.
    Mode2D,
    /// 3D first-person mode.
    Mode3D,
}

/// Current game state.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum GameState {
    /// Title screen.
    Title,
    /// Active gameplay.
    Playing,
    /// Player died.
    GameOver,
    /// Paused.
    Paused,
}

/// Visual effect.
pub struct Effect {
    position: Vec2,
    color: Vec4,
    size: f32,
    max_size: f32,
    lifetime: f32,
    max_lifetime: f32,
    effect_type: EffectType,
}

#[derive(Clone, Copy)]
pub enum EffectType {
    Explosion,
    Hit,
    Spawn,
    PowerUpCollect,
}

/// Power-up item.
pub struct PowerUp {
    position: Vec2,
    power_type: PowerUpType,
    lifetime: f32,
    bob_offset: f32,
}

#[derive(Clone, Copy)]
pub enum PowerUpType {
    Health,
    RapidFire,
    Shield,
    ScoreMultiplier,
}

impl DemoGame {
    /// Create a new demo game instance.
    pub fn new() -> Self {
        Self {
            player: Player::new(),
            enemies: Vec::new(),
            projectiles: Vec::new(),
            effects: Vec::new(),
            powerups: Vec::new(),
            mode: GameMode::Mode2D,
            show_debug: false,
            score: 0,
            high_score: 0,
            game_time: 0.0,
            spawn_timer: 0.0,
            powerup_timer: 10.0,
            wave: 1,
            wave_kills: 0,
            state: GameState::Title,
            screen_shake: 0.0,
            combo: 0,
            combo_timer: 0.0,
            window_size: (1280, 720),
            shoot_cooldown: 0.0,
        }
    }

    /// Reset the game to initial state.
    fn reset(&mut self) {
        if self.score > self.high_score {
            self.high_score = self.score;
        }
        self.player = Player::new();
        self.player.position = Vec2::new(
            self.window_size.0 as f32 / 2.0,
            self.window_size.1 as f32 / 2.0,
        );
        self.enemies.clear();
        self.projectiles.clear();
        self.effects.clear();
        self.powerups.clear();
        self.score = 0;
        self.game_time = 0.0;
        self.spawn_timer = 0.0;
        self.powerup_timer = 10.0;
        self.wave = 1;
        self.wave_kills = 0;
        self.combo = 0;
        self.combo_timer = 0.0;
        self.shoot_cooldown = 0.0;
    }

    /// Handle input for the game.
    fn handle_input(&mut self, engine: &mut Engine, delta_time: f32) {
        // Global: Toggle fullscreen with F11 or F12 (works in all states)
        // F12 is a backup in case F11 is captured by the window manager
        if engine.input.is_key_just_pressed(KeyCode::F11)
            || engine.input.is_key_just_pressed(KeyCode::F12)
        {
            engine.toggle_fullscreen();
        }

        match self.state {
            GameState::Title => {
                if engine.input.is_key_just_pressed(KeyCode::Space)
                    || engine.input.is_key_just_pressed(KeyCode::Enter)
                {
                    self.state = GameState::Playing;
                    self.reset();
                    tracing::info!("🎮 Game Started!");
                }
                if engine.input.is_key_just_pressed(KeyCode::Escape) {
                    engine.quit();
                }
            }
            GameState::Playing => {
                self.handle_gameplay_input(engine, delta_time);
            }
            GameState::Paused => {
                if engine.input.is_key_just_pressed(KeyCode::Escape)
                    || engine.input.is_key_just_pressed(KeyCode::P)
                {
                    self.state = GameState::Playing;
                }
            }
            GameState::GameOver => {
                if engine.input.is_key_just_pressed(KeyCode::Space)
                    || engine.input.is_key_just_pressed(KeyCode::Enter)
                {
                    self.state = GameState::Playing;
                    self.reset();
                }
                if engine.input.is_key_just_pressed(KeyCode::Escape) {
                    self.state = GameState::Title;
                }
            }
        }
    }

    fn handle_gameplay_input(&mut self, engine: &mut Engine, delta_time: f32) {
        // Pause
        if engine.input.is_key_just_pressed(KeyCode::Escape)
            || engine.input.is_key_just_pressed(KeyCode::P)
        {
            self.state = GameState::Paused;
            return;
        }

        // Toggle debug info
        if engine.input.is_key_just_pressed(KeyCode::F1) {
            self.show_debug = !self.show_debug;
        }

        // Toggle game mode
        if engine.input.is_key_just_pressed(KeyCode::Tab) {
            self.mode = match self.mode {
                GameMode::Mode2D => {
                    tracing::info!("Switched to 3D mode");
                    GameMode::Mode3D
                }
                GameMode::Mode3D => {
                    tracing::info!("Switched to 2D mode");
                    GameMode::Mode2D
                }
            };
        }

        // Player movement based on mode
        match self.mode {
            GameMode::Mode2D => self.handle_2d_input(engine, delta_time),
            GameMode::Mode3D => self.handle_3d_input(engine, delta_time),
        }

        // Shooting (with cooldown)
        self.shoot_cooldown = (self.shoot_cooldown - delta_time).max(0.0);

        let can_shoot = self.shoot_cooldown <= 0.0;
        let wants_to_shoot = engine.input.is_key_pressed(KeyCode::Space)
            || engine.input.is_mouse_pressed(MouseButton::Left);

        if can_shoot && wants_to_shoot {
            self.shoot();
            // Rapid fire power-up reduces cooldown
            self.shoot_cooldown = if self.player.rapid_fire_timer > 0.0 {
                0.08
            } else {
                0.15
            };
        }
    }

    /// Handle 2D mode input.
    fn handle_2d_input(&mut self, engine: &mut Engine, delta_time: f32) {
        let mut movement = Vec2::ZERO;
        let speed = self.player.speed;

        if engine.input.is_key_pressed(KeyCode::W) || engine.input.is_key_pressed(KeyCode::Up) {
            movement.y -= 1.0;
        }
        if engine.input.is_key_pressed(KeyCode::S) || engine.input.is_key_pressed(KeyCode::Down) {
            movement.y += 1.0;
        }
        if engine.input.is_key_pressed(KeyCode::A) || engine.input.is_key_pressed(KeyCode::Left) {
            movement.x -= 1.0;
        }
        if engine.input.is_key_pressed(KeyCode::D) || engine.input.is_key_pressed(KeyCode::Right) {
            movement.x += 1.0;
        }

        if movement.length_squared() > 0.0 {
            self.player.position += movement.normalize() * speed * delta_time;
        }

        // Keep player in bounds
        let margin = self.player.size + 5.0;
        self.player.position = self.player.position.clamp(
            Vec2::new(margin, margin),
            Vec2::new(
                self.window_size.0 as f32 - margin,
                self.window_size.1 as f32 - margin,
            ),
        );

        // Aim towards mouse (for shooting direction)
        let mouse_pos = engine.input.mouse_position();
        let diff = mouse_pos - self.player.position;
        if diff.length() > 1.0 {
            self.player.aim_direction = diff.normalize();
        }
    }

    /// Handle 3D mode input.
    fn handle_3d_input(&mut self, engine: &mut Engine, delta_time: f32) {
        let speed = self.player.speed * 0.5;
        let look_speed = 2.0;

        // Camera rotation with arrow keys
        if engine.input.is_key_pressed(KeyCode::Left) {
            self.player.yaw += look_speed * delta_time;
        }
        if engine.input.is_key_pressed(KeyCode::Right) {
            self.player.yaw -= look_speed * delta_time;
        }
        if engine.input.is_key_pressed(KeyCode::Up) {
            self.player.pitch = (self.player.pitch + look_speed * delta_time).min(1.5);
        }
        if engine.input.is_key_pressed(KeyCode::Down) {
            self.player.pitch = (self.player.pitch - look_speed * delta_time).max(-1.5);
        }

        // Calculate forward and right vectors
        let forward = Vec3::new(
            self.player.yaw.sin() * self.player.pitch.cos(),
            0.0,
            -self.player.yaw.cos() * self.player.pitch.cos(),
        )
        .normalize();
        let right = forward.cross(Vec3::Y).normalize();

        // WASD movement
        let mut movement = Vec3::ZERO;
        if engine.input.is_key_pressed(KeyCode::W) {
            movement += forward;
        }
        if engine.input.is_key_pressed(KeyCode::S) {
            movement -= forward;
        }
        if engine.input.is_key_pressed(KeyCode::A) {
            movement -= right;
        }
        if engine.input.is_key_pressed(KeyCode::D) {
            movement += right;
        }

        if movement.length_squared() > 0.0 {
            self.player.position_3d += movement.normalize() * speed * delta_time;
        }
    }

    /// Shoot a projectile.
    fn shoot(&mut self) {
        let projectile = match self.mode {
            GameMode::Mode2D => Projectile::new_2d(self.player.position, self.player.aim_direction),
            GameMode::Mode3D => {
                let forward = Vec3::new(
                    self.player.yaw.sin() * self.player.pitch.cos(),
                    self.player.pitch.sin(),
                    -self.player.yaw.cos() * self.player.pitch.cos(),
                )
                .normalize();
                Projectile::new_3d(self.player.position_3d, forward)
            }
        };
        self.projectiles.push(projectile);
    }

    /// Update game entities.
    fn update_entities(&mut self, delta_time: f32) {
        // Update player power-up timers
        self.player.rapid_fire_timer = (self.player.rapid_fire_timer - delta_time).max(0.0);
        self.player.shield_timer = (self.player.shield_timer - delta_time).max(0.0);
        self.player.score_multiplier_timer =
            (self.player.score_multiplier_timer - delta_time).max(0.0);

        // Update projectiles
        let (w, h) = (self.window_size.0 as f32, self.window_size.1 as f32);
        for projectile in &mut self.projectiles {
            projectile.update(delta_time);
        }
        self.projectiles
            .retain(|p| p.is_alive() && p.is_within_bounds(w, h));

        // Update enemies
        for enemy in &mut self.enemies {
            enemy.update(delta_time, self.player.position);
        }

        // Update effects
        for effect in &mut self.effects {
            effect.lifetime -= delta_time;
            let progress = 1.0 - (effect.lifetime / effect.max_lifetime);
            effect.size = effect.max_size * progress;
        }
        self.effects.retain(|e| e.lifetime > 0.0);

        // Update power-ups
        for powerup in &mut self.powerups {
            powerup.lifetime -= delta_time;
            powerup.bob_offset += delta_time * 3.0;
        }
        self.powerups.retain(|p| p.lifetime > 0.0);

        // Update combo timer
        if self.combo > 0 {
            self.combo_timer -= delta_time;
            if self.combo_timer <= 0.0 {
                self.combo = 0;
            }
        }

        // Decay screen shake
        self.screen_shake *= 0.9;

        // Check collisions
        self.check_collisions();

        // Spawn new enemies based on wave
        self.spawn_timer += delta_time;
        let spawn_rate = (2.5 - self.wave as f32 * 0.1).max(0.5);
        if self.spawn_timer >= spawn_rate {
            self.spawn_timer = 0.0;
            self.spawn_enemy();
        }

        // Check for wave completion
        let enemies_per_wave = 5 + self.wave * 3;
        if self.wave_kills >= enemies_per_wave {
            self.wave += 1;
            self.wave_kills = 0;
            tracing::info!("🌊 Wave {} Started!", self.wave);

            // Spawn a power-up at wave transitions
            self.spawn_powerup();
        }

        // Occasional power-up spawns
        self.powerup_timer -= delta_time;
        if self.powerup_timer <= 0.0 {
            self.powerup_timer = 15.0 + rand::random::<f32>() * 10.0;
            self.spawn_powerup();
        }
    }

    /// Check for collisions between entities.
    fn check_collisions(&mut self) {
        let mut enemies_to_remove = Vec::new();
        let mut projectiles_to_remove = Vec::new();
        let mut powerups_to_remove = Vec::new();

        // Projectile vs Enemy collisions
        for (ei, enemy) in self.enemies.iter().enumerate() {
            for (pi, projectile) in self.projectiles.iter().enumerate() {
                let distance = (enemy.position - projectile.position).length();
                if distance < enemy.size + projectile.size {
                    enemies_to_remove.push(ei);
                    projectiles_to_remove.push(pi);

                    // Combo system
                    self.combo += 1;
                    self.combo_timer = 2.0;

                    // Score with multipliers
                    let base_score = 100;
                    let combo_bonus = (self.combo as u32).min(10);
                    let multiplier = if self.player.score_multiplier_timer > 0.0 {
                        2
                    } else {
                        1
                    };
                    let points = base_score * (1 + combo_bonus) * multiplier;
                    self.score += points;
                    self.wave_kills += 1;

                    // Spawn explosion effect
                    self.effects.push(Effect {
                        position: enemy.position,
                        color: Vec4::new(1.0, 0.6, 0.1, 1.0),
                        size: 0.0,
                        max_size: enemy.size * 3.0,
                        lifetime: 0.3,
                        max_lifetime: 0.3,
                        effect_type: EffectType::Explosion,
                    });

                    self.screen_shake = 3.0;
                }
            }

            // Enemy vs Player collision
            if self.player.shield_timer <= 0.0 {
                let player_distance = (enemy.position - self.player.position).length();
                if player_distance < enemy.size + self.player.size {
                    self.player.health = self.player.health.saturating_sub(1);
                    enemies_to_remove.push(ei);
                    self.combo = 0;
                    self.screen_shake = 8.0;

                    // Hit effect
                    self.effects.push(Effect {
                        position: self.player.position,
                        color: Vec4::new(1.0, 0.2, 0.2, 0.8),
                        size: 0.0,
                        max_size: 80.0,
                        lifetime: 0.2,
                        max_lifetime: 0.2,
                        effect_type: EffectType::Hit,
                    });

                    tracing::warn!("💔 Player hit! Health: {}", self.player.health);
                }
            }
        }

        // Power-up collection
        for (pi, powerup) in self.powerups.iter().enumerate() {
            let distance = (powerup.position - self.player.position).length();
            if distance < 30.0 + self.player.size {
                powerups_to_remove.push(pi);

                match powerup.power_type {
                    PowerUpType::Health => {
                        self.player.health = (self.player.health + 3).min(self.player.max_health);
                        tracing::info!("❤️ Health restored!");
                    }
                    PowerUpType::RapidFire => {
                        self.player.rapid_fire_timer = 10.0;
                        tracing::info!("🔥 Rapid Fire activated!");
                    }
                    PowerUpType::Shield => {
                        self.player.shield_timer = 8.0;
                        tracing::info!("🛡️ Shield activated!");
                    }
                    PowerUpType::ScoreMultiplier => {
                        self.player.score_multiplier_timer = 15.0;
                        tracing::info!("⭐ Score Multiplier activated!");
                    }
                }

                // Collection effect
                self.effects.push(Effect {
                    position: powerup.position,
                    color: Vec4::new(0.2, 1.0, 0.5, 1.0),
                    size: 0.0,
                    max_size: 60.0,
                    lifetime: 0.4,
                    max_lifetime: 0.4,
                    effect_type: EffectType::PowerUpCollect,
                });
            }
        }

        // Remove destroyed entities (in reverse order to preserve indices)
        enemies_to_remove.sort();
        enemies_to_remove.dedup();
        for i in enemies_to_remove.into_iter().rev() {
            if i < self.enemies.len() {
                self.enemies.remove(i);
            }
        }

        projectiles_to_remove.sort();
        projectiles_to_remove.dedup();
        for i in projectiles_to_remove.into_iter().rev() {
            if i < self.projectiles.len() {
                self.projectiles.remove(i);
            }
        }

        powerups_to_remove.sort();
        powerups_to_remove.dedup();
        for i in powerups_to_remove.into_iter().rev() {
            if i < self.powerups.len() {
                self.powerups.remove(i);
            }
        }
    }

    /// Spawn a new enemy.
    fn spawn_enemy(&mut self) {
        use rand::Rng;
        let mut rng = rand::thread_rng();

        let w = self.window_size.0 as f32;
        let h = self.window_size.1 as f32;

        let side = rng.gen_range(0..4);
        let position = match side {
            0 => Vec2::new(rng.gen_range(0.0..w), -20.0),    // Top
            1 => Vec2::new(rng.gen_range(0.0..w), h + 20.0), // Bottom
            2 => Vec2::new(-20.0, rng.gen_range(0.0..h)),    // Left
            _ => Vec2::new(w + 20.0, rng.gen_range(0.0..h)), // Right
        };

        // Enemies get faster and tougher as waves progress
        let mut enemy = Enemy::new(position);
        enemy.speed = 80.0 + self.wave as f32 * 10.0;

        self.enemies.push(enemy);

        // Spawn effect
        self.effects.push(Effect {
            position,
            color: Vec4::new(1.0, 0.3, 0.3, 0.5),
            size: 0.0,
            max_size: 40.0,
            lifetime: 0.3,
            max_lifetime: 0.3,
            effect_type: EffectType::Spawn,
        });
    }

    /// Spawn a power-up.
    fn spawn_powerup(&mut self) {
        use rand::Rng;
        let mut rng = rand::thread_rng();

        let margin = 100.0;
        let position = Vec2::new(
            rng.gen_range(margin..(self.window_size.0 as f32 - margin)),
            rng.gen_range(margin..(self.window_size.1 as f32 - margin)),
        );

        let power_type = match rng.gen_range(0..4) {
            0 => PowerUpType::Health,
            1 => PowerUpType::RapidFire,
            2 => PowerUpType::Shield,
            _ => PowerUpType::ScoreMultiplier,
        };

        self.powerups.push(PowerUp {
            position,
            power_type,
            lifetime: 12.0,
            bob_offset: 0.0,
        });
    }

    /// Render the title screen.
    fn render_title(&self, engine: &mut Engine) {
        if let Some(graphics) = engine.graphics_mut() {
            // Dark blue background
            graphics
                .renderer_mut()
                .set_clear_color(0.05, 0.08, 0.15, 1.0);
            let renderer = graphics.renderer_mut().renderer_2d_mut();

            let w = self.window_size.0 as f32;
            let h = self.window_size.1 as f32;

            // Title box with gradient effect
            renderer.draw_rect(
                Vec2::new(w / 2.0 - 220.0, h / 3.0 - 50.0),
                Vec2::new(440.0, 100.0),
                Vec4::new(0.15, 0.2, 0.35, 0.9),
            );
            renderer.draw_rect(
                Vec2::new(w / 2.0 - 200.0, h / 3.0 - 40.0),
                Vec2::new(400.0, 80.0),
                Vec4::new(0.2, 0.5, 0.9, 1.0),
            );

            // Title text
            renderer.draw_text(
                "JE ENGINE DEMO",
                Vec2::new(w / 2.0 - 130.0, h / 3.0 - 20.0),
                32.0,
                Vec4::new(1.0, 1.0, 1.0, 1.0),
            );

            // "Press SPACE to Start" indicator (pulsing)
            let pulse = ((self.game_time * 3.0).sin() * 0.5 + 0.5) * 0.5 + 0.5;
            renderer.draw_rect(
                Vec2::new(w / 2.0 - 150.0, h / 2.0 + 50.0),
                Vec2::new(300.0, 40.0),
                Vec4::new(0.3, 0.7, 0.3, pulse),
            );
            renderer.draw_text(
                "Press SPACE to Start",
                Vec2::new(w / 2.0 - 110.0, h / 2.0 + 58.0),
                24.0,
                Vec4::new(1.0, 1.0, 1.0, pulse),
            );

            // High score display
            if self.high_score > 0 {
                renderer.draw_rect(
                    Vec2::new(w / 2.0 - 100.0, h / 2.0 + 120.0),
                    Vec2::new(200.0, 30.0),
                    Vec4::new(1.0, 0.8, 0.2, 0.8),
                );
                renderer.draw_text(
                    &format!("High Score: {}", self.high_score),
                    Vec2::new(w / 2.0 - 80.0, h / 2.0 + 125.0),
                    20.0,
                    Vec4::new(0.1, 0.1, 0.1, 1.0),
                );
            }

            // Controls hint
            renderer.draw_rect(
                Vec2::new(20.0, h - 130.0),
                Vec2::new(220.0, 110.0),
                Vec4::new(0.1, 0.1, 0.15, 0.9),
            );
            renderer.draw_text(
                "WASD - Move\nSpace/LMB - Shoot\nP/Esc - Pause\nF1 - Debug",
                Vec2::new(30.0, h - 120.0),
                18.0,
                Vec4::new(0.8, 0.8, 0.9, 1.0),
            );
        }
    }

    /// Render the game over screen.
    fn render_game_over(&self, engine: &mut Engine) {
        // First render the game state behind
        self.render_2d_internal(engine);

        if let Some(graphics) = engine.graphics_mut() {
            let renderer = graphics.renderer_mut().renderer_2d_mut();

            let w = self.window_size.0 as f32;
            let h = self.window_size.1 as f32;

            // Overlay
            renderer.draw_rect(
                Vec2::new(0.0, 0.0),
                Vec2::new(w, h),
                Vec4::new(0.0, 0.0, 0.0, 0.7),
            );

            // Game Over box
            renderer.draw_rect(
                Vec2::new(w / 2.0 - 200.0, h / 2.0 - 120.0),
                Vec2::new(400.0, 240.0),
                Vec4::new(0.3, 0.1, 0.1, 0.95),
            );

            // Game Over title
            renderer.draw_text(
                "GAME OVER",
                Vec2::new(w / 2.0 - 85.0, h / 2.0 - 100.0),
                36.0,
                Vec4::new(1.0, 0.3, 0.3, 1.0),
            );

            // Score display
            renderer.draw_rect(
                Vec2::new(w / 2.0 - 100.0, h / 2.0 - 30.0),
                Vec2::new(200.0, 50.0),
                Vec4::new(1.0, 0.8, 0.2, 1.0),
            );
            renderer.draw_text(
                &format!("Score: {}", self.score),
                Vec2::new(w / 2.0 - 65.0, h / 2.0 - 20.0),
                28.0,
                Vec4::new(0.1, 0.1, 0.1, 1.0),
            );

            // Wave reached
            renderer.draw_text(
                &format!("Wave {} reached", self.wave),
                Vec2::new(w / 2.0 - 70.0, h / 2.0 + 35.0),
                20.0,
                Vec4::new(0.8, 0.8, 0.8, 1.0),
            );

            // Retry prompt
            let pulse = ((self.game_time * 3.0).sin() * 0.5 + 0.5) * 0.5 + 0.5;
            renderer.draw_rect(
                Vec2::new(w / 2.0 - 120.0, h / 2.0 + 70.0),
                Vec2::new(240.0, 35.0),
                Vec4::new(0.3, 0.7, 0.3, pulse),
            );
            renderer.draw_text(
                "Press SPACE to Retry",
                Vec2::new(w / 2.0 - 100.0, h / 2.0 + 78.0),
                20.0,
                Vec4::new(1.0, 1.0, 1.0, pulse),
            );
        }
    }

    /// Render the pause screen.
    fn render_paused(&self, engine: &mut Engine) {
        self.render_2d_internal(engine);

        if let Some(graphics) = engine.graphics_mut() {
            let renderer = graphics.renderer_mut().renderer_2d_mut();

            let w = self.window_size.0 as f32;
            let h = self.window_size.1 as f32;

            // Overlay
            renderer.draw_rect(
                Vec2::new(0.0, 0.0),
                Vec2::new(w, h),
                Vec4::new(0.0, 0.0, 0.0, 0.5),
            );

            // Pause box
            renderer.draw_rect(
                Vec2::new(w / 2.0 - 100.0, h / 2.0 - 60.0),
                Vec2::new(200.0, 120.0),
                Vec4::new(0.1, 0.1, 0.2, 0.95),
            );

            // Pause text
            renderer.draw_text(
                "PAUSED",
                Vec2::new(w / 2.0 - 55.0, h / 2.0 - 40.0),
                36.0,
                Vec4::new(1.0, 1.0, 1.0, 1.0),
            );
            renderer.draw_text(
                "Press P to Resume",
                Vec2::new(w / 2.0 - 75.0, h / 2.0 + 10.0),
                18.0,
                Vec4::new(0.7, 0.7, 0.8, 1.0),
            );
            renderer.draw_text(
                "Press ESC for Menu",
                Vec2::new(w / 2.0 - 80.0, h / 2.0 + 35.0),
                18.0,
                Vec4::new(0.7, 0.7, 0.8, 1.0),
            );
        }
    }

    /// Render 2D mode.
    fn render_2d(&self, engine: &mut Engine) {
        self.render_2d_internal(engine);
        self.render_hud(engine);
    }

    fn render_2d_internal(&self, engine: &mut Engine) {
        if let Some(graphics) = engine.graphics_mut() {
            graphics
                .renderer_mut()
                .set_clear_color(0.08, 0.08, 0.12, 1.0);

            // Calculate screen shake offset
            let shake_offset = if self.screen_shake > 0.1 {
                Vec2::new(
                    (rand::random::<f32>() - 0.5) * self.screen_shake,
                    (rand::random::<f32>() - 0.5) * self.screen_shake,
                )
            } else {
                Vec2::ZERO
            };

            let renderer = graphics.renderer_mut().renderer_2d_mut();

            // Draw effects (behind entities)
            for effect in &self.effects {
                let alpha = effect.lifetime / effect.max_lifetime;
                let mut color = effect.color;
                color.w *= alpha;

                match effect.effect_type {
                    EffectType::Explosion => {
                        // Ring effect
                        let inner_size = effect.size * 0.7;
                        renderer.draw_circle(effect.position + shake_offset, effect.size, color);
                        renderer.draw_circle(
                            effect.position + shake_offset,
                            inner_size,
                            Vec4::new(0.08, 0.08, 0.12, 1.0),
                        );
                    }
                    EffectType::Hit | EffectType::Spawn | EffectType::PowerUpCollect => {
                        renderer.draw_circle(effect.position + shake_offset, effect.size, color);
                    }
                }
            }

            // Draw power-ups
            for powerup in &self.powerups {
                let bob = (powerup.bob_offset.sin() * 5.0);
                let pos = powerup.position + Vec2::new(0.0, bob) + shake_offset;

                let (color, inner_color) = match powerup.power_type {
                    PowerUpType::Health => {
                        (Vec4::new(1.0, 0.3, 0.3, 0.9), Vec4::new(1.0, 0.6, 0.6, 1.0))
                    }
                    PowerUpType::RapidFire => {
                        (Vec4::new(1.0, 0.7, 0.2, 0.9), Vec4::new(1.0, 0.9, 0.5, 1.0))
                    }
                    PowerUpType::Shield => {
                        (Vec4::new(0.3, 0.6, 1.0, 0.9), Vec4::new(0.6, 0.8, 1.0, 1.0))
                    }
                    PowerUpType::ScoreMultiplier => {
                        (Vec4::new(0.8, 0.3, 1.0, 0.9), Vec4::new(0.9, 0.6, 1.0, 1.0))
                    }
                };

                // Outer glow
                renderer.draw_circle(pos, 25.0, color);
                // Inner
                renderer.draw_circle(pos, 15.0, inner_color);
            }

            // Draw enemies
            for enemy in &self.enemies {
                let pos = enemy.position + shake_offset;
                // Outer ring
                renderer.draw_circle(pos, enemy.size + 3.0, Vec4::new(0.5, 0.1, 0.1, 0.5));
                // Main body
                renderer.draw_circle(pos, enemy.size, Vec4::new(0.9, 0.2, 0.2, 1.0));
                // Inner detail
                renderer.draw_circle(pos, enemy.size * 0.5, Vec4::new(0.6, 0.1, 0.1, 1.0));
            }

            // Draw projectiles
            for projectile in &self.projectiles {
                let pos = projectile.position + shake_offset;
                // Glow
                renderer.draw_circle(pos, projectile.size + 4.0, Vec4::new(1.0, 1.0, 0.4, 0.3));
                // Core
                renderer.draw_circle(pos, projectile.size, Vec4::new(1.0, 1.0, 0.3, 1.0));
            }

            // Draw player
            let player_pos = self.player.position + shake_offset;

            // Shield effect
            if self.player.shield_timer > 0.0 {
                let shield_pulse = (self.game_time * 8.0).sin() * 0.2 + 0.6;
                renderer.draw_circle(
                    player_pos,
                    self.player.size + 15.0,
                    Vec4::new(0.3, 0.6, 1.0, shield_pulse),
                );
            }

            // Player body
            renderer.draw_rect(
                player_pos - Vec2::new(self.player.size, self.player.size),
                Vec2::new(self.player.size * 2.0, self.player.size * 2.0),
                Vec4::new(0.2, 0.8, 0.3, 1.0),
            );

            // Aim indicator
            let aim_end = player_pos + self.player.aim_direction * 40.0;
            renderer.draw_line(
                player_pos + self.player.aim_direction * self.player.size,
                aim_end,
                Vec4::new(0.5, 1.0, 0.5, 0.7),
                3.0,
            );
        }
    }

    /// Render HUD elements.
    fn render_hud(&self, engine: &mut Engine) {
        if let Some(graphics) = engine.graphics_mut() {
            let renderer = graphics.renderer_mut().renderer_2d_mut();
            let w = self.window_size.0 as f32;

            // Health bar
            let health_bg = Vec4::new(0.2, 0.2, 0.2, 0.8);
            let health_fill = Vec4::new(0.2, 0.8, 0.2, 1.0);
            let health_low = Vec4::new(0.9, 0.2, 0.2, 1.0);

            renderer.draw_rect(Vec2::new(10.0, 10.0), Vec2::new(204.0, 24.0), health_bg);

            let health_pct = self.player.health as f32 / self.player.max_health as f32;
            let health_color = if health_pct < 0.3 {
                health_low
            } else {
                health_fill
            };
            renderer.draw_rect(
                Vec2::new(12.0, 12.0),
                Vec2::new(200.0 * health_pct, 20.0),
                health_color,
            );

            // Score
            renderer.draw_rect(
                Vec2::new(w - 160.0, 10.0),
                Vec2::new(150.0, 30.0),
                Vec4::new(0.1, 0.1, 0.2, 0.8),
            );
            renderer.draw_text(
                &format!("Score: {}", self.score),
                Vec2::new(w - 150.0, 15.0),
                18.0,
                Vec4::new(1.0, 1.0, 1.0, 1.0),
            );

            // Wave indicator
            renderer.draw_rect(
                Vec2::new(w / 2.0 - 50.0, 10.0),
                Vec2::new(100.0, 25.0),
                Vec4::new(0.2, 0.3, 0.5, 0.8),
            );
            renderer.draw_text(
                &format!("Wave {}", self.wave),
                Vec2::new(w / 2.0 - 35.0, 14.0),
                18.0,
                Vec4::new(1.0, 1.0, 1.0, 1.0),
            );

            // Combo display
            if self.combo > 1 {
                let combo_alpha = (self.combo_timer / 2.0).min(1.0);
                let combo_scale = 1.0 + (self.combo as f32 * 0.1).min(0.5);
                renderer.draw_rect(
                    Vec2::new(w / 2.0 - 40.0 * combo_scale, 50.0),
                    Vec2::new(80.0 * combo_scale, 30.0 * combo_scale),
                    Vec4::new(1.0, 0.8, 0.2, combo_alpha),
                );
                renderer.draw_text(
                    &format!("{}x COMBO!", self.combo),
                    Vec2::new(w / 2.0 - 35.0 * combo_scale, 55.0),
                    (16.0 * combo_scale) as f32,
                    Vec4::new(0.1, 0.1, 0.1, combo_alpha),
                );
            }

            // Power-up indicators
            let mut indicator_y = 50.0;
            if self.player.rapid_fire_timer > 0.0 {
                renderer.draw_rect(
                    Vec2::new(10.0, indicator_y),
                    Vec2::new(100.0 * (self.player.rapid_fire_timer / 10.0), 15.0),
                    Vec4::new(1.0, 0.7, 0.2, 0.8),
                );
                indicator_y += 20.0;
            }
            if self.player.shield_timer > 0.0 {
                renderer.draw_rect(
                    Vec2::new(10.0, indicator_y),
                    Vec2::new(100.0 * (self.player.shield_timer / 8.0), 15.0),
                    Vec4::new(0.3, 0.6, 1.0, 0.8),
                );
                indicator_y += 20.0;
            }
            if self.player.score_multiplier_timer > 0.0 {
                renderer.draw_rect(
                    Vec2::new(10.0, indicator_y),
                    Vec2::new(100.0 * (self.player.score_multiplier_timer / 15.0), 15.0),
                    Vec4::new(0.8, 0.3, 1.0, 0.8),
                );
            }

            // Debug info
            if self.show_debug {
                renderer.draw_rect(
                    Vec2::new(10.0, self.window_size.1 as f32 - 80.0),
                    Vec2::new(200.0, 70.0),
                    Vec4::new(0.0, 0.0, 0.0, 0.7),
                );
            }
        }
    }

    /// Render 3D mode.
    fn render_3d(&self, engine: &mut Engine) {
        if let Some(graphics) = engine.graphics_mut() {
            let (width, height) = graphics.size();
            let aspect = width as f32 / height.max(1) as f32;

            // Set up camera
            let forward = Vec3::new(
                self.player.yaw.sin() * self.player.pitch.cos(),
                self.player.pitch.sin(),
                -self.player.yaw.cos() * self.player.pitch.cos(),
            )
            .normalize();

            let view = glam::Mat4::look_at_rh(
                self.player.position_3d,
                self.player.position_3d + forward,
                Vec3::Y,
            );

            let projection = glam::Mat4::perspective_rh(60.0_f32.to_radians(), aspect, 0.1, 1000.0);

            graphics
                .renderer_mut()
                .renderer_3d_mut()
                .set_camera(view, projection);

            graphics
                .renderer_mut()
                .set_clear_color(0.02, 0.02, 0.05, 1.0);

            // Draw ground plane
            let renderer_3d = graphics.renderer_mut().renderer_3d_mut();
            renderer_3d.draw_plane(
                glam::Mat4::from_translation(Vec3::new(0.0, -0.5, 0.0)),
                Vec4::new(0.2, 0.25, 0.3, 1.0),
            );

            // Draw some cubes as obstacles
            for i in 0..8 {
                let angle = i as f32 * std::f32::consts::TAU / 8.0;
                let x = angle.cos() * 8.0;
                let z = angle.sin() * 8.0;
                renderer_3d.draw_cube(
                    glam::Mat4::from_translation(Vec3::new(x, 0.5, z)),
                    Vec4::new(0.4, 0.4, 0.5, 1.0),
                );
            }
        }
    }
}

impl Default for DemoGame {
    fn default() -> Self {
        Self::new()
    }
}

impl Game for DemoGame {
    fn init(&mut self, engine: &mut Engine) {
        tracing::info!("🎮 Demo Game initialized!");

        // Create the main game scene
        engine.scenes.create_scene("Main");

        if let Some(scene) = engine.scenes.get_mut("Main") {
            let player_obj = BasicGameObject::new("Player");
            scene.add_object(Box::new(player_obj));
        }

        engine.scenes.set_active("Main");

        // Initialize player position
        self.player.position = Vec2::new(
            self.window_size.0 as f32 / 2.0,
            self.window_size.1 as f32 / 2.0,
        );
        self.player.position_3d = Vec3::new(0.0, 1.0, 5.0);
    }

    fn update(&mut self, engine: &mut Engine, delta_time: f32) {
        self.game_time += delta_time;

        // Sync window size from graphics context (handles WSL2/Wayland resize issues)
        if let Some(graphics) = engine.graphics() {
            let (w, h) = graphics.size();
            if w > 0 && h > 0 && (w != self.window_size.0 || h != self.window_size.1) {
                tracing::info!(
                    "Window size sync: {}x{} -> {}x{}",
                    self.window_size.0,
                    self.window_size.1,
                    w,
                    h
                );
                self.window_size = (w, h);
                // Keep player within new bounds
                let margin = 50.0;
                self.player.position = self.player.position.clamp(
                    Vec2::new(margin, margin),
                    Vec2::new(w as f32 - margin, h as f32 - margin),
                );
            }
        }

        // Handle input
        self.handle_input(engine, delta_time);

        // Only update game entities if playing
        if self.state == GameState::Playing {
            self.update_entities(delta_time);

            // Check game over
            if self.player.health == 0 {
                self.state = GameState::GameOver;
                if self.score > self.high_score {
                    self.high_score = self.score;
                }
                tracing::info!("💀 Game Over! Score: {} | Wave: {}", self.score, self.wave);
            }
        }

        // Log periodic stats in debug mode
        if self.show_debug && self.state == GameState::Playing {
            if (self.game_time * 2.0) as u32 % 10 == 0 {
                tracing::debug!(
                    "FPS: {:.0} | Enemies: {} | Score: {} | Wave: {}",
                    engine.time.fps(),
                    self.enemies.len(),
                    self.score,
                    self.wave
                );
            }
        }
    }

    fn render(&mut self, engine: &mut Engine) {
        match self.state {
            GameState::Title => self.render_title(engine),
            GameState::Playing => match self.mode {
                GameMode::Mode2D => self.render_2d(engine),
                GameMode::Mode3D => self.render_3d(engine),
            },
            GameState::Paused => self.render_paused(engine),
            GameState::GameOver => self.render_game_over(engine),
        }
    }

    fn on_resize(&mut self, _engine: &mut Engine, width: u32, height: u32) {
        tracing::info!("Window resized to {}x{}", width, height);
        self.window_size = (width, height);

        // Keep player within new bounds
        let margin = 50.0;
        self.player.position = self.player.position.clamp(
            Vec2::new(margin, margin),
            Vec2::new(width as f32 - margin, height as f32 - margin),
        );

        // Re-center player if on title screen
        if self.state == GameState::Title {
            self.player.position = Vec2::new(width as f32 / 2.0, height as f32 / 2.0);
        }
    }

    fn shutdown(&mut self, _engine: &mut Engine) {
        tracing::info!("👋 Demo Game shutting down...");
        tracing::info!(
            "Final Score: {} | High Score: {} | Waves: {}",
            self.score,
            self.high_score,
            self.wave
        );
    }
}
