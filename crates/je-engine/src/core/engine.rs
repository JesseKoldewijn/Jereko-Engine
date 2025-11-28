//! Main engine implementation.

use crate::{
    Game,
    asset::AssetManager,
    core::{EngineConfig, EngineError, Time},
    graphics::GraphicsContext,
    input::InputManager,
    scene::SceneManager,
};

#[cfg(feature = "windowed")]
use winit::{
    application::ApplicationHandler,
    event::WindowEvent,
    event_loop::{ActiveEventLoop, ControlFlow},
    window::{Fullscreen, Window, WindowId},
};

use std::sync::Arc;

/// Stored window reference for fullscreen toggling
#[cfg(feature = "windowed")]
static WINDOW: std::sync::OnceLock<std::sync::Mutex<Option<std::sync::Weak<Window>>>> =
    std::sync::OnceLock::new();

/// Stored window size before entering fullscreen (to restore when exiting)
#[cfg(feature = "windowed")]
static LAST_WINDOWED_SIZE: std::sync::OnceLock<std::sync::Mutex<(u32, u32)>> =
    std::sync::OnceLock::new();

/// The main game engine.
pub struct Engine {
    /// Engine configuration.
    config: EngineConfig,

    /// Time management.
    pub time: Time,

    /// Graphics context and renderer.
    graphics: Option<GraphicsContext>,

    /// Scene manager.
    pub scenes: SceneManager,

    /// Asset manager.
    pub assets: AssetManager,

    /// Input manager.
    pub input: InputManager,

    /// Whether the engine is running.
    running: bool,

    /// Whether the engine should quit.
    should_quit: bool,
}

impl Engine {
    /// Create a new engine with the given configuration.
    pub fn new(config: EngineConfig) -> Result<Self, EngineError> {
        tracing::info!("Initializing JE Game Engine v{}", env!("CARGO_PKG_VERSION"));

        Ok(Self {
            config,
            time: Time::new(),
            graphics: None,
            scenes: SceneManager::new(),
            assets: AssetManager::new(),
            input: InputManager::new(),
            running: false,
            should_quit: false,
        })
    }

    /// Get the engine configuration.
    pub fn config(&self) -> &EngineConfig {
        &self.config
    }

    /// Get the graphics context if available.
    pub fn graphics(&self) -> Option<&GraphicsContext> {
        self.graphics.as_ref()
    }

    /// Get a mutable reference to the graphics context.
    pub fn graphics_mut(&mut self) -> Option<&mut GraphicsContext> {
        self.graphics.as_mut()
    }

    /// Check if the engine is running.
    pub fn is_running(&self) -> bool {
        self.running
    }

    /// Request the engine to quit.
    pub fn quit(&mut self) {
        self.should_quit = true;
    }

    /// Toggle fullscreen mode.
    /// On WSL2/Wayland, this removes decorations and maximizes the window.
    #[cfg(feature = "windowed")]
    pub fn toggle_fullscreen(&mut self) {
        tracing::info!("toggle_fullscreen called");
        let window_lock = WINDOW.get_or_init(|| std::sync::Mutex::new(None));
        if let Ok(guard) = window_lock.lock() {
            if let Some(weak) = guard.as_ref() {
                if let Some(window) = weak.upgrade() {
                    let is_fullscreen = window.fullscreen().is_some() || !window.is_decorated();
                    tracing::info!("Current fullscreen state: {}", is_fullscreen);

                    if is_fullscreen {
                        // Exit fullscreen - restore decorations
                        // Note: We don't request a specific size because that causes
                        // "Broken pipe" errors on WSL2/Wayland. Instead, we let the
                        // window manager restore to a reasonable size automatically.
                        window.set_fullscreen(None);
                        window.set_decorations(true);

                        // Log the target size for debugging
                        let size_lock =
                            LAST_WINDOWED_SIZE.get_or_init(|| std::sync::Mutex::new((1280, 720)));
                        if let Ok(size) = size_lock.lock() {
                            let (w, h) = *size;
                            tracing::info!("Exiting fullscreen (saved size was {}x{})", w, h);
                        }
                    } else {
                        // Save current window size before going fullscreen
                        let current_size = window.inner_size();
                        let size_lock =
                            LAST_WINDOWED_SIZE.get_or_init(|| std::sync::Mutex::new((1280, 720)));
                        if let Ok(mut size) = size_lock.lock() {
                            *size = (current_size.width, current_size.height);
                            tracing::info!(
                                "Saved window size: {}x{}",
                                current_size.width,
                                current_size.height
                            );
                        }

                        // Enter fullscreen
                        // First, remove decorations (helps on WSL2/Wayland)
                        window.set_decorations(false);

                        // Use borderless fullscreen on the current monitor
                        if let Some(monitor) = window.current_monitor() {
                            let size = monitor.size();
                            tracing::info!(
                                "Entering fullscreen on monitor: {}x{}",
                                size.width,
                                size.height
                            );

                            // Try both fullscreen and maximized for best compatibility
                            window.set_fullscreen(Some(Fullscreen::Borderless(Some(monitor))));
                            let _ = window.request_inner_size(size);
                        } else {
                            tracing::warn!("No current monitor found, using maximized");
                            window.set_maximized(true);
                        }
                    }
                } else {
                    tracing::warn!("Window reference expired");
                }
            } else {
                tracing::warn!("No window reference stored");
            }
        } else {
            tracing::error!("Failed to lock window mutex");
        }
    }

