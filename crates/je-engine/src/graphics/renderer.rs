//! Rendering systems.

use bytemuck::{Pod, Zeroable};
use glam::{Mat4, Vec2, Vec3, Vec4};
use std::mem;
use wgpu::util::DeviceExt;

use super::GraphicsError;
use super::shaders;

/// Main renderer that manages both 2D and 3D rendering.
pub struct Renderer {
    /// 2D renderer.
    renderer_2d: Renderer2D,

    /// 3D renderer.
    renderer_3d: Renderer3D,

    /// Clear color.
    clear_color: wgpu::Color,

    /// Current viewport size.
    viewport_size: (u32, u32),
}

impl Renderer {
    /// Create a new renderer.
    pub fn new(
        device: &wgpu::Device,
        queue: &wgpu::Queue,
        format: Option<wgpu::TextureFormat>,
        size: (u32, u32),
    ) -> Result<Self, GraphicsError> {
        let format = format.unwrap_or(wgpu::TextureFormat::Bgra8UnormSrgb);

        let mut renderer_2d = Renderer2D::new(device, queue, format)?;
        let mut renderer_3d = Renderer3D::new(device, queue, format)?;

        // Initialize with correct viewport size
        renderer_2d.resize(device, size.0, size.1);
        renderer_3d.resize(device, size.0, size.1);

        Ok(Self {
            renderer_2d,
            renderer_3d,
            clear_color: wgpu::Color {
                r: 0.1,
                g: 0.1,
                b: 0.15,
                a: 1.0,
            },
            viewport_size: size,
        })
    }

    /// Set the clear color.
    pub fn set_clear_color(&mut self, r: f32, g: f32, b: f32, a: f32) {
        self.clear_color = wgpu::Color {
            r: r as f64,
            g: g as f64,
            b: b as f64,
            a: a as f64,
        };
    }

    /// Get the 2D renderer.
    pub fn renderer_2d(&self) -> &Renderer2D {
        &self.renderer_2d
    }

    /// Get the 2D renderer mutably.
    pub fn renderer_2d_mut(&mut self) -> &mut Renderer2D {
        &mut self.renderer_2d
    }

    /// Get the 3D renderer.
    pub fn renderer_3d(&self) -> &Renderer3D {
        &self.renderer_3d
    }

    /// Get the 3D renderer mutably.
    pub fn renderer_3d_mut(&mut self) -> &mut Renderer3D {
        &mut self.renderer_3d
    }

    /// Handle resize.
    pub fn resize(&mut self, device: &wgpu::Device, width: u32, height: u32) {
        self.viewport_size = (width, height);
        self.renderer_2d.resize(device, width, height);
        self.renderer_3d.resize(device, width, height);
    }

    /// Render a frame.
    pub fn render(
        &mut self,
        device: &wgpu::Device,
        queue: &wgpu::Queue,
        encoder: &mut wgpu::CommandEncoder,
        view: &wgpu::TextureView,
        depth_view: Option<&wgpu::TextureView>,
    ) -> Result<(), GraphicsError> {
        let (vp_w, vp_h) = self.viewport_size;

        // Only use 3D render pass with depth if there are 3D draw commands
        let has_3d_content = !self.renderer_3d.is_draw_queue_empty();

        if has_3d_content {
            // Render 3D first (with depth)
            let mut render_pass = encoder.begin_render_pass(&wgpu::RenderPassDescriptor {
                label: Some("3D Render Pass"),
                color_attachments: &[Some(wgpu::RenderPassColorAttachment {
                    view,
                    resolve_target: None,
                    ops: wgpu::Operations {
                        load: wgpu::LoadOp::Clear(self.clear_color),
                        store: wgpu::StoreOp::Store,
                    },
                })],
                depth_stencil_attachment: depth_view.map(|dv| {
                    wgpu::RenderPassDepthStencilAttachment {
                        view: dv,
                        depth_ops: Some(wgpu::Operations {
                            load: wgpu::LoadOp::Clear(1.0),
                            store: wgpu::StoreOp::Store,
                        }),
                        stencil_ops: None,
                    }
                }),
                timestamp_writes: None,
                occlusion_query_set: None,
            });

            // Set explicit viewport to ensure full window coverage
            render_pass.set_viewport(0.0, 0.0, vp_w as f32, vp_h as f32, 0.0, 1.0);
            self.renderer_3d.render(device, queue, &mut render_pass);
        }

        // 2D render pass (clears if no 3D content, otherwise loads)
        {
            let mut render_pass = encoder.begin_render_pass(&wgpu::RenderPassDescriptor {
                label: Some("2D Render Pass"),
                color_attachments: &[Some(wgpu::RenderPassColorAttachment {
                    view,
                    resolve_target: None,
                    ops: wgpu::Operations {
                        load: if has_3d_content {
                            wgpu::LoadOp::Load // Don't clear, draw on top of 3D
                        } else {
                            wgpu::LoadOp::Clear(self.clear_color) // Clear when no 3D
                        },
                        store: wgpu::StoreOp::Store,
                    },
                })],
                depth_stencil_attachment: None,
                timestamp_writes: None,
                occlusion_query_set: None,
            });

            // Set explicit viewport to ensure full window coverage
            render_pass.set_viewport(0.0, 0.0, vp_w as f32, vp_h as f32, 0.0, 1.0);
            self.renderer_2d.render(device, queue, &mut render_pass);
        }

        Ok(())
    }
}

// ============================================================================
// 2D RENDERER
// ============================================================================

/// 2D vertex data.
#[repr(C)]
#[derive(Copy, Clone, Debug, Pod, Zeroable)]
pub struct Vertex2D {
    pub position: [f32; 2],
    pub tex_coords: [f32; 2],
    pub color: [f32; 4],
}

impl Vertex2D {
    const ATTRIBS: [wgpu::VertexAttribute; 3] = wgpu::vertex_attr_array![
        0 => Float32x2,
        1 => Float32x2,
        2 => Float32x4,
    ];

    pub fn desc() -> wgpu::VertexBufferLayout<'static> {
        wgpu::VertexBufferLayout {
            array_stride: mem::size_of::<Vertex2D>() as wgpu::BufferAddress,
            step_mode: wgpu::VertexStepMode::Vertex,
            attributes: &Self::ATTRIBS,
        }
    }
}

/// 2D uniforms.
#[repr(C)]
#[derive(Copy, Clone, Debug, Pod, Zeroable)]
struct Uniforms2D {
    projection: [[f32; 4]; 4],
}

/// Glyph information for text rendering.
#[derive(Clone, Copy)]
struct GlyphInfo {
    /// UV coordinates in atlas (x, y, width, height) normalized 0-1.
    uv: [f32; 4],
    /// Size in pixels.
    size: (f32, f32),
    /// Horizontal offset from cursor.
    xmin: f32,
    /// Vertical offset from cursor (distance from top of em-square).
    ymin: f32,
    /// Horizontal advance.
    advance: f32,
}

/// 2D rendering system.
pub struct Renderer2D {
    /// Render pipeline for solid colors.
    pipeline: wgpu::RenderPipeline,

    /// Uniform buffer.
    uniform_buffer: wgpu::Buffer,

    /// Uniform bind group.
    uniform_bind_group: wgpu::BindGroup,

    /// Vertex buffer (dynamic).
    vertex_buffer: wgpu::Buffer,

    /// Index buffer (dynamic).
    index_buffer: wgpu::Buffer,

