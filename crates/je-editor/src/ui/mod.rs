//! Editor UI system.

/// UI state for the editor.
pub struct UiState {
    /// Whether the UI is visible.
    pub visible: bool,

    /// Current theme.
    pub theme: Theme,

    /// Show FPS counter.
    pub show_fps: bool,

    /// Show grid in viewport.
    pub show_grid: bool,

    /// Show hierarchy panel.
    pub show_hierarchy: bool,

    /// Show inspector panel.
    pub show_inspector: bool,

    /// Show assets panel.
    pub show_assets: bool,

    /// Show console panel.
    pub show_console: bool,
}

impl UiState {
    /// Create a new UI state with defaults.
    pub fn new() -> Self {
        Self {
            visible: true,
            theme: Theme::Dark,
            show_fps: true,
            show_grid: true,
            show_hierarchy: true,
            show_inspector: true,
            show_assets: true,
            show_console: true,
        }
    }
}

impl Default for UiState {
    fn default() -> Self {
        Self::new()
    }
}

/// Editor theme.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Theme {
    /// Dark theme.
    Dark,
    /// Light theme.
    Light,
}
