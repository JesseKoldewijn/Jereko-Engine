//! Player entity.

use glam::{Vec2, Vec3};

/// The player entity.
pub struct Player {
    /// 2D position.
    pub position: Vec2,

    /// 3D position.
    pub position_3d: Vec3,

    /// Player size (radius for collision).
    pub size: f32,

    /// Movement speed.
    pub speed: f32,

    /// Camera yaw (for 3D mode).
    pub yaw: f32,

    /// Camera pitch (for 3D mode).
    pub pitch: f32,

    /// Player health.
    pub health: u32,

    /// Maximum health.
    pub max_health: u32,

    /// Aim direction (normalized).
    pub aim_direction: Vec2,

    /// Rapid fire power-up timer.
    pub rapid_fire_timer: f32,

    /// Shield power-up timer.
    pub shield_timer: f32,

    /// Score multiplier power-up timer.
    pub score_multiplier_timer: f32,
}

impl Player {
    /// Create a new player.
    pub fn new() -> Self {
        Self {
            position: Vec2::new(640.0, 360.0),
            position_3d: Vec3::new(0.0, 1.0, 5.0),
            size: 20.0,
            speed: 300.0,
            yaw: 0.0,
            pitch: 0.0,
            health: 10,
            max_health: 10,
            aim_direction: Vec2::new(0.0, -1.0),
            rapid_fire_timer: 0.0,
            shield_timer: 0.0,
            score_multiplier_timer: 0.0,
        }
    }

    /// Check if the player is alive.
    pub fn is_alive(&self) -> bool {
        self.health > 0
    }

    /// Heal the player.
    pub fn heal(&mut self, amount: u32) {
        self.health = (self.health + amount).min(self.max_health);
    }

    /// Take damage.
    pub fn take_damage(&mut self, amount: u32) {
        self.health = self.health.saturating_sub(amount);
    }
}

impl Default for Player {
    fn default() -> Self {
        Self::new()
    }
}