    /// White texture for solid colors.
    #[allow(dead_code)]
    white_texture: wgpu::Texture,
    #[allow(dead_code)]
    white_texture_view: wgpu::TextureView,
    #[allow(dead_code)]
    sampler: wgpu::Sampler,
    texture_bind_group: wgpu::BindGroup,
    #[allow(dead_code)]
    texture_bind_group_layout: wgpu::BindGroupLayout,

    /// Font atlas texture.
    #[allow(dead_code)]
    font_atlas_texture: wgpu::Texture,
    #[allow(dead_code)]
    font_atlas_view: wgpu::TextureView,
    font_atlas_bind_group: wgpu::BindGroup,

    /// Glyph information for ASCII characters 32-126.
    glyphs: Vec<GlyphInfo>,

    /// Font line height.
    font_line_height: f32,

    /// Viewport size.
    viewport_size: (u32, u32),

    /// Draw commands queued for this frame.
    vertices: Vec<Vertex2D>,
    indices: Vec<u32>,

    /// Text vertices (rendered with font atlas).
    text_vertices: Vec<Vertex2D>,
    text_indices: Vec<u32>,

    /// Maximum vertices/indices.
    #[allow(dead_code)]
    max_vertices: usize,
    #[allow(dead_code)]
    max_indices: usize,
}

impl Renderer2D {
    const MAX_VERTICES: usize = 100_000;
    const MAX_INDICES: usize = 150_000;

    /// Create a new 2D renderer.
    pub fn new(
        device: &wgpu::Device,
        queue: &wgpu::Queue,
        format: wgpu::TextureFormat,
    ) -> Result<Self, GraphicsError> {
        // Create shader module
        let shader = device.create_shader_module(wgpu::ShaderModuleDescriptor {
            label: Some("2D Shader"),
            source: wgpu::ShaderSource::Wgsl(shaders::SHADER_2D.into()),
        });

        // Create uniform buffer
        let uniform_buffer = device.create_buffer(&wgpu::BufferDescriptor {
            label: Some("2D Uniform Buffer"),
            size: mem::size_of::<Uniforms2D>() as u64,
            usage: wgpu::BufferUsages::UNIFORM | wgpu::BufferUsages::COPY_DST,
            mapped_at_creation: false,
        });

        // Create uniform bind group layout
        let uniform_bind_group_layout =
            device.create_bind_group_layout(&wgpu::BindGroupLayoutDescriptor {
                label: Some("2D Uniform Bind Group Layout"),
                entries: &[wgpu::BindGroupLayoutEntry {
                    binding: 0,
                    visibility: wgpu::ShaderStages::VERTEX,
                    ty: wgpu::BindingType::Buffer {
                        ty: wgpu::BufferBindingType::Uniform,
                        has_dynamic_offset: false,
                        min_binding_size: None,
                    },
                    count: None,
                }],
            });

        let uniform_bind_group = device.create_bind_group(&wgpu::BindGroupDescriptor {
            label: Some("2D Uniform Bind Group"),
            layout: &uniform_bind_group_layout,
            entries: &[wgpu::BindGroupEntry {
                binding: 0,
                resource: uniform_buffer.as_entire_binding(),
            }],
        });

        // Create texture bind group layout
        let texture_bind_group_layout =
            device.create_bind_group_layout(&wgpu::BindGroupLayoutDescriptor {
                label: Some("2D Texture Bind Group Layout"),
                entries: &[
                    wgpu::BindGroupLayoutEntry {
                        binding: 0,
                        visibility: wgpu::ShaderStages::FRAGMENT,
                        ty: wgpu::BindingType::Texture {
                            sample_type: wgpu::TextureSampleType::Float { filterable: true },
                            view_dimension: wgpu::TextureViewDimension::D2,
                            multisampled: false,
                        },
                        count: None,
                    },
                    wgpu::BindGroupLayoutEntry {
                        binding: 1,
                        visibility: wgpu::ShaderStages::FRAGMENT,
                        ty: wgpu::BindingType::Sampler(wgpu::SamplerBindingType::Filtering),
                        count: None,
                    },
                ],
            });

        // Create white texture
        let white_texture = device.create_texture(&wgpu::TextureDescriptor {
            label: Some("White Texture"),
            size: wgpu::Extent3d {
                width: 1,
                height: 1,
                depth_or_array_layers: 1,
            },
            mip_level_count: 1,
            sample_count: 1,
            dimension: wgpu::TextureDimension::D2,
            format: wgpu::TextureFormat::Rgba8UnormSrgb,
            usage: wgpu::TextureUsages::TEXTURE_BINDING | wgpu::TextureUsages::COPY_DST,
            view_formats: &[],
        });

        queue.write_texture(
            wgpu::ImageCopyTexture {
                texture: &white_texture,
                mip_level: 0,
                origin: wgpu::Origin3d::ZERO,
                aspect: wgpu::TextureAspect::All,
            },
            &[255u8, 255, 255, 255],
            wgpu::ImageDataLayout {
                offset: 0,
                bytes_per_row: Some(4),
                rows_per_image: Some(1),
            },
            wgpu::Extent3d {
                width: 1,
                height: 1,
                depth_or_array_layers: 1,
            },
        );

        let white_texture_view = white_texture.create_view(&wgpu::TextureViewDescriptor::default());

        let sampler = device.create_sampler(&wgpu::SamplerDescriptor {
            address_mode_u: wgpu::AddressMode::ClampToEdge,
            address_mode_v: wgpu::AddressMode::ClampToEdge,
            address_mode_w: wgpu::AddressMode::ClampToEdge,
            mag_filter: wgpu::FilterMode::Linear,
            min_filter: wgpu::FilterMode::Linear,
            mipmap_filter: wgpu::FilterMode::Nearest,
            ..Default::default()
        });

        let texture_bind_group = device.create_bind_group(&wgpu::BindGroupDescriptor {
            label: Some("White Texture Bind Group"),
            layout: &texture_bind_group_layout,
            entries: &[
                wgpu::BindGroupEntry {
                    binding: 0,
                    resource: wgpu::BindingResource::TextureView(&white_texture_view),
                },
                wgpu::BindGroupEntry {
                    binding: 1,
                    resource: wgpu::BindingResource::Sampler(&sampler),
                },
            ],
        });

        // Create pipeline layout
        let pipeline_layout = device.create_pipeline_layout(&wgpu::PipelineLayoutDescriptor {
            label: Some("2D Pipeline Layout"),
            bind_group_layouts: &[&uniform_bind_group_layout, &texture_bind_group_layout],
            push_constant_ranges: &[],
        });

        // Create render pipeline - use fs_main which samples the white texture
        // This effectively becomes a solid color since white texture * color = color
        let pipeline = device.create_render_pipeline(&wgpu::RenderPipelineDescriptor {
            label: Some("2D Render Pipeline"),
            layout: Some(&pipeline_layout),
            vertex: wgpu::VertexState {
                module: &shader,
                entry_point: Some("vs_main"),
                buffers: &[Vertex2D::desc()],
                compilation_options: Default::default(),
            },
            fragment: Some(wgpu::FragmentState {
                module: &shader,
                entry_point: Some("fs_main"), // Uses texture sampling with white texture
                targets: &[Some(wgpu::ColorTargetState {
                    format,
                    // Use premultiplied alpha blending for better compatibility
                    blend: Some(wgpu::BlendState::PREMULTIPLIED_ALPHA_BLENDING),
                    write_mask: wgpu::ColorWrites::ALL,
                })],
                compilation_options: Default::default(),
            }),
            primitive: wgpu::PrimitiveState {
                topology: wgpu::PrimitiveTopology::TriangleList,
                strip_index_format: None,
                front_face: wgpu::FrontFace::Ccw,
                cull_mode: None,
                polygon_mode: wgpu::PolygonMode::Fill,
                unclipped_depth: false,
                conservative: false,
            },
            depth_stencil: None,
            multisample: wgpu::MultisampleState::default(),
            multiview: None,
            cache: None,
        });

        // Create vertex and index buffers
        let vertex_buffer = device.create_buffer(&wgpu::BufferDescriptor {
            label: Some("2D Vertex Buffer"),
            size: (Self::MAX_VERTICES * mem::size_of::<Vertex2D>()) as u64,
            usage: wgpu::BufferUsages::VERTEX | wgpu::BufferUsages::COPY_DST,
            mapped_at_creation: false,
        });

        let index_buffer = device.create_buffer(&wgpu::BufferDescriptor {
            label: Some("2D Index Buffer"),
            size: (Self::MAX_INDICES * mem::size_of::<u32>()) as u64,
            usage: wgpu::BufferUsages::INDEX | wgpu::BufferUsages::COPY_DST,
            mapped_at_creation: false,
        });

        // Create font atlas
        let (font_atlas_texture, font_atlas_view, glyphs, font_line_height) =
            Self::create_font_atlas(device, queue);

        let font_atlas_bind_group = device.create_bind_group(&wgpu::BindGroupDescriptor {
            label: Some("Font Atlas Bind Group"),
            layout: &texture_bind_group_layout,
            entries: &[
                wgpu::BindGroupEntry {
                    binding: 0,
                    resource: wgpu::BindingResource::TextureView(&font_atlas_view),
                },
                wgpu::BindGroupEntry {
                    binding: 1,
                    resource: wgpu::BindingResource::Sampler(&sampler),
                },
            ],
        });

        Ok(Self {
            pipeline,
            uniform_buffer,
            uniform_bind_group,
            vertex_buffer,
            index_buffer,
            white_texture,
            white_texture_view,
            sampler,
            texture_bind_group,
            texture_bind_group_layout,
            font_atlas_texture,
            font_atlas_view,
            font_atlas_bind_group,
            glyphs,
            font_line_height,
            viewport_size: (1, 1),
            vertices: Vec::with_capacity(10000),
            indices: Vec::with_capacity(15000),
            text_vertices: Vec::with_capacity(10000),
            text_indices: Vec::with_capacity(15000),
            max_vertices: Self::MAX_VERTICES,
            max_indices: Self::MAX_INDICES,
        })
    }

