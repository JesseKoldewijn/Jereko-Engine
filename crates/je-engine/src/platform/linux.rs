//! Linux platform-specific code.

/// Linux platform implementation.
pub struct LinuxPlatform;

impl LinuxPlatform {
    /// Create a new Linux platform instance.
    pub fn new() -> Self {
        Self
    }
}

impl Default for LinuxPlatform {
    fn default() -> Self {
        Self::new()
    }
}



