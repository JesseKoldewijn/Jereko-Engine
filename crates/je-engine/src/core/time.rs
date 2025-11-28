//! Time management for the engine.

use std::time::{Duration, Instant};

/// Time tracking for the game loop.
#[derive(Debug)]
pub struct Time {
    /// Time when the engine started.
    start_time: Instant,

    /// Time of the last frame.
    last_frame: Instant,

    /// Delta time for the current frame.
    delta: Duration,

    /// Total elapsed time since engine start.
    elapsed: Duration,

    /// Frame counter.
    frame_count: u64,

    /// Time scale (1.0 = normal, 0.5 = half speed, etc.).
    time_scale: f32,
}

impl Default for Time {
    fn default() -> Self {
        Self::new()
    }
}

impl Time {
    /// Create a new Time instance.
    pub fn new() -> Self {
        let now = Instant::now();
        Self {
            start_time: now,
            last_frame: now,
            delta: Duration::ZERO,
            elapsed: Duration::ZERO,
            frame_count: 0,
            time_scale: 1.0,
        }
    }

    /// Update time for a new frame. Called internally by the engine.
    pub(crate) fn update(&mut self) {
        let now = Instant::now();
        self.delta = now.duration_since(self.last_frame);
        self.elapsed = now.duration_since(self.start_time);
        self.last_frame = now;
        self.frame_count += 1;
    }

    /// Get the delta time for this frame in seconds.
    #[inline]
    pub fn delta(&self) -> f32 {
        self.delta.as_secs_f32() * self.time_scale
    }

    /// Get the unscaled delta time (ignoring time_scale).
    #[inline]
    pub fn delta_unscaled(&self) -> f32 {
        self.delta.as_secs_f32()
    }

    /// Get the total elapsed time since engine start in seconds.
    #[inline]
    pub fn elapsed(&self) -> f32 {
        self.elapsed.as_secs_f32()
    }

    /// Get the total elapsed time as a Duration.
    #[inline]
    pub fn elapsed_duration(&self) -> Duration {
        self.elapsed
    }

    /// Get the current frame count.
    #[inline]
    pub fn frame_count(&self) -> u64 {
        self.frame_count
    }

    /// Get the current time scale.
    #[inline]
    pub fn time_scale(&self) -> f32 {
        self.time_scale
    }

    /// Set the time scale.
    #[inline]
    pub fn set_time_scale(&mut self, scale: f32) {
        self.time_scale = scale.max(0.0);
    }

    /// Get the current FPS based on delta time.
    #[inline]
    pub fn fps(&self) -> f32 {
        if self.delta.as_secs_f32() > 0.0 {
            1.0 / self.delta.as_secs_f32()
        } else {
            0.0
        }
    }
}