    /// Create a font atlas texture.
    fn create_font_atlas(
        device: &wgpu::Device,
        queue: &wgpu::Queue,
    ) -> (wgpu::Texture, wgpu::TextureView, Vec<GlyphInfo>, f32) {
        use fontdue::{Font, FontSettings};

        // Use a built-in font (DejaVu Sans Mono style using fontdue's default)
        // We'll create a simple bitmap font
        let font_data = include_bytes!("fonts/DejaVuSansMono.ttf");
        let font = Font::from_bytes(font_data as &[u8], FontSettings::default())
            .expect("Failed to load font");

        let font_size = 48.0; // Larger base size for better quality
        let atlas_size = 1024u32; // Larger atlas to fit bigger glyphs
        let mut atlas_data = vec![0u8; (atlas_size * atlas_size * 4) as usize];
        let mut glyphs = Vec::with_capacity(95);

        // Get line height
        let line_height = if let Some(metrics) = font.horizontal_line_metrics(font_size) {
            metrics.new_line_size
        } else {
            font_size * 1.2
        };

        // Rasterize ASCII characters 32-126
        let mut cursor_x = 1u32;
        let mut cursor_y = 1u32;
        let mut row_height = 0u32;

        for char_code in 32u8..=126u8 {
            let c = char_code as char;
            let (metrics, bitmap) = font.rasterize(c, font_size);

            let glyph_width = metrics.width as u32;
            let glyph_height = metrics.height as u32;

            // Move to next row if needed
            if cursor_x + glyph_width + 2 > atlas_size {
                cursor_x = 1;
                cursor_y += row_height + 2;
                row_height = 0;
            }

            row_height = row_height.max(glyph_height);

            // Copy glyph bitmap to atlas
            // Store coverage in ALL channels for maximum compatibility with drivers
            for y in 0..glyph_height {
                for x in 0..glyph_width {
                    let src_idx = (y * glyph_width + x) as usize;
                    let dst_x = cursor_x + x;
                    let dst_y = cursor_y + y;
                    let dst_idx = ((dst_y * atlas_size + dst_x) * 4) as usize;

                    if src_idx < bitmap.len() && dst_idx + 3 < atlas_data.len() {
                        let coverage = bitmap[src_idx];
                        // Store coverage in ALL channels for driver compatibility
                        atlas_data[dst_idx] = coverage; // R = coverage
                        atlas_data[dst_idx + 1] = coverage; // G = coverage  
                        atlas_data[dst_idx + 2] = coverage; // B = coverage
                        atlas_data[dst_idx + 3] = coverage; // A = coverage
                    }
                }
            }

            // Store glyph info with offsets
            glyphs.push(GlyphInfo {
                uv: [
                    cursor_x as f32 / atlas_size as f32,
                    cursor_y as f32 / atlas_size as f32,
                    glyph_width as f32 / atlas_size as f32,
                    glyph_height as f32 / atlas_size as f32,
                ],
                size: (glyph_width as f32, glyph_height as f32),
                xmin: metrics.xmin as f32,
                ymin: metrics.ymin as f32,
                advance: metrics.advance_width,
            });

            cursor_x += glyph_width + 2;
        }

        // Debug: save atlas as image file
        #[cfg(debug_assertions)]
        {
            if let Some(img) =
                image::RgbaImage::from_raw(atlas_size, atlas_size, atlas_data.clone())
            {
                let _ = img.save("/tmp/font_atlas_debug.png");
                tracing::info!("Font atlas saved to /tmp/font_atlas_debug.png");
            }
        }

        // Create atlas texture - use linear format for correct alpha blending
        let texture = device.create_texture(&wgpu::TextureDescriptor {
            label: Some("Font Atlas"),
            size: wgpu::Extent3d {
                width: atlas_size,
                height: atlas_size,
                depth_or_array_layers: 1,
            },
            mip_level_count: 1,
            sample_count: 1,
            dimension: wgpu::TextureDimension::D2,
            format: wgpu::TextureFormat::Rgba8Unorm, // Linear, not sRGB - important for correct alpha
            usage: wgpu::TextureUsages::TEXTURE_BINDING | wgpu::TextureUsages::COPY_DST,
            view_formats: &[],
        });

        queue.write_texture(
            wgpu::ImageCopyTexture {
                texture: &texture,
                mip_level: 0,
                origin: wgpu::Origin3d::ZERO,
                aspect: wgpu::TextureAspect::All,
            },
            &atlas_data,
            wgpu::ImageDataLayout {
                offset: 0,
                bytes_per_row: Some(atlas_size * 4),
                rows_per_image: Some(atlas_size),
            },
            wgpu::Extent3d {
                width: atlas_size,
                height: atlas_size,
                depth_or_array_layers: 1,
            },
        );

        let view = texture.create_view(&wgpu::TextureViewDescriptor::default());

        (texture, view, glyphs, line_height)
    }

