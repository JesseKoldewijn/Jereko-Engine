//! Shader sources for the engine.

/// 2D rendering shader (WGSL).
pub const SHADER_2D: &str = r#"
// Vertex shader for 2D rendering

struct VertexInput {
    @location(0) position: vec2<f32>,
    @location(1) tex_coords: vec2<f32>,
    @location(2) color: vec4<f32>,
};

struct VertexOutput {
    @builtin(position) clip_position: vec4<f32>,
    @location(0) tex_coords: vec2<f32>,
    @location(1) color: vec4<f32>,
};

struct Uniforms {
    projection: mat4x4<f32>,
};

@group(0) @binding(0)
var<uniform> uniforms: Uniforms;

@vertex
fn vs_main(in: VertexInput) -> VertexOutput {
    var out: VertexOutput;
    out.clip_position = uniforms.projection * vec4<f32>(in.position, 0.0, 1.0);
    out.tex_coords = in.tex_coords;
    out.color = in.color;
    return out;
}

@group(1) @binding(0)
var t_diffuse: texture_2d<f32>;
@group(1) @binding(1)
var s_diffuse: sampler;

@fragment
fn fs_main(in: VertexOutput) -> @location(0) vec4<f32> {
    let tex_color = textureSample(t_diffuse, s_diffuse, in.tex_coords);
    
    // Coverage is stored in RED channel for driver compatibility
    // (some drivers have issues with alpha channel)
    let coverage = tex_color.r;
    
    // For text, we want: output color where there's coverage, transparent elsewhere
    let final_color = in.color.rgb * coverage;
    let final_alpha = in.color.a * coverage;
    
    // Skip fully transparent pixels
    if final_alpha < 0.001 {
        discard;
    }
    
    return vec4<f32>(final_color, final_alpha);
}

// Fragment shader for solid colors (no texture)
@fragment
fn fs_solid(in: VertexOutput) -> @location(0) vec4<f32> {
    return in.color;
}
"#;

/// 3D rendering shader (WGSL) - PBR-style.
pub const SHADER_3D: &str = r#"
// Vertex shader for 3D rendering

struct VertexInput {
    @location(0) position: vec3<f32>,
    @location(1) normal: vec3<f32>,
    @location(2) tex_coords: vec2<f32>,
};

struct VertexOutput {
    @builtin(position) clip_position: vec4<f32>,
    @location(0) world_position: vec3<f32>,
    @location(1) world_normal: vec3<f32>,
    @location(2) tex_coords: vec2<f32>,
};

struct CameraUniforms {
    view_proj: mat4x4<f32>,
    view_pos: vec3<f32>,
    _padding: f32,
};

struct ModelUniforms {
    model: mat4x4<f32>,
    normal_matrix: mat4x4<f32>,
};

@group(0) @binding(0)
var<uniform> camera: CameraUniforms;

@group(1) @binding(0)
var<uniform> model: ModelUniforms;

@vertex
fn vs_main(in: VertexInput) -> VertexOutput {
    var out: VertexOutput;
    let world_pos = model.model * vec4<f32>(in.position, 1.0);
    out.world_position = world_pos.xyz;
    out.clip_position = camera.view_proj * world_pos;
    out.world_normal = (model.normal_matrix * vec4<f32>(in.normal, 0.0)).xyz;
    out.tex_coords = in.tex_coords;
    return out;
}

struct MaterialUniforms {
    base_color: vec4<f32>,
    metallic: f32,
    roughness: f32,
    _padding: vec2<f32>,
};

struct Light {
    position: vec3<f32>,
    _padding1: f32,
    color: vec3<f32>,
    intensity: f32,
};

@group(2) @binding(0)
var<uniform> material: MaterialUniforms;

@group(2) @binding(1)
var t_albedo: texture_2d<f32>;
@group(2) @binding(2)
var s_albedo: sampler;

