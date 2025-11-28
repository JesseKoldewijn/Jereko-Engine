//! egui integration with the engine.
//! 
//! This module provides the glue code to integrate egui with wgpu rendering.

// Note: Full egui integration requires handling input events from winit
// and rendering the egui output with wgpu. For now, we use egui's context
// directly which gives us the UI layout capabilities.

// In a full implementation, you would:
// 1. Create egui_winit::State to handle input
// 2. Create egui_wgpu::Renderer to render egui output
// 3. Forward winit events to egui
// 4. Render egui primitives after scene rendering

/// Helper to set up egui with a dark theme suitable for editors.
pub fn setup_dark_theme(ctx: &egui::Context) {
    let mut style = (*ctx.style()).clone();
    
    // Darker background colors
    style.visuals.window_fill = egui::Color32::from_rgb(30, 30, 35);
    style.visuals.panel_fill = egui::Color32::from_rgb(25, 25, 30);
    style.visuals.faint_bg_color = egui::Color32::from_rgb(35, 35, 40);
    
    // Widget colors
    style.visuals.widgets.noninteractive.bg_fill = egui::Color32::from_rgb(40, 40, 45);
    style.visuals.widgets.inactive.bg_fill = egui::Color32::from_rgb(50, 50, 55);
    style.visuals.widgets.hovered.bg_fill = egui::Color32::from_rgb(60, 60, 70);
    style.visuals.widgets.active.bg_fill = egui::Color32::from_rgb(70, 70, 85);
    
    // Selection color
    style.visuals.selection.bg_fill = egui::Color32::from_rgb(60, 90, 140);
    
    // Text colors
    style.visuals.widgets.noninteractive.fg_stroke.color = egui::Color32::from_rgb(200, 200, 200);
    style.visuals.widgets.inactive.fg_stroke.color = egui::Color32::from_rgb(180, 180, 180);
    style.visuals.widgets.hovered.fg_stroke.color = egui::Color32::WHITE;
    style.visuals.widgets.active.fg_stroke.color = egui::Color32::WHITE;
    
    ctx.set_style(style);
}