    /// Resize the renderer.
    pub fn resize(&mut self, _device: &wgpu::Device, width: u32, height: u32) {
        self.viewport_size = (width, height);
    }

    /// Queue a rectangle draw.
    pub fn draw_rect(&mut self, position: Vec2, size: Vec2, color: Vec4) {
        let base_index = self.vertices.len() as u32;

        // Four corners
        self.vertices.push(Vertex2D {
            position: [position.x, position.y],
            tex_coords: [0.0, 0.0],
            color: color.to_array(),
        });
        self.vertices.push(Vertex2D {
            position: [position.x + size.x, position.y],
            tex_coords: [1.0, 0.0],
            color: color.to_array(),
        });
        self.vertices.push(Vertex2D {
            position: [position.x + size.x, position.y + size.y],
            tex_coords: [1.0, 1.0],
            color: color.to_array(),
        });
        self.vertices.push(Vertex2D {
            position: [position.x, position.y + size.y],
            tex_coords: [0.0, 1.0],
            color: color.to_array(),
        });

        // Two triangles
        self.indices.extend_from_slice(&[
            base_index,
            base_index + 1,
            base_index + 2,
            base_index,
            base_index + 2,
            base_index + 3,
        ]);
    }

    /// Queue a circle draw (approximated with segments).
    pub fn draw_circle(&mut self, center: Vec2, radius: f32, color: Vec4) {
        let segments = 32u32;
        let base_index = self.vertices.len() as u32;

        // Center vertex
        self.vertices.push(Vertex2D {
            position: [center.x, center.y],
            tex_coords: [0.5, 0.5],
            color: color.to_array(),
        });

        // Edge vertices
        for i in 0..segments {
            let angle = (i as f32 / segments as f32) * std::f32::consts::TAU;
            let x = center.x + radius * angle.cos();
            let y = center.y + radius * angle.sin();
            self.vertices.push(Vertex2D {
                position: [x, y],
                tex_coords: [0.5 + 0.5 * angle.cos(), 0.5 + 0.5 * angle.sin()],
                color: color.to_array(),
            });
        }

        // Triangle fan indices
        for i in 0..segments {
            let next = (i + 1) % segments;
            self.indices.extend_from_slice(&[
                base_index,            // center
                base_index + 1 + i,    // current edge
                base_index + 1 + next, // next edge
            ]);
        }
    }

    /// Queue a line draw.
    pub fn draw_line(&mut self, start: Vec2, end: Vec2, color: Vec4, thickness: f32) {
        let dir = (end - start).normalize_or_zero();
        let perp = Vec2::new(-dir.y, dir.x) * (thickness * 0.5);

        let base_index = self.vertices.len() as u32;

        self.vertices.push(Vertex2D {
            position: (start - perp).to_array(),
            tex_coords: [0.0, 0.0],
            color: color.to_array(),
        });
        self.vertices.push(Vertex2D {
            position: (start + perp).to_array(),
            tex_coords: [0.0, 1.0],
            color: color.to_array(),
        });
        self.vertices.push(Vertex2D {
            position: (end + perp).to_array(),
            tex_coords: [1.0, 1.0],
            color: color.to_array(),
        });
        self.vertices.push(Vertex2D {
            position: (end - perp).to_array(),
            tex_coords: [1.0, 0.0],
            color: color.to_array(),
        });

        self.indices.extend_from_slice(&[
            base_index,
            base_index + 1,
            base_index + 2,
            base_index,
            base_index + 2,
            base_index + 3,
        ]);
    }

    /// Queue a sprite draw (rectangle with texture).
    pub fn draw_sprite(
        &mut self,
        position: Vec2,
        size: Vec2,
        color: Vec4,
        _texture_id: Option<u32>,
    ) {
        // For now, draw as a colored rectangle
        // TODO: Support actual textures
        self.draw_rect(position, size, color);
    }

    /// Queue text draw.
    pub fn draw_text(&mut self, text: &str, position: Vec2, size: f32, color: Vec4) {
        let scale = size / 48.0; // Base font size is 48
        let mut cursor_x = position.x;
        let mut cursor_y = position.y;

        for c in text.chars() {
            if c == '\n' {
                cursor_x = position.x;
                cursor_y += size * 1.2; // Simple line height
                continue;
            }

            let char_code = c as u8;
            if char_code < 32 || char_code > 126 {
                continue; // Skip non-printable characters
            }

            let glyph_idx = (char_code - 32) as usize;
            if glyph_idx >= self.glyphs.len() {
                continue;
            }

            let glyph = &self.glyphs[glyph_idx];

            // Skip empty glyphs (spaces, etc.) - just advance cursor
            if glyph.size.0 > 0.0 && glyph.size.1 > 0.0 {
                let base_index = self.text_vertices.len() as u32;

                let w = glyph.size.0 * scale;
                let h = glyph.size.1 * scale;

                // Simple positioning: place glyph at cursor with horizontal offset
                let glyph_x = cursor_x + glyph.xmin * scale;
                let glyph_y = cursor_y;

                // UV coordinates - directly from glyph data
                let u0 = glyph.uv[0];
                let v0 = glyph.uv[1];
                let u1 = glyph.uv[0] + glyph.uv[2];
                let v1 = glyph.uv[1] + glyph.uv[3];

                // Add quad for this glyph
                self.text_vertices.push(Vertex2D {
                    position: [glyph_x, glyph_y],
                    tex_coords: [u0, v0],
                    color: color.to_array(),
                });
                self.text_vertices.push(Vertex2D {
                    position: [glyph_x + w, glyph_y],
                    tex_coords: [u1, v0],
                    color: color.to_array(),
                });
                self.text_vertices.push(Vertex2D {
                    position: [glyph_x + w, glyph_y + h],
                    tex_coords: [u1, v1],
                    color: color.to_array(),
                });
                self.text_vertices.push(Vertex2D {
                    position: [glyph_x, glyph_y + h],
                    tex_coords: [u0, v1],
                    color: color.to_array(),
                });

                self.text_indices.extend_from_slice(&[
                    base_index,
                    base_index + 1,
                    base_index + 2,
                    base_index,
                    base_index + 2,
                    base_index + 3,
                ]);
            }

            cursor_x += glyph.advance * scale;
        }
    }

    /// Debug: Draw the font atlas on screen to verify it's correct
    pub fn draw_font_atlas_debug(&mut self, position: Vec2, size: f32) {
        let base_index = self.text_vertices.len() as u32;

        // Draw a quad with the entire font atlas (UV 0,0 to 1,1)
        self.text_vertices.push(Vertex2D {
            position: [position.x, position.y],
            tex_coords: [0.0, 0.0],
            color: [1.0, 1.0, 1.0, 1.0],
        });
        self.text_vertices.push(Vertex2D {
            position: [position.x + size, position.y],
            tex_coords: [1.0, 0.0],
            color: [1.0, 1.0, 1.0, 1.0],
        });
        self.text_vertices.push(Vertex2D {
            position: [position.x + size, position.y + size],
            tex_coords: [1.0, 1.0],
            color: [1.0, 1.0, 1.0, 1.0],
        });
        self.text_vertices.push(Vertex2D {
            position: [position.x, position.y + size],
            tex_coords: [0.0, 1.0],
            color: [1.0, 1.0, 1.0, 1.0],
        });

        self.text_indices.extend_from_slice(&[
            base_index,
            base_index + 1,
            base_index + 2,
            base_index,
            base_index + 2,
            base_index + 3,
        ]);
    }

