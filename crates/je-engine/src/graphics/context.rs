//! Graphics context - manages GPU resources and rendering.

use std::sync::Arc;
use wgpu;

#[cfg(feature = "windowed")]
use winit::window::Window;

use super::{GraphicsError, Renderer};
use crate::core::config::{EngineConfig, GraphicsBackend};

/// The main graphics context that manages GPU resources.
pub struct GraphicsContext {
    /// wgpu instance.
    #[allow(dead_code)]
    instance: wgpu::Instance,

    /// GPU adapter.
    #[allow(dead_code)]
    adapter: wgpu::Adapter,

    /// GPU device.
    device: wgpu::Device,

    /// Command queue.
    queue: wgpu::Queue,

    /// Rendering surface (None for headless).
    surface: Option<wgpu::Surface<'static>>,

    /// Surface configuration.
    surface_config: Option<wgpu::SurfaceConfiguration>,

    /// Depth texture.
    depth_texture: Option<wgpu::Texture>,
    depth_texture_view: Option<wgpu::TextureView>,

    /// Main renderer.
    renderer: Renderer,

    /// Current window size.
    size: (u32, u32),
}

impl GraphicsContext {
    /// Depth texture format.
    pub const DEPTH_FORMAT: wgpu::TextureFormat = wgpu::TextureFormat::Depth32Float;

    /// Create a new graphics context.
    #[cfg(feature = "windowed")]
    pub async fn new(
        window: Option<Arc<Window>>,
        config: &EngineConfig,
    ) -> Result<Self, GraphicsError> {
        // Select backends based on configuration and platform
        let backends = match config.graphics_backend {
            GraphicsBackend::Auto => {
                if cfg!(target_arch = "wasm32") {
                    wgpu::Backends::BROWSER_WEBGPU
                } else {
                    // Include GL backend for better WSL2 compatibility
                    wgpu::Backends::VULKAN | wgpu::Backends::DX12 | wgpu::Backends::GL
                }
            }
            GraphicsBackend::Vulkan => wgpu::Backends::VULKAN,
            GraphicsBackend::Dx12 => wgpu::Backends::DX12,
            GraphicsBackend::WebGpu => wgpu::Backends::BROWSER_WEBGPU,
        };

        let instance = wgpu::Instance::new(wgpu::InstanceDescriptor {
            backends,
            // Allow non-standard backends (needed for WSL2's dzn driver)
            flags: wgpu::InstanceFlags::from_build_config().with_env(),
            ..Default::default()
        });

        // Create surface if we have a window
        let (surface, size) = if let Some(ref window) = window {
            let size = window.inner_size();
            let surface = instance.create_surface(window.clone())?;
            (Some(surface), (size.width.max(1), size.height.max(1)))
        } else {
            (
                None,
                (config.window_width.max(1), config.window_height.max(1)),
            )
        };

        // Enumerate all available adapters (includes non-compliant ones like WSL2's dzn)
        let adapters = instance.enumerate_adapters(backends);

        tracing::info!("Found {} GPU adapter(s):", adapters.len());
        for (i, adapter) in adapters.iter().enumerate() {
            let info = adapter.get_info();
            tracing::info!(
                "  [{}] {} ({:?}, {:?})",
                i,
                info.name,
                info.backend,
                info.device_type
            );
        }

        // Try to find a suitable adapter
        // Priority: DiscreteGpu > IntegratedGpu > VirtualGpu > Other > Cpu
        let adapter = adapters
            .into_iter()
            .filter(|a| {
                // If we have a surface, check compatibility
                if let Some(ref surf) = surface {
                    a.is_surface_supported(surf)
                } else {
                    true
                }
            })
            .max_by_key(|a| {
                let info = a.get_info();
                match info.device_type {
                    wgpu::DeviceType::DiscreteGpu => 5,
                    wgpu::DeviceType::IntegratedGpu => 4,
                    wgpu::DeviceType::VirtualGpu => 3,
                    wgpu::DeviceType::Other => 2,
                    wgpu::DeviceType::Cpu => 1,
                }
            })
            .ok_or_else(|| {
                GraphicsError::NoAdapter(
                    "No compatible GPU found. On WSL2, ensure vulkan-dzn is installed.".to_string(),
                )
            })?;

        let info = adapter.get_info();
        tracing::info!("Selected GPU: {} ({:?})", info.name, info.backend);

        // Create device and queue
        let (device, queue) = adapter
            .request_device(
                &wgpu::DeviceDescriptor {
                    label: Some("JE Engine Device"),
                    required_features: wgpu::Features::empty(),
                    required_limits: if cfg!(target_arch = "wasm32") {
                        wgpu::Limits::downlevel_webgl2_defaults()
                    } else {
                        wgpu::Limits::default()
                    },
                    memory_hints: wgpu::MemoryHints::Performance,
                },
                None,
            )
            .await?;

        // Configure surface
        let surface_config: Option<wgpu::SurfaceConfiguration> = if let Some(ref surface) = surface
        {
            let caps = surface.get_capabilities(&adapter);
            let format = caps
                .formats
                .iter()
                .find(|f| f.is_srgb())
                .copied()
                .unwrap_or(caps.formats[0]);

            let present_mode = if config.vsync {
                wgpu::PresentMode::AutoVsync
            } else {
                wgpu::PresentMode::AutoNoVsync
            };

            let surface_config = wgpu::SurfaceConfiguration {
                usage: wgpu::TextureUsages::RENDER_ATTACHMENT,
                format,
                width: size.0,
                height: size.1,
                present_mode,
                alpha_mode: caps.alpha_modes[0],
                view_formats: vec![],
                desired_maximum_frame_latency: 2,
            };

            surface.configure(&device, &surface_config);
            Some(surface_config)
        } else {
            None
        };

        // Create depth texture
        let (depth_texture, depth_texture_view) =
            Self::create_depth_texture(&device, size.0, size.1);

        let renderer = Renderer::new(
            &device,
            &queue,
            surface_config.as_ref().map(|c| c.format),
            size,
        )?;

        Ok(Self {
            instance,
            adapter,
            device,
            queue,
            surface,
            surface_config,
            depth_texture: Some(depth_texture),
            depth_texture_view: Some(depth_texture_view),
            renderer,
            size,
        })
    }