    /// Run the engine with the given game.
    #[cfg(feature = "windowed")]
    pub fn run<G: Game + 'static>(self, game: G) -> Result<(), EngineError> {
        use winit::event_loop::EventLoop;

        let event_loop = EventLoop::new().map_err(|e| EngineError::Window(e.to_string()))?;

        event_loop.set_control_flow(ControlFlow::Poll);

        let mut app = EngineApp {
            engine: self,
            game,
            window: None,
        };

        event_loop
            .run_app(&mut app)
            .map_err(|e| EngineError::Window(e.to_string()))?;

        Ok(())
    }

    /// Run a single tick of the engine (for headless mode or custom loops).
    pub fn tick<G: Game>(&mut self, game: &mut G) -> Result<(), EngineError> {
        self.time.update();

        // Update game logic (reads input state)
        game.update(self, self.time.delta());

        // Update scenes
        self.scenes.update(self.time.delta());

        // Clear per-frame input state AFTER game has read it
        self.input.update();

        Ok(())
    }

    /// Render a single frame (for headless mode or custom loops).
    pub fn render<G: Game>(&mut self, game: &mut G) -> Result<(), EngineError> {
        game.render(self);

        if let Some(ref mut graphics) = self.graphics {
            graphics.present()?;
        }

        Ok(())
    }

    /// Initialize graphics context with a window.
    #[cfg(feature = "windowed")]
    pub(crate) fn init_graphics(&mut self, window: Arc<Window>) -> Result<(), EngineError> {
        let graphics = pollster::block_on(GraphicsContext::new(Some(window), &self.config))?;

        self.graphics = Some(graphics);
        Ok(())
    }
}

/// Internal application handler for winit event loop.
#[cfg(feature = "windowed")]
struct EngineApp<G: Game> {
    engine: Engine,
    game: G,
    window: Option<Arc<Window>>,
}

#[cfg(feature = "windowed")]
impl<G: Game> ApplicationHandler for EngineApp<G> {
    fn resumed(&mut self, event_loop: &ActiveEventLoop) {
        if self.window.is_none() {
            // Disable maximize button to prevent WSL2/Wayland issues with window scaling
            // Use F11/F12 for proper fullscreen toggle instead
            let enabled_buttons =
                winit::window::WindowButtons::CLOSE | winit::window::WindowButtons::MINIMIZE;

            let window_attrs = Window::default_attributes()
                .with_title(&self.engine.config.window_title)
                .with_inner_size(winit::dpi::LogicalSize::new(
                    self.engine.config.window_width,
                    self.engine.config.window_height,
                ))
                .with_resizable(self.engine.config.resizable)
                .with_enabled_buttons(enabled_buttons);

            match event_loop.create_window(window_attrs) {
                Ok(window) => {
                    let window = Arc::new(window);
                    self.window = Some(window.clone());

                    // Store weak reference for fullscreen toggle
                    let window_lock = WINDOW.get_or_init(|| std::sync::Mutex::new(None));
                    if let Ok(mut guard) = window_lock.lock() {
                        *guard = Some(Arc::downgrade(&window));
                    }

                    if let Err(e) = self.engine.init_graphics(window) {
                        tracing::error!("Failed to initialize graphics: {}", e);
                        event_loop.exit();
                        return;
                    }

                    self.engine.running = true;
                    self.game.init(&mut self.engine);
                }
                Err(e) => {
                    tracing::error!("Failed to create window: {}", e);
                    event_loop.exit();
                }
            }
        }
    }