    /// Get text dimensions.
    pub fn measure_text(&self, text: &str, size: f32) -> Vec2 {
        let scale = size / 48.0;
        let mut max_width = 0.0f32;
        let mut current_width = 0.0f32;
        let mut lines = 1;

        for c in text.chars() {
            if c == '\n' {
                max_width = max_width.max(current_width);
                current_width = 0.0;
                lines += 1;
                continue;
            }

            let char_code = c as u8;
            if char_code < 32 || char_code > 126 {
                continue;
            }

            let glyph_idx = (char_code - 32) as usize;
            if glyph_idx < self.glyphs.len() {
                current_width += self.glyphs[glyph_idx].advance * scale;
            }
        }

        max_width = max_width.max(current_width);
        Vec2::new(max_width, self.font_line_height * scale * lines as f32)
    }

    /// Render all queued draw commands.
    pub fn render<'a>(
        &'a mut self,
        _device: &wgpu::Device,
        queue: &wgpu::Queue,
        render_pass: &mut wgpu::RenderPass<'a>,
    ) {
        // Update projection matrix
        let projection = Mat4::orthographic_rh(
            0.0,
            self.viewport_size.0 as f32,
            self.viewport_size.1 as f32,
            0.0,
            -1.0,
            1.0,
        );

        let uniforms = Uniforms2D {
            projection: projection.to_cols_array_2d(),
        };
        queue.write_buffer(&self.uniform_buffer, 0, bytemuck::cast_slice(&[uniforms]));

        // Draw shapes (with white texture)
        if !self.vertices.is_empty() {
            queue.write_buffer(&self.vertex_buffer, 0, bytemuck::cast_slice(&self.vertices));
            queue.write_buffer(&self.index_buffer, 0, bytemuck::cast_slice(&self.indices));

            render_pass.set_pipeline(&self.pipeline);
            render_pass.set_bind_group(0, &self.uniform_bind_group, &[]);
            render_pass.set_bind_group(1, &self.texture_bind_group, &[]);
            render_pass.set_vertex_buffer(0, self.vertex_buffer.slice(..));
            render_pass.set_index_buffer(self.index_buffer.slice(..), wgpu::IndexFormat::Uint32);
            render_pass.draw_indexed(0..self.indices.len() as u32, 0, 0..1);
        }

        // Draw text (with font atlas texture)
        // Use separate buffer region to avoid potential GPU synchronization issues
        if !self.text_vertices.is_empty() {
            // Write text data to a different offset in the buffer to avoid conflicts
            let text_vertex_offset = 64 * 1024; // 64KB offset for text vertices
            let text_index_offset = 64 * 1024; // 64KB offset for text indices

            queue.write_buffer(
                &self.vertex_buffer,
                text_vertex_offset,
                bytemuck::cast_slice(&self.text_vertices),
            );
            queue.write_buffer(
                &self.index_buffer,
                text_index_offset,
                bytemuck::cast_slice(&self.text_indices),
            );

            render_pass.set_pipeline(&self.pipeline);
            render_pass.set_bind_group(0, &self.uniform_bind_group, &[]);
            render_pass.set_bind_group(1, &self.font_atlas_bind_group, &[]);
            render_pass.set_vertex_buffer(0, self.vertex_buffer.slice(text_vertex_offset..));
            render_pass.set_index_buffer(
                self.index_buffer.slice(text_index_offset..),
                wgpu::IndexFormat::Uint32,
            );
            render_pass.draw_indexed(0..self.text_indices.len() as u32, 0, 0..1);
        }

        // Clear for next frame
        self.vertices.clear();
        self.indices.clear();
        self.text_vertices.clear();
        self.text_indices.clear();
    }
}

// ============================================================================
// 3D RENDERER
// ============================================================================

/// 3D vertex data.
#[repr(C)]
#[derive(Copy, Clone, Debug, Pod, Zeroable)]
pub struct Vertex3D {
    pub position: [f32; 3],
    pub normal: [f32; 3],
    pub tex_coords: [f32; 2],
}

impl Vertex3D {
    const ATTRIBS: [wgpu::VertexAttribute; 3] = wgpu::vertex_attr_array![
        0 => Float32x3,
        1 => Float32x3,
        2 => Float32x2,
    ];

    pub fn desc() -> wgpu::VertexBufferLayout<'static> {
        wgpu::VertexBufferLayout {
            array_stride: mem::size_of::<Vertex3D>() as wgpu::BufferAddress,
            step_mode: wgpu::VertexStepMode::Vertex,
            attributes: &Self::ATTRIBS,
        }
    }
}

/// Camera uniforms.
#[repr(C)]
#[derive(Copy, Clone, Debug, Pod, Zeroable)]
struct CameraUniforms {
    view_proj: [[f32; 4]; 4],
    view_pos: [f32; 3],
    _padding: f32,
}

/// Model uniforms.
#[repr(C)]
#[derive(Copy, Clone, Debug, Pod, Zeroable)]
struct ModelUniforms {
    model: [[f32; 4]; 4],
    normal_matrix: [[f32; 4]; 4],
}

/// Material uniforms.
#[repr(C)]
#[derive(Copy, Clone, Debug, Pod, Zeroable)]
struct MaterialUniforms {
    base_color: [f32; 4],
    metallic: f32,
    roughness: f32,
    _padding: [f32; 2],
}

/// A mesh ready for rendering.
pub struct GpuMesh {
    pub vertex_buffer: wgpu::Buffer,
    pub index_buffer: wgpu::Buffer,
    pub index_count: u32,
}

/// 3D draw command.
#[derive(Clone)]
pub struct DrawCommand3D {
    pub mesh_index: usize,
    pub transform: Mat4,
    pub color: Vec4,
    pub metallic: f32,
    pub roughness: f32,
}

/// 3D rendering system.
pub struct Renderer3D {
    /// Render pipeline.
    pipeline: wgpu::RenderPipeline,

    /// Camera uniform buffer.
    camera_buffer: wgpu::Buffer,
    camera_bind_group: wgpu::BindGroup,

    /// Model uniform buffer.
    model_buffer: wgpu::Buffer,
    model_bind_group_layout: wgpu::BindGroupLayout,
    model_bind_group: wgpu::BindGroup,

    /// Material uniform buffer.
    material_buffer: wgpu::Buffer,
    material_bind_group_layout: wgpu::BindGroupLayout,
    material_bind_group: wgpu::BindGroup,

    /// White texture for materials without textures.
    white_texture_view: wgpu::TextureView,
    sampler: wgpu::Sampler,

    /// Built-in meshes.
    cube_mesh: GpuMesh,
    sphere_mesh: GpuMesh,
    plane_mesh: GpuMesh,

    /// Camera matrices.
    view: Mat4,
    projection: Mat4,
    view_position: Vec3,

    /// Viewport size.
    viewport_size: (u32, u32),

    /// Draw queue.
    draw_queue: Vec<DrawCommand3D>,
}