    fn create_depth_texture(
        device: &wgpu::Device,
        width: u32,
        height: u32,
    ) -> (wgpu::Texture, wgpu::TextureView) {
        let texture = device.create_texture(&wgpu::TextureDescriptor {
            label: Some("Depth Texture"),
            size: wgpu::Extent3d {
                width: width.max(1),
                height: height.max(1),
                depth_or_array_layers: 1,
            },
            mip_level_count: 1,
            sample_count: 1,
            dimension: wgpu::TextureDimension::D2,
            format: Self::DEPTH_FORMAT,
            usage: wgpu::TextureUsages::RENDER_ATTACHMENT | wgpu::TextureUsages::TEXTURE_BINDING,
            view_formats: &[],
        });

        let view = texture.create_view(&wgpu::TextureViewDescriptor::default());
        (texture, view)
    }

    /// Get the wgpu device.
    pub fn device(&self) -> &wgpu::Device {
        &self.device
    }

    /// Get the command queue.
    pub fn queue(&self) -> &wgpu::Queue {
        &self.queue
    }

    /// Get the surface format.
    pub fn surface_format(&self) -> Option<wgpu::TextureFormat> {
        self.surface_config.as_ref().map(|c| c.format)
    }

    /// Get the current size.
    pub fn size(&self) -> (u32, u32) {
        self.size
    }

    /// Get the renderer.
    pub fn renderer(&self) -> &Renderer {
        &self.renderer
    }

    /// Get a mutable reference to the renderer.
    pub fn renderer_mut(&mut self) -> &mut Renderer {
        &mut self.renderer
    }

