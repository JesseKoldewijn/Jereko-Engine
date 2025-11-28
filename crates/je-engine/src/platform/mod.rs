//! Platform-specific code and abstractions.

#[cfg(target_os = "windows")]
pub mod windows;

#[cfg(target_os = "linux")]
pub mod linux;

#[cfg(target_arch = "wasm32")]
pub mod web;

/// Platform capabilities.
#[derive(Debug, Clone)]
pub struct PlatformCapabilities {
    /// Supports Vulkan graphics.
    pub vulkan: bool,
    
    /// Supports DirectX 12.
    pub dx12: bool,
    
    /// Supports WebGPU.
    pub webgpu: bool,
    
    /// Supports DLSS (NVIDIA).
    pub dlss: bool,
    
    /// Supports FSR (AMD).
    pub fsr: bool,
    
    /// Supports XeSS (Intel).
    pub xess: bool,
    
    /// Supports ray tracing.
    pub ray_tracing: bool,
    
    /// Platform name.
    pub name: String,
}

impl PlatformCapabilities {
    /// Detect capabilities for the current platform.
    pub fn detect() -> Self {
        #[cfg(target_os = "windows")]
        return Self {
            vulkan: true,
            dx12: true,
            webgpu: false,
            dlss: false, // Would need to check for NVIDIA GPU
            fsr: true,
            xess: false, // Would need to check for Intel GPU
            ray_tracing: false, // Would need to check GPU
            name: "Windows".to_string(),
        };

        #[cfg(target_os = "linux")]
        return Self {
            vulkan: true,
            dx12: false,
            webgpu: false,
            dlss: false,
            fsr: true,
            xess: false,
            ray_tracing: false,
            name: "Linux".to_string(),
        };

        #[cfg(target_arch = "wasm32")]
        return Self {
            vulkan: false,
            dx12: false,
            webgpu: true,
            dlss: false,
            fsr: true, // Shader-based FSR works on web
            xess: false,
            ray_tracing: false,
            name: "Web".to_string(),
        };

        #[cfg(not(any(target_os = "windows", target_os = "linux", target_arch = "wasm32")))]
        return Self {
            vulkan: false,
            dx12: false,
            webgpu: false,
            dlss: false,
            fsr: true,
            xess: false,
            ray_tracing: false,
            name: "Unknown".to_string(),
        };
    }
}

/// Get the current platform name.
pub fn platform_name() -> &'static str {
    #[cfg(target_os = "windows")]
    return "windows";

    #[cfg(target_os = "linux")]
    return "linux";

    #[cfg(target_os = "macos")]
    return "macos";

    #[cfg(target_arch = "wasm32")]
    return "web";

    #[cfg(not(any(target_os = "windows", target_os = "linux", target_os = "macos", target_arch = "wasm32")))]
    return "unknown";
}

/// Check if running on a desktop platform.
pub fn is_desktop() -> bool {
    cfg!(any(target_os = "windows", target_os = "linux", target_os = "macos"))
}

/// Check if running on web.
pub fn is_web() -> bool {
    cfg!(target_arch = "wasm32")
}