impl Renderer3D {
    /// Create a new 3D renderer.
    pub fn new(
        device: &wgpu::Device,
        queue: &wgpu::Queue,
        format: wgpu::TextureFormat,
    ) -> Result<Self, GraphicsError> {
        // Create shader
        let shader = device.create_shader_module(wgpu::ShaderModuleDescriptor {
            label: Some("3D Shader"),
            source: wgpu::ShaderSource::Wgsl(shaders::SHADER_3D.into()),
        });

        // Camera bind group layout
        let camera_bind_group_layout =
            device.create_bind_group_layout(&wgpu::BindGroupLayoutDescriptor {
                label: Some("Camera Bind Group Layout"),
                entries: &[wgpu::BindGroupLayoutEntry {
                    binding: 0,
                    visibility: wgpu::ShaderStages::VERTEX | wgpu::ShaderStages::FRAGMENT,
                    ty: wgpu::BindingType::Buffer {
                        ty: wgpu::BufferBindingType::Uniform,
                        has_dynamic_offset: false,
                        min_binding_size: None,
                    },
                    count: None,
                }],
            });

        let camera_buffer = device.create_buffer(&wgpu::BufferDescriptor {
            label: Some("Camera Buffer"),
            size: mem::size_of::<CameraUniforms>() as u64,
            usage: wgpu::BufferUsages::UNIFORM | wgpu::BufferUsages::COPY_DST,
            mapped_at_creation: false,
        });

        let camera_bind_group = device.create_bind_group(&wgpu::BindGroupDescriptor {
            label: Some("Camera Bind Group"),
            layout: &camera_bind_group_layout,
            entries: &[wgpu::BindGroupEntry {
                binding: 0,
                resource: camera_buffer.as_entire_binding(),
            }],
        });

        // Model bind group layout
        let model_bind_group_layout =
            device.create_bind_group_layout(&wgpu::BindGroupLayoutDescriptor {
                label: Some("Model Bind Group Layout"),
                entries: &[wgpu::BindGroupLayoutEntry {
                    binding: 0,
                    visibility: wgpu::ShaderStages::VERTEX,
                    ty: wgpu::BindingType::Buffer {
                        ty: wgpu::BufferBindingType::Uniform,
                        has_dynamic_offset: false,
                        min_binding_size: None,
                    },
                    count: None,
                }],
            });

        let model_buffer = device.create_buffer(&wgpu::BufferDescriptor {
            label: Some("Model Buffer"),
            size: mem::size_of::<ModelUniforms>() as u64,
            usage: wgpu::BufferUsages::UNIFORM | wgpu::BufferUsages::COPY_DST,
            mapped_at_creation: false,
        });

        let model_bind_group = device.create_bind_group(&wgpu::BindGroupDescriptor {
            label: Some("Model Bind Group"),
            layout: &model_bind_group_layout,
            entries: &[wgpu::BindGroupEntry {
                binding: 0,
                resource: model_buffer.as_entire_binding(),
            }],
        });

        // Material bind group layout
        let material_bind_group_layout =
            device.create_bind_group_layout(&wgpu::BindGroupLayoutDescriptor {
                label: Some("Material Bind Group Layout"),
                entries: &[
                    wgpu::BindGroupLayoutEntry {
                        binding: 0,
                        visibility: wgpu::ShaderStages::FRAGMENT,
                        ty: wgpu::BindingType::Buffer {
                            ty: wgpu::BufferBindingType::Uniform,
                            has_dynamic_offset: false,
                            min_binding_size: None,
                        },
                        count: None,
                    },
                    wgpu::BindGroupLayoutEntry {
                        binding: 1,
                        visibility: wgpu::ShaderStages::FRAGMENT,
                        ty: wgpu::BindingType::Texture {
                            sample_type: wgpu::TextureSampleType::Float { filterable: true },
                            view_dimension: wgpu::TextureViewDimension::D2,
                            multisampled: false,
                        },
                        count: None,
                    },
                    wgpu::BindGroupLayoutEntry {
                        binding: 2,
                        visibility: wgpu::ShaderStages::FRAGMENT,
                        ty: wgpu::BindingType::Sampler(wgpu::SamplerBindingType::Filtering),
                        count: None,
                    },
                ],
            });

        let material_buffer = device.create_buffer(&wgpu::BufferDescriptor {
            label: Some("Material Buffer"),
            size: mem::size_of::<MaterialUniforms>() as u64,
            usage: wgpu::BufferUsages::UNIFORM | wgpu::BufferUsages::COPY_DST,
            mapped_at_creation: false,
        });

        // White texture
        let white_texture = device.create_texture(&wgpu::TextureDescriptor {
            label: Some("White Texture 3D"),
            size: wgpu::Extent3d {
                width: 1,
                height: 1,
                depth_or_array_layers: 1,
            },
            mip_level_count: 1,
            sample_count: 1,
            dimension: wgpu::TextureDimension::D2,
            format: wgpu::TextureFormat::Rgba8UnormSrgb,
            usage: wgpu::TextureUsages::TEXTURE_BINDING | wgpu::TextureUsages::COPY_DST,
            view_formats: &[],
        });

        queue.write_texture(
            wgpu::ImageCopyTexture {
                texture: &white_texture,
                mip_level: 0,
                origin: wgpu::Origin3d::ZERO,
                aspect: wgpu::TextureAspect::All,
            },
            &[255u8, 255, 255, 255],
            wgpu::ImageDataLayout {
                offset: 0,
                bytes_per_row: Some(4),
                rows_per_image: Some(1),
            },
            wgpu::Extent3d {
                width: 1,
                height: 1,
                depth_or_array_layers: 1,
            },
        );

        let white_texture_view = white_texture.create_view(&wgpu::TextureViewDescriptor::default());

        let sampler = device.create_sampler(&wgpu::SamplerDescriptor {
            address_mode_u: wgpu::AddressMode::Repeat,
            address_mode_v: wgpu::AddressMode::Repeat,
            address_mode_w: wgpu::AddressMode::Repeat,
            mag_filter: wgpu::FilterMode::Linear,
            min_filter: wgpu::FilterMode::Linear,
            mipmap_filter: wgpu::FilterMode::Linear,
            ..Default::default()
        });

        let material_bind_group = device.create_bind_group(&wgpu::BindGroupDescriptor {
            label: Some("Material Bind Group"),
            layout: &material_bind_group_layout,
            entries: &[
                wgpu::BindGroupEntry {
                    binding: 0,
                    resource: material_buffer.as_entire_binding(),
                },
                wgpu::BindGroupEntry {
                    binding: 1,
                    resource: wgpu::BindingResource::TextureView(&white_texture_view),
                },
                wgpu::BindGroupEntry {
                    binding: 2,
                    resource: wgpu::BindingResource::Sampler(&sampler),
                },
            ],
        });

        // Pipeline layout
        let pipeline_layout = device.create_pipeline_layout(&wgpu::PipelineLayoutDescriptor {
            label: Some("3D Pipeline Layout"),
            bind_group_layouts: &[
                &camera_bind_group_layout,
                &model_bind_group_layout,
                &material_bind_group_layout,
            ],
            push_constant_ranges: &[],
        });

        // Render pipeline
        let pipeline = device.create_render_pipeline(&wgpu::RenderPipelineDescriptor {
            label: Some("3D Render Pipeline"),
            layout: Some(&pipeline_layout),
            vertex: wgpu::VertexState {
                module: &shader,
                entry_point: Some("vs_main"),
                buffers: &[Vertex3D::desc()],
                compilation_options: Default::default(),
            },
            fragment: Some(wgpu::FragmentState {
                module: &shader,
                entry_point: Some("fs_solid"),
                targets: &[Some(wgpu::ColorTargetState {
                    format,
                    blend: Some(wgpu::BlendState::ALPHA_BLENDING),
                    write_mask: wgpu::ColorWrites::ALL,
                })],
                compilation_options: Default::default(),
            }),
            primitive: wgpu::PrimitiveState {
                topology: wgpu::PrimitiveTopology::TriangleList,
                strip_index_format: None,
                front_face: wgpu::FrontFace::Ccw,
                cull_mode: Some(wgpu::Face::Back),
                polygon_mode: wgpu::PolygonMode::Fill,
                unclipped_depth: false,
                conservative: false,
            },
            depth_stencil: Some(wgpu::DepthStencilState {
                format: wgpu::TextureFormat::Depth32Float,
                depth_write_enabled: true,
                depth_compare: wgpu::CompareFunction::Less,
                stencil: wgpu::StencilState::default(),
                bias: wgpu::DepthBiasState::default(),
            }),
            multisample: wgpu::MultisampleState::default(),
            multiview: None,
            cache: None,
        });

        // Create built-in meshes
        let cube_mesh = Self::create_cube_mesh(device);
        let sphere_mesh = Self::create_sphere_mesh(device);
        let plane_mesh = Self::create_plane_mesh(device);

        Ok(Self {
            pipeline,
            camera_buffer,
            camera_bind_group,
            model_buffer,
            model_bind_group_layout,
            model_bind_group,
            material_buffer,
            material_bind_group_layout,
            material_bind_group,
            white_texture_view,
            sampler,
            cube_mesh,
            sphere_mesh,
            plane_mesh,
            view: Mat4::IDENTITY,
            projection: Mat4::IDENTITY,
            view_position: Vec3::ZERO,
            viewport_size: (1, 1),
            draw_queue: Vec::with_capacity(1000),
        })
    }