// Simple lighting calculation
fn calculate_lighting(
    world_pos: vec3<f32>,
    normal: vec3<f32>,
    view_dir: vec3<f32>,
    base_color: vec3<f32>,
) -> vec3<f32> {
    // Ambient
    let ambient = vec3<f32>(0.03) * base_color;
    
    // Simple directional light from above-right
    let light_dir = normalize(vec3<f32>(1.0, 1.0, 0.5));
    let light_color = vec3<f32>(1.0, 0.98, 0.95);
    
    // Diffuse
    let diff = max(dot(normal, light_dir), 0.0);
    let diffuse = diff * light_color * base_color;
    
    // Specular (Blinn-Phong)
    let halfway = normalize(light_dir + view_dir);
    let spec = pow(max(dot(normal, halfway), 0.0), 32.0);
    let specular = spec * light_color * (1.0 - material.roughness);
    
    return ambient + diffuse + specular * 0.5;
}

@fragment
fn fs_main(in: VertexOutput) -> @location(0) vec4<f32> {
    let normal = normalize(in.world_normal);
    let view_dir = normalize(camera.view_pos - in.world_position);
    
    // Sample texture or use base color
    let tex_color = textureSample(t_albedo, s_albedo, in.tex_coords);
    let base_color = material.base_color.rgb * tex_color.rgb;
    
    let lit_color = calculate_lighting(in.world_position, normal, view_dir, base_color);
    
    return vec4<f32>(lit_color, material.base_color.a * tex_color.a);
}

// Solid color fragment shader (no texture)
@fragment
fn fs_solid(in: VertexOutput) -> @location(0) vec4<f32> {
    let normal = normalize(in.world_normal);
    let view_dir = normalize(camera.view_pos - in.world_position);
    
    let lit_color = calculate_lighting(in.world_position, normal, view_dir, material.base_color.rgb);
    
    return vec4<f32>(lit_color, material.base_color.a);
}
"#;

/// Grid shader for the editor.
pub const SHADER_GRID: &str = r#"
struct VertexOutput {
    @builtin(position) clip_position: vec4<f32>,
    @location(0) world_position: vec3<f32>,
};

struct CameraUniforms {
    view_proj: mat4x4<f32>,
    view_pos: vec3<f32>,
    _padding: f32,
};

@group(0) @binding(0)
var<uniform> camera: CameraUniforms;

@vertex
fn vs_main(@builtin(vertex_index) vertex_index: u32) -> VertexOutput {
    // Generate a large quad on the XZ plane
    var positions = array<vec2<f32>, 6>(
        vec2<f32>(-1.0, -1.0),
        vec2<f32>(1.0, -1.0),
        vec2<f32>(1.0, 1.0),
        vec2<f32>(-1.0, -1.0),
        vec2<f32>(1.0, 1.0),
        vec2<f32>(-1.0, 1.0),
    );
    
    let pos = positions[vertex_index] * 100.0;
    var out: VertexOutput;
    out.world_position = vec3<f32>(pos.x, 0.0, pos.y);
    out.clip_position = camera.view_proj * vec4<f32>(out.world_position, 1.0);
    return out;
}

@fragment
fn fs_main(in: VertexOutput) -> @location(0) vec4<f32> {
    let grid_size = 1.0;
    let line_width = 0.02;
    
    let grid_x = abs(fract(in.world_position.x / grid_size + 0.5) - 0.5);
    let grid_z = abs(fract(in.world_position.z / grid_size + 0.5) - 0.5);
    
    let line = min(grid_x, grid_z);
    
    if line < line_width {
        // Fade based on distance from camera
        let dist = length(in.world_position - camera.view_pos);
        let fade = 1.0 - smoothstep(10.0, 50.0, dist);
        
        // Axis coloring
        if abs(in.world_position.x) < line_width * grid_size {
            return vec4<f32>(0.2, 0.2, 0.8, fade * 0.8); // Blue for Z axis
        }
        if abs(in.world_position.z) < line_width * grid_size {
            return vec4<f32>(0.8, 0.2, 0.2, fade * 0.8); // Red for X axis
        }
        
        return vec4<f32>(0.5, 0.5, 0.5, fade * 0.3);
    }
    
    discard;
}
"#;

