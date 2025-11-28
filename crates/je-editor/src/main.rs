//! JE Game Engine Editor
//!
//! A visual editor for creating games with the JE Game Engine.

mod ui;
mod viewport;
mod panels;
mod project;
mod egui_integration;

use je_engine::{Engine, EngineConfig, Game};
use tracing_subscriber::{layer::SubscriberExt, util::SubscriberInitExt};

fn main() {
    // Initialize logging
    tracing_subscriber::registry()
        .with(tracing_subscriber::fmt::layer())
        .with(tracing_subscriber::EnvFilter::from_default_env()
            .add_directive("je_editor=debug".parse().unwrap())
            .add_directive("je_engine=info".parse().unwrap())
            .add_directive("wgpu=warn".parse().unwrap())
            .add_directive("egui=warn".parse().unwrap()))
        .init();

    tracing::info!("Starting JE Editor v{}", env!("CARGO_PKG_VERSION"));

    // Create engine configuration for the editor
    let config = EngineConfig::builder()
        .with_title("JE Editor")
        .with_size(1600, 900)
        .with_resizable(true)
        .with_vsync(true)
        .with_editor_support(true)
        .build();

    // Create and run the engine with the editor
    match Engine::new(config) {
        Ok(engine) => {
            let editor = Editor::new();
            if let Err(e) = engine.run(editor) {
                tracing::error!("Editor crashed: {}", e);
                std::process::exit(1);
            }
        }
        Err(e) => {
            tracing::error!("Failed to initialize engine: {}", e);
            std::process::exit(1);
        }
    }
}

/// The main editor application.
pub struct Editor {
    /// Current project.
    project: Option<project::Project>,
    
    /// Editor UI state.
    ui_state: ui::UiState,
    
    /// Viewport state.
    viewport: viewport::Viewport,
    
    /// Panel states.
    panels: panels::PanelManager,
    
    /// egui integration.
    egui_ctx: Option<egui::Context>,
    egui_state: Option<egui_winit::State>,
    egui_renderer: Option<egui_wgpu::Renderer>,
    
    /// Whether to show demo window.
    show_demo_window: bool,
}

impl Editor {
    /// Create a new editor instance.
    pub fn new() -> Self {
        Self {
            project: None,
            ui_state: ui::UiState::new(),
            viewport: viewport::Viewport::new(),
            panels: panels::PanelManager::new(),
            egui_ctx: None,
            egui_state: None,
            egui_renderer: None,
            show_demo_window: false,
        }
    }

    /// Open a project.
    pub fn open_project(&mut self, path: &std::path::Path) -> Result<(), project::ProjectError> {
        self.project = Some(project::Project::open(path)?);
        Ok(())
    }

    /// Create a new project.
    pub fn new_project(&mut self, path: &std::path::Path, name: &str) -> Result<(), project::ProjectError> {
        self.project = Some(project::Project::create(path, name)?);
        Ok(())
    }
    