    fn create_cube_mesh(device: &wgpu::Device) -> GpuMesh {
        let vertices: &[Vertex3D] = &[
            // Front face
            Vertex3D {
                position: [-0.5, -0.5, 0.5],
                normal: [0.0, 0.0, 1.0],
                tex_coords: [0.0, 1.0],
            },
            Vertex3D {
                position: [0.5, -0.5, 0.5],
                normal: [0.0, 0.0, 1.0],
                tex_coords: [1.0, 1.0],
            },
            Vertex3D {
                position: [0.5, 0.5, 0.5],
                normal: [0.0, 0.0, 1.0],
                tex_coords: [1.0, 0.0],
            },
            Vertex3D {
                position: [-0.5, 0.5, 0.5],
                normal: [0.0, 0.0, 1.0],
                tex_coords: [0.0, 0.0],
            },
            // Back face
            Vertex3D {
                position: [0.5, -0.5, -0.5],
                normal: [0.0, 0.0, -1.0],
                tex_coords: [0.0, 1.0],
            },
            Vertex3D {
                position: [-0.5, -0.5, -0.5],
                normal: [0.0, 0.0, -1.0],
                tex_coords: [1.0, 1.0],
            },
            Vertex3D {
                position: [-0.5, 0.5, -0.5],
                normal: [0.0, 0.0, -1.0],
                tex_coords: [1.0, 0.0],
            },
            Vertex3D {
                position: [0.5, 0.5, -0.5],
                normal: [0.0, 0.0, -1.0],
                tex_coords: [0.0, 0.0],
            },
            // Top face
            Vertex3D {
                position: [-0.5, 0.5, 0.5],
                normal: [0.0, 1.0, 0.0],
                tex_coords: [0.0, 1.0],
            },
            Vertex3D {
                position: [0.5, 0.5, 0.5],
                normal: [0.0, 1.0, 0.0],
                tex_coords: [1.0, 1.0],
            },
            Vertex3D {
                position: [0.5, 0.5, -0.5],
                normal: [0.0, 1.0, 0.0],
                tex_coords: [1.0, 0.0],
            },
            Vertex3D {
                position: [-0.5, 0.5, -0.5],
                normal: [0.0, 1.0, 0.0],
                tex_coords: [0.0, 0.0],
            },
            // Bottom face
            Vertex3D {
                position: [-0.5, -0.5, -0.5],
                normal: [0.0, -1.0, 0.0],
                tex_coords: [0.0, 1.0],
            },
            Vertex3D {
                position: [0.5, -0.5, -0.5],
                normal: [0.0, -1.0, 0.0],
                tex_coords: [1.0, 1.0],
            },
            Vertex3D {
                position: [0.5, -0.5, 0.5],
                normal: [0.0, -1.0, 0.0],
                tex_coords: [1.0, 0.0],
            },
            Vertex3D {
                position: [-0.5, -0.5, 0.5],
                normal: [0.0, -1.0, 0.0],
                tex_coords: [0.0, 0.0],
            },
            // Right face
            Vertex3D {
                position: [0.5, -0.5, 0.5],
                normal: [1.0, 0.0, 0.0],
                tex_coords: [0.0, 1.0],
            },
            Vertex3D {
                position: [0.5, -0.5, -0.5],
                normal: [1.0, 0.0, 0.0],
                tex_coords: [1.0, 1.0],
            },
            Vertex3D {
                position: [0.5, 0.5, -0.5],
                normal: [1.0, 0.0, 0.0],
                tex_coords: [1.0, 0.0],
            },
            Vertex3D {
                position: [0.5, 0.5, 0.5],
                normal: [1.0, 0.0, 0.0],
                tex_coords: [0.0, 0.0],
            },
            // Left face
            Vertex3D {
                position: [-0.5, -0.5, -0.5],
                normal: [-1.0, 0.0, 0.0],
                tex_coords: [0.0, 1.0],
            },
            Vertex3D {
                position: [-0.5, -0.5, 0.5],
                normal: [-1.0, 0.0, 0.0],
                tex_coords: [1.0, 1.0],
            },
            Vertex3D {
                position: [-0.5, 0.5, 0.5],
                normal: [-1.0, 0.0, 0.0],
                tex_coords: [1.0, 0.0],
            },
            Vertex3D {
                position: [-0.5, 0.5, -0.5],
                normal: [-1.0, 0.0, 0.0],
                tex_coords: [0.0, 0.0],
            },
        ];

        let indices: &[u32] = &[
            0, 1, 2, 2, 3, 0, // front
            4, 5, 6, 6, 7, 4, // back
            8, 9, 10, 10, 11, 8, // top
            12, 13, 14, 14, 15, 12, // bottom
            16, 17, 18, 18, 19, 16, // right
            20, 21, 22, 22, 23, 20, // left
        ];

        let vertex_buffer = device.create_buffer_init(&wgpu::util::BufferInitDescriptor {
            label: Some("Cube Vertex Buffer"),
            contents: bytemuck::cast_slice(vertices),
            usage: wgpu::BufferUsages::VERTEX,
        });

        let index_buffer = device.create_buffer_init(&wgpu::util::BufferInitDescriptor {
            label: Some("Cube Index Buffer"),
            contents: bytemuck::cast_slice(indices),
            usage: wgpu::BufferUsages::INDEX,
        });

        GpuMesh {
            vertex_buffer,
            index_buffer,
            index_count: indices.len() as u32,
        }
    }

