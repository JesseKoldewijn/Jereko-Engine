//! Projectile entity.

use glam::{Vec2, Vec3};

/// A projectile fired by the player.
pub struct Projectile {
    /// 2D position.
    pub position: Vec2,

    /// 3D position.
    pub position_3d: Vec3,

    /// 2D velocity.
    velocity: Vec2,

    /// 3D velocity.
    velocity_3d: Vec3,

    /// Projectile size (radius).
    pub size: f32,

    /// Movement speed.
    speed: f32,

    /// Lifetime remaining.
    lifetime: f32,

    /// Whether this is a 2D or 3D projectile.
    is_3d: bool,
}

impl Projectile {
    /// Create a new 2D projectile.
    pub fn new_2d(position: Vec2, direction: Vec2) -> Self {
        Self {
            position,
            position_3d: Vec3::ZERO,
            velocity: direction.normalize_or_zero(),
            velocity_3d: Vec3::ZERO,
            size: 5.0,
            speed: 500.0,
            lifetime: 3.0,
            is_3d: false,
        }
    }

    /// Create a new 3D projectile.
    pub fn new_3d(position: Vec3, direction: Vec3) -> Self {
        Self {
            position: Vec2::ZERO,
            position_3d: position,
            velocity: Vec2::ZERO,
            velocity_3d: direction.normalize_or_zero(),
            size: 5.0,
            speed: 500.0,
            lifetime: 3.0,
            is_3d: true,
        }
    }

    /// Update the projectile.
    pub fn update(&mut self, delta_time: f32) {
        if self.is_3d {
            self.position_3d += self.velocity_3d * self.speed * delta_time;
        } else {
            self.position += self.velocity * self.speed * delta_time;
        }
        self.lifetime -= delta_time;
    }

    /// Check if the projectile is still alive.
    /// Note: Bounds checking is now done by the game based on window size.
    pub fn is_alive(&self) -> bool {
        self.lifetime > 0.0
    }
    
    /// Check if the projectile is within the given screen bounds.
    pub fn is_within_bounds(&self, width: f32, height: f32) -> bool {
        if self.is_3d {
            self.position_3d.length() < 1000.0
        } else {
            let margin = 100.0;
            self.position.x >= -margin
                && self.position.x <= width + margin
                && self.position.y >= -margin
                && self.position.y <= height + margin
        }
    }
}

