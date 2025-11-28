//! Editor viewport for scene rendering.

use je_engine::Engine;
use glam::{Vec3, Vec4, Mat4};

/// Gizmo mode for object manipulation.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum GizmoMode {
    Translate,
    Rotate,
    Scale,
}

impl Default for GizmoMode {
    fn default() -> Self {
        Self::Translate
    }
}

/// The main viewport for rendering the scene in the editor.
pub struct Viewport {
    /// Viewport size.
    size: (u32, u32),
    
    /// Viewport rect (for egui).
    rect: egui::Rect,
    
    /// Camera position.
    camera_position: Vec3,
    
    /// Camera target (look-at point).
    camera_target: Vec3,
    
    /// Camera up vector.
    camera_up: Vec3,
    
    /// Field of view in degrees.
    fov: f32,
    
    /// Near clipping plane.
    near: f32,
    
    /// Far clipping plane.
    far: f32,
    
    /// Camera movement speed.
    move_speed: f32,
    
    /// Mouse sensitivity.
    mouse_sensitivity: f32,
    
    /// Whether camera is being controlled.
    camera_active: bool,
    
    /// Current gizmo mode.
    pub gizmo_mode: GizmoMode,
    
    /// Show grid.
    pub show_grid: bool,
}

impl Viewport {
    /// Create a new viewport.
    pub fn new() -> Self {
        Self {
            size: (1280, 720),
            rect: egui::Rect::from_min_size(egui::pos2(0.0, 0.0), egui::vec2(1280.0, 720.0)),
            camera_position: Vec3::new(5.0, 5.0, 5.0),
            camera_target: Vec3::ZERO,
            camera_up: Vec3::Y,
            fov: 60.0,
            near: 0.1,
            far: 1000.0,
            move_speed: 10.0,
            mouse_sensitivity: 0.3,
            camera_active: false,
            gizmo_mode: GizmoMode::Translate,
            show_grid: true,
        }
    }

    /// Set the viewport rect.
    pub fn set_rect(&mut self, rect: egui::Rect) {
        self.rect = rect;
        self.size = (rect.width() as u32, rect.height() as u32);
    }

    /// Initialize the viewport.
    pub fn init(&mut self, _engine: &mut Engine) {
        // Initialize viewport resources
    }

    /// Update the viewport.
    pub fn update(&mut self, engine: &mut Engine, delta_time: f32) {
        self.handle_camera_input(engine, delta_time);
    }

    /// Handle camera input.
    fn handle_camera_input(&mut self, engine: &mut Engine, delta_time: f32) {
        use je_engine::input::{KeyCode, MouseButton};
        
        // Right-click to control camera
        self.camera_active = engine.input.is_mouse_pressed(MouseButton::Right);
        
        if self.camera_active {
            let move_speed = self.move_speed * delta_time;
            
            // Calculate camera directions
            let forward = (self.camera_target - self.camera_position).normalize();
            let right = forward.cross(self.camera_up).normalize();
            
            // WASD movement (only when not in gizmo mode shortcuts)
            let ctrl = engine.input.is_key_pressed(KeyCode::LControl);
            
            if !ctrl {
                if engine.input.is_key_pressed(KeyCode::W) {
                    self.camera_position += forward * move_speed;
                    self.camera_target += forward * move_speed;
                }
                if engine.input.is_key_pressed(KeyCode::S) {
                    self.camera_position -= forward * move_speed;
                    self.camera_target -= forward * move_speed;
                }
                if engine.input.is_key_pressed(KeyCode::A) {
                    self.camera_position -= right * move_speed;
                    self.camera_target -= right * move_speed;
                }
                if engine.input.is_key_pressed(KeyCode::D) {
                    self.camera_position += right * move_speed;
                    self.camera_target += right * move_speed;
                }
            }
            
            if engine.input.is_key_pressed(KeyCode::Q) {
                self.camera_position -= self.camera_up * move_speed;
                self.camera_target -= self.camera_up * move_speed;
            }
            if engine.input.is_key_pressed(KeyCode::E) {
                self.camera_position += self.camera_up * move_speed;
                self.camera_target += self.camera_up * move_speed;
            }
            
            // Mouse look
            let mouse_delta = engine.input.mouse_delta();
            if mouse_delta.length_squared() > 0.0 {
                let yaw = -mouse_delta.x * self.mouse_sensitivity * delta_time;
                let pitch = -mouse_delta.y * self.mouse_sensitivity * delta_time;
                
                // Rotate camera target around camera position
                let offset = self.camera_target - self.camera_position;
                let rotation = glam::Quat::from_euler(glam::EulerRot::YXZ, yaw, pitch, 0.0);
                self.camera_target = self.camera_position + rotation * offset;
            }
        }
        
        // Scroll to zoom
        let scroll = engine.input.scroll_delta();
        if scroll.y.abs() > 0.0 {
            let forward = (self.camera_target - self.camera_position).normalize();
            self.camera_position += forward * scroll.y * 2.0;
        }
        
        // Focus on origin with F key
        if engine.input.is_key_just_pressed(KeyCode::F) {
            self.camera_target = Vec3::ZERO;
        }
    }