    fn window_event(&mut self, event_loop: &ActiveEventLoop, _id: WindowId, event: WindowEvent) {
        // Forward to input manager
        self.engine.input.handle_window_event(&event);

        match event {
            WindowEvent::CloseRequested => {
                self.game.shutdown(&mut self.engine);
                event_loop.exit();
            }
            WindowEvent::Resized(size) => {
                tracing::debug!("WindowEvent::Resized to {}x{}", size.width, size.height);
                // Skip zero-sized resizes (can happen during minimize)
                if size.width > 0 && size.height > 0 {
                    // Wrap resize in panic catch for WSL2/Wayland broken pipe issues
                    let resize_result =
                        std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
                            if let Some(ref mut graphics) = self.engine.graphics {
                                graphics.resize(size.width, size.height);
                            }
                        }));

                    if resize_result.is_err() {
                        tracing::warn!("Resize failed (likely broken pipe), will retry next frame");
                    } else {
                        self.game
                            .on_resize(&mut self.engine, size.width, size.height);
                    }
                }
            }
            WindowEvent::ScaleFactorChanged {
                inner_size_writer, ..
            } => {
                // Handle DPI changes (can happen on fullscreen or monitor switch)
                if let Some(ref window) = self.window {
                    let size = window.inner_size();
                    tracing::debug!(
                        "ScaleFactorChanged, inner_size: {}x{}",
                        size.width,
                        size.height
                    );
                    if size.width > 0 && size.height > 0 {
                        // Wrap resize in panic catch for WSL2/Wayland broken pipe issues
                        let resize_result =
                            std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
                                if let Some(ref mut graphics) = self.engine.graphics {
                                    graphics.resize(size.width, size.height);
                                }
                            }));

                        if resize_result.is_err() {
                            tracing::warn!("Scale factor resize failed, will retry next frame");
                        } else {
                            self.game
                                .on_resize(&mut self.engine, size.width, size.height);
                        }
                    }
                }
                let _ = inner_size_writer;
            }
            WindowEvent::RedrawRequested => {
                // Check for size changes that might not come through resize events
                // (common issue on WSL2/Wayland with fullscreen)
                if let Some(ref window) = self.window {
                    let scale_factor = window.scale_factor();

                    // Get physical pixel size (accounting for scale factor)
                    let inner = window.inner_size();

                    // For fullscreen or maximized windows on WSL2/Wayland,
                    // try to get the monitor size as the window might not report correctly
                    let size = if window.fullscreen().is_some() || window.is_maximized() {
                        if let Some(monitor) = window.current_monitor() {
                            let monitor_size = monitor.size();
                            tracing::debug!(
                                "Monitor size: {}x{}, scale: {}, inner: {}x{}",
                                monitor_size.width,
                                monitor_size.height,
                                scale_factor,
                                inner.width,
                                inner.height
                            );
                            // Use monitor size if window reports smaller
                            if monitor_size.width > inner.width
                                || monitor_size.height > inner.height
                            {
                                monitor_size
                            } else {
                                inner
                            }
                        } else {
                            inner
                        }
                    } else {
                        inner
                    };

                    if size.width > 0 && size.height > 0 {
                        if let Some(ref mut graphics) = self.engine.graphics {
                            let current = graphics.size();
                            if size.width != current.0 || size.height != current.1 {
                                tracing::info!(
                                    "Window size change: {}x{} -> {}x{} (scale: {})",
                                    current.0,
                                    current.1,
                                    size.width,
                                    size.height,
                                    scale_factor
                                );
                                // Wrap resize in panic catch for WSL2/Wayland broken pipe issues
                                let resize_result =
                                    std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
                                        graphics.resize(size.width, size.height);
                                    }));

                                if resize_result.is_err() {
                                    tracing::warn!(
                                        "Window size change resize failed, will retry next frame"
                                    );
                                } else {
                                    self.game
                                        .on_resize(&mut self.engine, size.width, size.height);
                                }
                            }
                        }
                    }
                }

                // Update and render
                if let Err(e) = self.engine.tick(&mut self.game) {
                    tracing::error!("Tick error: {}", e);
                }

                // Render with error recovery for WSL2/Wayland issues
                match self.engine.render(&mut self.game) {
                    Ok(_) => {}
                    Err(e) => {
                        let err_str = format!("{}", e);
                        // Handle recoverable errors (like broken pipe on WSL2)
                        // OS error 32 is "Broken pipe" on Unix systems
                        if err_str.contains("Broken pipe")
                            || err_str.contains("os error 32")
                            || err_str.contains("Lost")
                            || err_str.contains("Outdated")
                        {
                            tracing::warn!("Recoverable render error, skipping frame: {}", e);
                            // Try to reconfigure surface on next frame
                            if let Some(ref mut graphics) = self.engine.graphics {
                                let size = graphics.size();
                                graphics.resize(size.0, size.1);
                            }
                        } else {
                            tracing::error!("Render error: {}", e);
                        }
                    }
                }

                // Request another frame
                if let Some(ref window) = self.window {
                    window.request_redraw();
                }

                if self.engine.should_quit {
                    self.game.shutdown(&mut self.engine);
                    event_loop.exit();
                }
            }
            _ => {}
        }
    }

    fn about_to_wait(&mut self, _event_loop: &ActiveEventLoop) {
        if let Some(ref window) = self.window {
            window.request_redraw();
        }
    }
}