    /// Render the editor UI with egui.
    fn render_ui(&mut self, engine: &mut Engine) {
        let Some(ctx) = &self.egui_ctx else { return };
        
        // Main menu bar
        egui::TopBottomPanel::top("menu_bar").show(ctx, |ui| {
            egui::menu::bar(ui, |ui| {
                ui.menu_button("File", |ui| {
                    if ui.button("New Project...").clicked() {
                        tracing::info!("New Project clicked");
                        ui.close_menu();
                    }
                    if ui.button("Open Project...").clicked() {
                        tracing::info!("Open Project clicked");
                        ui.close_menu();
                    }
                    ui.separator();
                    if ui.button("Save").clicked() {
                        tracing::info!("Save clicked");
                        ui.close_menu();
                    }
                    if ui.button("Save As...").clicked() {
                        tracing::info!("Save As clicked");
                        ui.close_menu();
                    }
                    ui.separator();
                    if ui.button("Exit").clicked() {
                        engine.quit();
                    }
                });
                
                ui.menu_button("Edit", |ui| {
                    if ui.button("Undo").clicked() {
                        ui.close_menu();
                    }
                    if ui.button("Redo").clicked() {
                        ui.close_menu();
                    }
                    ui.separator();
                    if ui.button("Preferences...").clicked() {
                        ui.close_menu();
                    }
                });
                
                ui.menu_button("View", |ui| {
                    ui.checkbox(&mut self.ui_state.show_hierarchy, "Hierarchy");
                    ui.checkbox(&mut self.ui_state.show_inspector, "Inspector");
                    ui.checkbox(&mut self.ui_state.show_assets, "Assets");
                    ui.checkbox(&mut self.ui_state.show_console, "Console");
                    ui.separator();
                    ui.checkbox(&mut self.ui_state.show_grid, "Show Grid");
                    ui.checkbox(&mut self.ui_state.show_fps, "Show FPS");
                    ui.separator();
                    ui.checkbox(&mut self.show_demo_window, "Demo Window");
                });
                
                ui.menu_button("Help", |ui| {
                    if ui.button("About JE Editor").clicked() {
                        ui.close_menu();
                    }
                });
            });
        });
        
        // Status bar
        egui::TopBottomPanel::bottom("status_bar").show(ctx, |ui| {
            ui.horizontal(|ui| {
                if let Some(ref project) = self.project {
                    ui.label(format!("Project: {}", project.name()));
                } else {
                    ui.label("No project open");
                }
                ui.separator();
                ui.label(format!("FPS: {:.0}", engine.time.fps()));
                ui.separator();
                if let Some(id) = self.panels.hierarchy.selected {
                    ui.label(format!("Selected: {:?}", id));
                }
            });
        });
        
        // Left panel - Hierarchy
        if self.ui_state.show_hierarchy {
            egui::SidePanel::left("hierarchy_panel")
                .default_width(250.0)
                .show(ctx, |ui| {
                    ui.heading("Hierarchy");
                    ui.separator();
                    
                    if let Some(scene) = engine.scenes.active() {
                        egui::ScrollArea::vertical().show(ui, |ui| {
                            for node in scene.root_nodes() {
                                let selected = self.panels.hierarchy.selected == Some(node.object_id);
                                if ui.selectable_label(selected, format!("Object {:?}", node.object_id)).clicked() {
                                    self.panels.hierarchy.selected = Some(node.object_id);
                                }
                            }
                        });
                    } else {
                        ui.label("No active scene");
                    }
                    
                    ui.separator();
                    if ui.button("+ Add Object").clicked() {
                        if let Some(scene) = engine.scenes.active_mut() {
                            let obj = je_engine::scene::BasicGameObject::new("New Object");
                            scene.add_object(Box::new(obj));
                        }
                    }
                });
        }
        
        // Right panel - Inspector
        if self.ui_state.show_inspector {
            egui::SidePanel::right("inspector_panel")
                .default_width(300.0)
                .show(ctx, |ui| {
                    ui.heading("Inspector");
                    ui.separator();
                    
                    if let Some(id) = self.panels.hierarchy.selected {
                        if let Some(scene) = engine.scenes.active_mut() {
                            if let Some(obj) = scene.get_object_mut(id) {
                                ui.label(format!("Name: {}", obj.name()));
                                ui.separator();
                                
                                ui.collapsing("Transform", |ui| {
                                    let transform = obj.transform_mut();
                                    ui.horizontal(|ui| {
                                        ui.label("Position:");
                                        ui.add(egui::DragValue::new(&mut transform.position.x).speed(0.1));
                                        ui.add(egui::DragValue::new(&mut transform.position.y).speed(0.1));
                                        ui.add(egui::DragValue::new(&mut transform.position.z).speed(0.1));
                                    });
                                    ui.horizontal(|ui| {
                                        ui.label("Scale:");
                                        ui.add(egui::DragValue::new(&mut transform.scale.x).speed(0.01));
                                        ui.add(egui::DragValue::new(&mut transform.scale.y).speed(0.01));
                                        ui.add(egui::DragValue::new(&mut transform.scale.z).speed(0.01));
                                    });
                                });
                                
                                ui.separator();
                                if ui.button("Delete Object").clicked() {
                                    // Mark for deletion
                                    self.panels.hierarchy.selected = None;
                                }
                            }
                        }
                    } else {
                        ui.label("No object selected");
                    }
                });
        }
        
        // Bottom panel - Assets/Console
        if self.ui_state.show_assets || self.ui_state.show_console {
            egui::TopBottomPanel::bottom("bottom_panel")
                .default_height(200.0)
                .resizable(true)
                .show(ctx, |ui| {
                    ui.horizontal(|ui| {
                        ui.selectable_value(&mut self.panels.bottom_tab, BottomTab::Assets, "Assets");
                        ui.selectable_value(&mut self.panels.bottom_tab, BottomTab::Console, "Console");
                    });
                    ui.separator();
                    
                    match self.panels.bottom_tab {
                        BottomTab::Assets => {
                            ui.label("Assets browser - drag and drop files here");
                            // TODO: Asset browser grid
                        }
                        BottomTab::Console => {
                            egui::ScrollArea::vertical().show(ui, |ui| {
                                for msg in &self.panels.console.messages {
                                    let color = match msg.level {
                                        panels::LogLevel::Error => egui::Color32::RED,
                                        panels::LogLevel::Warn => egui::Color32::YELLOW,
                                        panels::LogLevel::Info => egui::Color32::WHITE,
                                        panels::LogLevel::Debug => egui::Color32::GRAY,
                                        panels::LogLevel::Trace => egui::Color32::DARK_GRAY,
                                    };
                                    ui.colored_label(color, &msg.message);
                                }
                            });
                        }
                    }
                });
        }
        
        // Central panel - Viewport
        egui::CentralPanel::default().show(ctx, |ui| {
            // Viewport toolbar
            ui.horizontal(|ui| {
                if ui.button("▶ Play").clicked() {
                    tracing::info!("Play clicked");
                }
                if ui.button("⏸ Pause").clicked() {
                    tracing::info!("Pause clicked");
                }
                if ui.button("⏹ Stop").clicked() {
                    tracing::info!("Stop clicked");
                }
                ui.separator();
                ui.label("Transform:");
                ui.selectable_value(&mut self.viewport.gizmo_mode, viewport::GizmoMode::Translate, "Move");
                ui.selectable_value(&mut self.viewport.gizmo_mode, viewport::GizmoMode::Rotate, "Rotate");
                ui.selectable_value(&mut self.viewport.gizmo_mode, viewport::GizmoMode::Scale, "Scale");
            });
            
            // The viewport is rendered in the background, egui just draws on top
            let viewport_rect = ui.available_rect_before_wrap();
            self.viewport.set_rect(viewport_rect);
            
            // Draw viewport info
            if self.ui_state.show_fps {
                let painter = ui.painter();
                painter.text(
                    viewport_rect.left_top() + egui::vec2(10.0, 10.0),
                    egui::Align2::LEFT_TOP,
                    format!("FPS: {:.0}", engine.time.fps()),
                    egui::FontId::default(),
                    egui::Color32::WHITE,
                );
            }
        });
        
        // Demo window
        if self.show_demo_window {
            egui::Window::new("egui Demo").show(ctx, |ui| {
                ui.label("This is the egui demo window.");
                ui.label("Use View → Demo Window to toggle.");
            });
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum BottomTab {
    Assets,
    Console,
}

impl Default for BottomTab {
    fn default() -> Self {
        Self::Console
    }
}

impl Default for Editor {
    fn default() -> Self {
        Self::new()
    }
}

impl Game for Editor {
    fn init(&mut self, engine: &mut Engine) {
        tracing::info!("Initializing editor...");
        
        // Initialize egui
        self.egui_ctx = Some(egui::Context::default());
        
        // Create a default scene
        engine.scenes.create_scene("Editor Scene");
        engine.scenes.set_active("Editor Scene");
        
        // Add some demo objects
        if let Some(scene) = engine.scenes.active_mut() {
            let cube = je_engine::scene::BasicGameObject::new("Cube");
            scene.add_object(Box::new(cube));
            
            let camera = je_engine::scene::BasicGameObject::new("Camera");
            scene.add_object(Box::new(camera));
            
            let light = je_engine::scene::BasicGameObject::new("Directional Light");
            scene.add_object(Box::new(light));
        }
        
        // Initialize viewport
        self.viewport.init(engine);
        
        // Log startup
        self.panels.console.log(panels::LogLevel::Info, "Editor initialized successfully");
        self.panels.console.log(panels::LogLevel::Info, format!("JE Engine v{}", env!("CARGO_PKG_VERSION")));
        
        tracing::info!("Editor ready!");
    }

    fn update(&mut self, engine: &mut Engine, delta_time: f32) {
        // Handle editor input
        self.handle_input(engine);
        
        // Update viewport
        self.viewport.update(engine, delta_time);
        
        // Update panels
        self.panels.update(engine, delta_time);
    }

    fn render(&mut self, engine: &mut Engine) {
        // Render 3D scene in viewport
        self.viewport.render(engine);
        
        // Render egui UI
        // Clone the context to avoid borrow issues
        if let Some(ctx) = self.egui_ctx.clone() {
            ctx.begin_pass(egui::RawInput::default());
            self.render_ui(engine);
            let output = ctx.end_pass();
            // In a real implementation, we'd render the egui output here
            let _ = output;
        }
    }

    fn on_resize(&mut self, _engine: &mut Engine, width: u32, height: u32) {
        self.viewport.resize(width, height);
    }

    fn shutdown(&mut self, _engine: &mut Engine) {
        tracing::info!("Editor shutting down...");
    }
}

impl Editor {
    fn handle_input(&mut self, engine: &mut Engine) {
        use je_engine::input::KeyCode;
        
        // Handle keyboard shortcuts
        let ctrl = engine.input.is_key_pressed(KeyCode::LControl) 
                || engine.input.is_key_pressed(KeyCode::RControl);
        
        if ctrl && engine.input.is_key_just_pressed(KeyCode::S) {
            if let Some(ref project) = self.project {
                tracing::info!("Saving project: {}", project.name());
            }
        }
        
        if ctrl && engine.input.is_key_just_pressed(KeyCode::N) {
            tracing::info!("Creating new scene...");
        }
        
        if ctrl && engine.input.is_key_just_pressed(KeyCode::Z) {
            tracing::info!("Undo");
        }
        
        if ctrl && engine.input.is_key_just_pressed(KeyCode::Y) {
            tracing::info!("Redo");
        }
        
        if engine.input.is_key_just_pressed(KeyCode::Delete) {
            if self.panels.hierarchy.selected.is_some() {
                tracing::info!("Delete selected object");
                self.panels.hierarchy.selected = None;
            }
        }
        
        if engine.input.is_key_just_pressed(KeyCode::Escape) {
            self.panels.hierarchy.selected = None;
        }
        
        // Gizmo mode shortcuts
        if engine.input.is_key_just_pressed(KeyCode::W) && !ctrl {
            self.viewport.gizmo_mode = viewport::GizmoMode::Translate;
        }
        if engine.input.is_key_just_pressed(KeyCode::E) && !ctrl {
            self.viewport.gizmo_mode = viewport::GizmoMode::Rotate;
        }
        if engine.input.is_key_just_pressed(KeyCode::R) && !ctrl {
            self.viewport.gizmo_mode = viewport::GizmoMode::Scale;
        }
    }
}