    /// Render the viewport.
    pub fn render(&mut self, engine: &mut Engine) {
        // First, collect scene object transforms
        let object_transforms: Vec<Mat4> = engine.scenes.active()
            .map(|scene| {
                scene.iter()
                    .map(|obj| obj.transform().matrix())
                    .collect()
            })
            .unwrap_or_default();

        if let Some(graphics) = engine.graphics_mut() {
            let aspect = self.size.0 as f32 / self.size.1.max(1) as f32;
            
            // Calculate view and projection matrices
            let view = Mat4::look_at_rh(self.camera_position, self.camera_target, self.camera_up);
            let projection = Mat4::perspective_rh(
                self.fov.to_radians(),
                aspect,
                self.near,
                self.far,
            );
            
            // Set camera on renderer
            let renderer = graphics.renderer_mut();
            renderer.renderer_3d_mut().set_camera(view, projection);
            
            // Set editor-friendly clear color
            renderer.set_clear_color(0.15, 0.15, 0.18, 1.0);
            
            // Draw grid/ground plane
            if self.show_grid {
                renderer.renderer_3d_mut().draw_plane(
                    Mat4::from_scale(Vec3::splat(10.0)),
                    Vec4::new(0.3, 0.3, 0.35, 0.5),
                );
            }
            
            // Draw scene objects
            for matrix in object_transforms {
                renderer.renderer_3d_mut().draw_cube(
                    matrix,
                    Vec4::new(0.7, 0.7, 0.7, 1.0),
                );
            }
            
            // Draw coordinate axes at origin
            let renderer_3d = renderer.renderer_3d_mut();
            // X axis (red)
            renderer_3d.draw_cube(
                Mat4::from_scale_rotation_translation(
                    Vec3::new(1.0, 0.05, 0.05),
                    glam::Quat::IDENTITY,
                    Vec3::new(0.5, 0.0, 0.0),
                ),
                Vec4::new(1.0, 0.2, 0.2, 1.0),
            );
            // Y axis (green)
            renderer_3d.draw_cube(
                Mat4::from_scale_rotation_translation(
                    Vec3::new(0.05, 1.0, 0.05),
                    glam::Quat::IDENTITY,
                    Vec3::new(0.0, 0.5, 0.0),
                ),
                Vec4::new(0.2, 1.0, 0.2, 1.0),
            );
            // Z axis (blue)
            renderer_3d.draw_cube(
                Mat4::from_scale_rotation_translation(
                    Vec3::new(0.05, 0.05, 1.0),
                    glam::Quat::IDENTITY,
                    Vec3::new(0.0, 0.0, 0.5),
                ),
                Vec4::new(0.2, 0.2, 1.0, 1.0),
            );
        }
    }

    /// Resize the viewport.
    pub fn resize(&mut self, width: u32, height: u32) {
        self.size = (width, height);
    }

    /// Get the view matrix.
    pub fn view_matrix(&self) -> Mat4 {
        Mat4::look_at_rh(self.camera_position, self.camera_target, self.camera_up)
    }

    /// Get the projection matrix.
    pub fn projection_matrix(&self) -> Mat4 {
        let aspect = self.size.0 as f32 / self.size.1.max(1) as f32;
        Mat4::perspective_rh(self.fov.to_radians(), aspect, self.near, self.far)
    }
}

impl Default for Viewport {
    fn default() -> Self {
        Self::new()
    }
}
