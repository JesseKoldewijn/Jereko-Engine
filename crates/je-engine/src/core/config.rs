//! Engine configuration.

use serde::{Deserialize, Serialize};

/// Configuration for the game engine.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct EngineConfig {
    /// Window title (ignored in headless mode).
    pub window_title: String,
    
    /// Initial window width in pixels.
    pub window_width: u32,
    
    /// Initial window height in pixels.
    pub window_height: u32,
    
    /// Whether the window is resizable.
    pub resizable: bool,
    
    /// Enable VSync.
    pub vsync: bool,
    
    /// Target frames per second (0 = unlimited).
    pub target_fps: u32,
    
    /// Graphics backend preference.
    pub graphics_backend: GraphicsBackend,
    
    /// Upscaling technology to use.
    pub upscaler: UpscalerConfig,
    
    /// Enable editor support features.
    pub editor_support: bool,
    
    /// Run in headless mode (no window).
    pub headless: bool,
}

impl Default for EngineConfig {
    fn default() -> Self {
        Self {
            window_title: "JE Game".to_string(),
            window_width: 1280,
            window_height: 720,
            resizable: true,
            vsync: true,
            target_fps: 0,
            graphics_backend: GraphicsBackend::Auto,
            upscaler: UpscalerConfig::default(),
            editor_support: false,
            headless: false,
        }
    }
}

impl EngineConfig {
    /// Create a new configuration builder.
    pub fn builder() -> EngineConfigBuilder {
        EngineConfigBuilder::default()
    }
}

/// Builder for EngineConfig.
#[derive(Default)]
pub struct EngineConfigBuilder {
    config: EngineConfig,
}

impl EngineConfigBuilder {
    /// Set the window title.
    pub fn with_title(mut self, title: impl Into<String>) -> Self {
        self.config.window_title = title.into();
        self
    }

    /// Set the window size.
    pub fn with_size(mut self, width: u32, height: u32) -> Self {
        self.config.window_width = width;
        self.config.window_height = height;
        self
    }

    /// Set whether the window is resizable.
    pub fn with_resizable(mut self, resizable: bool) -> Self {
        self.config.resizable = resizable;
        self
    }

    /// Enable or disable VSync.
    pub fn with_vsync(mut self, vsync: bool) -> Self {
        self.config.vsync = vsync;
        self
    }

    /// Set target FPS (0 = unlimited).
    pub fn with_target_fps(mut self, fps: u32) -> Self {
        self.config.target_fps = fps;
        self
    }

    /// Set the graphics backend.
    pub fn with_backend(mut self, backend: GraphicsBackend) -> Self {
        self.config.graphics_backend = backend;
        self
    }

    /// Set the upscaler configuration.
    pub fn with_upscaler(mut self, upscaler: UpscalerConfig) -> Self {
        self.config.upscaler = upscaler;
        self
    }

    /// Enable editor support.
    pub fn with_editor_support(mut self, enabled: bool) -> Self {
        self.config.editor_support = enabled;
        self
    }

    /// Enable headless mode.
    pub fn headless(mut self) -> Self {
        self.config.headless = true;
        self
    }

    /// Build the configuration.
    pub fn build(self) -> EngineConfig {
        self.config
    }
}

/// Graphics backend selection.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, Default)]
pub enum GraphicsBackend {
    /// Automatically select the best available backend.
    #[default]
    Auto,
    /// Force Vulkan backend.
    Vulkan,
    /// Force DirectX 12 backend (Windows only).
    Dx12,
    /// Force WebGPU backend (primarily for web).
    WebGpu,
}

/// Upscaler configuration.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct UpscalerConfig {
    /// Which upscaler to use.
    pub technology: UpscalerTechnology,
    
    /// Quality preset.
    pub quality: UpscalerQuality,
    
    /// Enable sharpening.
    pub sharpening: bool,
    
    /// Sharpening strength (0.0 - 1.0).
    pub sharpening_strength: f32,
}

impl Default for UpscalerConfig {
    fn default() -> Self {
        Self {
            technology: UpscalerTechnology::None,
            quality: UpscalerQuality::Balanced,
            sharpening: true,
            sharpening_strength: 0.5,
        }
    }
}

/// Upscaling technology.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, Default)]
pub enum UpscalerTechnology {
    /// No upscaling.
    #[default]
    None,
    /// NVIDIA DLSS (requires RTX GPU).
    Dlss,
    /// AMD FidelityFX Super Resolution.
    Fsr,
    /// Intel XeSS.
    Xess,
    /// Automatic selection based on hardware.
    Auto,
}

/// Upscaler quality preset.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, Default)]
pub enum UpscalerQuality {
    /// Ultra quality (minimal upscaling).
    UltraQuality,
    /// Quality mode.
    Quality,
    /// Balanced mode.
    #[default]
    Balanced,
    /// Performance mode.
    Performance,
    /// Ultra performance mode.
    UltraPerformance,
}