    /// Resize the rendering surface.
    pub fn resize(&mut self, width: u32, height: u32) {
        let width = width.max(1);
        let height = height.max(1);

        if width > 0 && height > 0 && (width != self.size.0 || height != self.size.1) {
            tracing::info!(
                "Graphics resize: {}x{} -> {}x{}",
                self.size.0,
                self.size.1,
                width,
                height
            );
            self.size = (width, height);

            if let (Some(surface), Some(config)) = (&self.surface, &mut self.surface_config) {
                config.width = width;
                config.height = height;
                surface.configure(&self.device, config);
            }

            // Recreate depth texture
            let (depth_texture, depth_texture_view) =
                Self::create_depth_texture(&self.device, width, height);
            self.depth_texture = Some(depth_texture);
            self.depth_texture_view = Some(depth_texture_view);

            self.renderer.resize(&self.device, width, height);
        }
    }

    /// Present the current frame.
    pub fn present(&mut self) -> Result<(), GraphicsError> {
        let (surface, config) = match (&self.surface, &mut self.surface_config) {
            (Some(s), Some(c)) => (s, c),
            _ => return Ok(()), // No surface, skip rendering
        };

        // Try to get the current texture, handling surface errors
        let output = match surface.get_current_texture() {
            Ok(texture) => texture,
            Err(wgpu::SurfaceError::Lost | wgpu::SurfaceError::Outdated) => {
                // Reconfigure surface and skip this frame
                surface.configure(&self.device, config);
                return Ok(());
            }
            Err(wgpu::SurfaceError::OutOfMemory) => {
                return Err(GraphicsError::Other("Out of GPU memory".to_string()));
            }
            Err(wgpu::SurfaceError::Timeout) => {
                // Skip frame on timeout
                tracing::warn!("Surface timeout, skipping frame");
                return Ok(());
            }
            Err(e) => {
                return Err(e.into()); // Use the From impl
            }
        };

        // Check if the actual texture size differs from our tracked size
        // This handles fullscreen and other size changes that bypass resize events
        let tex_size = output.texture.size();
        let tex_width = tex_size.width;
        let tex_height = tex_size.height;

        if tex_width > 0
            && tex_height > 0
            && (tex_width != self.size.0 || tex_height != self.size.1)
        {
            tracing::info!(
                "Surface texture size changed: {}x{} -> {}x{}",
                self.size.0,
                self.size.1,
                tex_width,
                tex_height
            );
            self.size = (tex_width, tex_height);

            // Update surface config to match
            config.width = tex_width;
            config.height = tex_height;

            // Recreate depth texture at new size
            let (depth_texture, depth_texture_view) =
                Self::create_depth_texture(&self.device, tex_width, tex_height);
            self.depth_texture = Some(depth_texture);
            self.depth_texture_view = Some(depth_texture_view);

            // Update renderer viewport
            self.renderer.resize(&self.device, tex_width, tex_height);
        }

        let view = output
            .texture
            .create_view(&wgpu::TextureViewDescriptor::default());

        // Create command encoder
        let mut encoder = self
            .device
            .create_command_encoder(&wgpu::CommandEncoderDescriptor {
                label: Some("Present Encoder"),
            });

        // Run the render pass
        self.renderer.render(
            &self.device,
            &self.queue,
            &mut encoder,
            &view,
            self.depth_texture_view.as_ref(),
        )?;

        // Submit commands and present
        // Wrap in a closure to catch panics from broken pipe errors on WSL2/Wayland
        let submit_result = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
            self.queue.submit(std::iter::once(encoder.finish()));
            output.present();
        }));

        match submit_result {
            Ok(_) => Ok(()),
            Err(_) => {
                // Broken pipe or other panic during present - skip this frame
                // This commonly happens on WSL2/Wayland during fullscreen transitions
                tracing::warn!("Present failed (likely broken pipe), skipping frame");
                Ok(())
            }
        }
    }
}