    fn create_sphere_mesh(device: &wgpu::Device) -> GpuMesh {
        let segments = 16u32;
        let rings = 16u32;

        let mut vertices = Vec::new();
        let mut indices = Vec::new();

        for ring in 0..=rings {
            let phi = std::f32::consts::PI * ring as f32 / rings as f32;
            for segment in 0..=segments {
                let theta = std::f32::consts::TAU * segment as f32 / segments as f32;

                let x = phi.sin() * theta.cos();
                let y = phi.cos();
                let z = phi.sin() * theta.sin();

                vertices.push(Vertex3D {
                    position: [x * 0.5, y * 0.5, z * 0.5],
                    normal: [x, y, z],
                    tex_coords: [segment as f32 / segments as f32, ring as f32 / rings as f32],
                });
            }
        }

        for ring in 0..rings {
            for segment in 0..segments {
                let current = ring * (segments + 1) + segment;
                let next = current + segments + 1;

                indices.push(current);
                indices.push(next);
                indices.push(current + 1);

                indices.push(current + 1);
                indices.push(next);
                indices.push(next + 1);
            }
        }

        let vertex_buffer = device.create_buffer_init(&wgpu::util::BufferInitDescriptor {
            label: Some("Sphere Vertex Buffer"),
            contents: bytemuck::cast_slice(&vertices),
            usage: wgpu::BufferUsages::VERTEX,
        });

        let index_buffer = device.create_buffer_init(&wgpu::util::BufferInitDescriptor {
            label: Some("Sphere Index Buffer"),
            contents: bytemuck::cast_slice(&indices),
            usage: wgpu::BufferUsages::INDEX,
        });

        GpuMesh {
            vertex_buffer,
            index_buffer,
            index_count: indices.len() as u32,
        }
    }

    fn create_plane_mesh(device: &wgpu::Device) -> GpuMesh {
        let vertices: &[Vertex3D] = &[
            Vertex3D {
                position: [-5.0, 0.0, -5.0],
                normal: [0.0, 1.0, 0.0],
                tex_coords: [0.0, 0.0],
            },
            Vertex3D {
                position: [5.0, 0.0, -5.0],
                normal: [0.0, 1.0, 0.0],
                tex_coords: [1.0, 0.0],
            },
            Vertex3D {
                position: [5.0, 0.0, 5.0],
                normal: [0.0, 1.0, 0.0],
                tex_coords: [1.0, 1.0],
            },
            Vertex3D {
                position: [-5.0, 0.0, 5.0],
                normal: [0.0, 1.0, 0.0],
                tex_coords: [0.0, 1.0],
            },
        ];

        let indices: &[u32] = &[0, 1, 2, 2, 3, 0];

        let vertex_buffer = device.create_buffer_init(&wgpu::util::BufferInitDescriptor {
            label: Some("Plane Vertex Buffer"),
            contents: bytemuck::cast_slice(vertices),
            usage: wgpu::BufferUsages::VERTEX,
        });

        let index_buffer = device.create_buffer_init(&wgpu::util::BufferInitDescriptor {
            label: Some("Plane Index Buffer"),
            contents: bytemuck::cast_slice(indices),
            usage: wgpu::BufferUsages::INDEX,
        });

        GpuMesh {
            vertex_buffer,
            index_buffer,
            index_count: indices.len() as u32,
        }
    }

    /// Resize the renderer.
    pub fn resize(&mut self, _device: &wgpu::Device, width: u32, height: u32) {
        self.viewport_size = (width, height);
    }

    /// Check if the draw queue is empty.
    pub fn is_draw_queue_empty(&self) -> bool {
        self.draw_queue.is_empty()
    }

    /// Set the camera matrices.
    pub fn set_camera(&mut self, view: Mat4, projection: Mat4) {
        self.view = view;
        self.projection = projection;
        // Extract camera position from view matrix
        let inv_view = view.inverse();
        self.view_position = Vec3::new(inv_view.w_axis.x, inv_view.w_axis.y, inv_view.w_axis.z);
    }

    /// Draw a cube.
    pub fn draw_cube(&mut self, transform: Mat4, color: Vec4) {
        self.draw_queue.push(DrawCommand3D {
            mesh_index: 0, // cube
            transform,
            color,
            metallic: 0.0,
            roughness: 0.5,
        });
    }

    /// Draw a sphere.
    pub fn draw_sphere(&mut self, transform: Mat4, color: Vec4) {
        self.draw_queue.push(DrawCommand3D {
            mesh_index: 1, // sphere
            transform,
            color,
            metallic: 0.0,
            roughness: 0.5,
        });
    }

    /// Draw a plane.
    pub fn draw_plane(&mut self, transform: Mat4, color: Vec4) {
        self.draw_queue.push(DrawCommand3D {
            mesh_index: 2, // plane
            transform,
            color,
            metallic: 0.0,
            roughness: 0.8,
        });
    }

    /// Queue a mesh draw (legacy API).
    pub fn draw_mesh(&mut self, _mesh_id: u32, transform: Mat4, _material_id: Option<u32>) {
        self.draw_cube(transform, Vec4::new(0.8, 0.8, 0.8, 1.0));
    }

    /// Render all queued draw commands.
    pub fn render<'a>(
        &'a mut self,
        _device: &wgpu::Device,
        queue: &wgpu::Queue,
        render_pass: &mut wgpu::RenderPass<'a>,
    ) {
        if self.draw_queue.is_empty() {
            return;
        }

        // Update camera uniforms
        let view_proj = self.projection * self.view;
        let camera_uniforms = CameraUniforms {
            view_proj: view_proj.to_cols_array_2d(),
            view_pos: self.view_position.to_array(),
            _padding: 0.0,
        };
        queue.write_buffer(
            &self.camera_buffer,
            0,
            bytemuck::cast_slice(&[camera_uniforms]),
        );

        render_pass.set_pipeline(&self.pipeline);
        render_pass.set_bind_group(0, &self.camera_bind_group, &[]);

        // Draw each command
        for cmd in self.draw_queue.drain(..) {
            // Update model uniforms
            let normal_matrix = cmd.transform.inverse().transpose();
            let model_uniforms = ModelUniforms {
                model: cmd.transform.to_cols_array_2d(),
                normal_matrix: normal_matrix.to_cols_array_2d(),
            };
            queue.write_buffer(
                &self.model_buffer,
                0,
                bytemuck::cast_slice(&[model_uniforms]),
            );

            // Update material uniforms
            let material_uniforms = MaterialUniforms {
                base_color: cmd.color.to_array(),
                metallic: cmd.metallic,
                roughness: cmd.roughness,
                _padding: [0.0; 2],
            };
            queue.write_buffer(
                &self.material_buffer,
                0,
                bytemuck::cast_slice(&[material_uniforms]),
            );

            render_pass.set_bind_group(1, &self.model_bind_group, &[]);
            render_pass.set_bind_group(2, &self.material_bind_group, &[]);

            // Select mesh
            let mesh = match cmd.mesh_index {
                0 => &self.cube_mesh,
                1 => &self.sphere_mesh,
                2 => &self.plane_mesh,
                _ => &self.cube_mesh,
            };

            render_pass.set_vertex_buffer(0, mesh.vertex_buffer.slice(..));
            render_pass.set_index_buffer(mesh.index_buffer.slice(..), wgpu::IndexFormat::Uint32);
            render_pass.draw_indexed(0..mesh.index_count, 0, 0..1);
        }
    }
}

/// Render pass abstraction.
pub struct RenderPass<'a> {
    /// The underlying wgpu render pass.
    pass: wgpu::RenderPass<'a>,
}

impl<'a> RenderPass<'a> {
    /// Create a new render pass wrapper.
    pub fn new(pass: wgpu::RenderPass<'a>) -> Self {
        Self { pass }
    }

    /// Get the inner wgpu render pass.
    pub fn inner(&mut self) -> &mut wgpu::RenderPass<'a> {
        &mut self.pass
    }
}
