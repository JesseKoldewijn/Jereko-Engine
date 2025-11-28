//! Enemy entity.

use glam::Vec2;

/// An enemy entity.
pub struct Enemy {
    /// Position in 2D space.
    pub position: Vec2,

    /// Enemy size (radius for collision).
    pub size: f32,

    /// Movement speed.
    pub speed: f32,

    /// Health points.
    pub health: u32,

    /// Whether the enemy is alive.
    alive: bool,
}

impl Enemy {
    /// Create a new enemy at the given position.
    pub fn new(position: Vec2) -> Self {
        Self {
            position,
            size: 15.0,
            speed: 80.0,
            health: 1,
            alive: true,
        }
    }

    /// Update the enemy (move towards player).
    pub fn update(&mut self, delta_time: f32, player_position: Vec2) {
        if !self.alive {
            return;
        }

        // Move towards the player
        let direction = (player_position - self.position).normalize_or_zero();
        self.position += direction * self.speed * delta_time;
    }

    /// Check if the enemy is alive.
    pub fn is_alive(&self) -> bool {
        self.alive && self.health > 0
    }

    /// Take damage.
    pub fn take_damage(&mut self, amount: u32) {
        self.health = self.health.saturating_sub(amount);
        if self.health == 0 {
            self.alive = false;
        }
    }

    /// Kill the enemy.
    pub fn kill(&mut self) {
        self.alive = false;
        self.health = 0;
    }
}



