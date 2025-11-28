//! Editor panels (hierarchy, inspector, etc.).

use crate::BottomTab;
use je_engine::{Engine, scene::GameObjectId};

/// Manages all editor panels.
pub struct PanelManager {
    /// Scene hierarchy panel.
    pub hierarchy: HierarchyPanel,

    /// Inspector/properties panel.
    pub inspector: InspectorPanel,

    /// Asset browser panel.
    pub assets: AssetBrowserPanel,

    /// Console/log panel.
    pub console: ConsolePanel,

    /// Currently selected bottom tab.
    pub bottom_tab: BottomTab,
}

impl PanelManager {
    /// Create a new panel manager.
    pub fn new() -> Self {
        Self {
            hierarchy: HierarchyPanel::new(),
            inspector: InspectorPanel::new(),
            assets: AssetBrowserPanel::new(),
            console: ConsolePanel::new(),
            bottom_tab: BottomTab::Console,
        }
    }

    /// Update all panels.
    pub fn update(&mut self, engine: &mut Engine, _delta_time: f32) {
        self.hierarchy.update(engine);
        self.inspector.update(engine, self.hierarchy.selected);
    }
}

impl Default for PanelManager {
    fn default() -> Self {
        Self::new()
    }
}

/// Scene hierarchy panel.
pub struct HierarchyPanel {
    /// Currently selected object.
    pub selected: Option<GameObjectId>,

    /// Search filter.
    pub search_filter: String,
}

impl HierarchyPanel {
    /// Create a new hierarchy panel.
    pub fn new() -> Self {
        Self {
            selected: None,
            search_filter: String::new(),
        }
    }

    /// Update the hierarchy panel.
    pub fn update(&mut self, _engine: &mut Engine) {
        // Hierarchy is rendered via egui in main.rs
    }
}

impl Default for HierarchyPanel {
    fn default() -> Self {
        Self::new()
    }
}

/// Inspector/properties panel.
pub struct InspectorPanel {
    /// Whether the panel is expanded.
    pub expanded: bool,
}

impl InspectorPanel {
    /// Create a new inspector panel.
    pub fn new() -> Self {
        Self { expanded: true }
    }

    /// Update the inspector panel.
    pub fn update(&mut self, _engine: &mut Engine, _selected: Option<GameObjectId>) {
        // Inspector is rendered via egui in main.rs
    }
}

impl Default for InspectorPanel {
    fn default() -> Self {
        Self::new()
    }
}

/// Asset browser panel.
pub struct AssetBrowserPanel {
    /// Current directory.
    pub current_path: std::path::PathBuf,

    /// Selected asset.
    pub selected: Option<String>,
}

impl AssetBrowserPanel {
    /// Create a new asset browser panel.
    pub fn new() -> Self {
        Self {
            current_path: std::path::PathBuf::from("assets"),
            selected: None,
        }
    }
}

impl Default for AssetBrowserPanel {
    fn default() -> Self {
        Self::new()
    }
}

/// Console/log panel.
pub struct ConsolePanel {
    /// Log messages.
    pub messages: Vec<LogMessage>,

    /// Filter level.
    pub filter_level: LogLevel,

    /// Whether to auto-scroll.
    pub auto_scroll: bool,
}

impl ConsolePanel {
    /// Create a new console panel.
    pub fn new() -> Self {
        Self {
            messages: Vec::new(),
            filter_level: LogLevel::Info,
            auto_scroll: true,
        }
    }

    /// Add a log message.
    pub fn log(&mut self, level: LogLevel, message: impl Into<String>) {
        self.messages.push(LogMessage {
            level,
            message: message.into(),
            timestamp: std::time::Instant::now(),
        });

        // Keep only last 1000 messages
        if self.messages.len() > 1000 {
            self.messages.remove(0);
        }
    }

    /// Clear all messages.
    pub fn clear(&mut self) {
        self.messages.clear();
    }
}

impl Default for ConsolePanel {
    fn default() -> Self {
        Self::new()
    }
}

/// Log message.
pub struct LogMessage {
    /// Log level.
    pub level: LogLevel,

    /// Message content.
    pub message: String,

    /// Timestamp.
    pub timestamp: std::time::Instant,
}

/// Log level.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub enum LogLevel {
    Trace,
    Debug,
    Info,
    Warn,
    Error,
}
