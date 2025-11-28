//! Graphics resources (textures, meshes, materials, shaders).

use wgpu;
use glam::Vec4;
use image::GenericImageView;

/// Texture resource.
pub struct Texture {
    /// The underlying wgpu texture.
    texture: wgpu::Texture,
    
    /// Texture view.
    view: wgpu::TextureView,
    
    /// Sampler for the texture.
    sampler: wgpu::Sampler,
    
    /// Texture dimensions.
    size: (u32, u32),
    
    /// Texture format.
    format: TextureFormat,
}

impl Texture {
    /// Create a new texture from raw bytes.
    pub fn from_bytes(
        device: &wgpu::Device,
        queue: &wgpu::Queue,
        bytes: &[u8],
        label: &str,
    ) -> Result<Self, image::ImageError> {
        let img = image::load_from_memory(bytes)?;
        Self::from_image(device, queue, &img, label)
    }

    /// Create a new texture from an image.
    pub fn from_image(
        device: &wgpu::Device,
        queue: &wgpu::Queue,
        img: &image::DynamicImage,
        label: &str,
    ) -> Result<Self, image::ImageError> {
        let rgba = img.to_rgba8();
        let dimensions = img.dimensions();

        let size = wgpu::Extent3d {
            width: dimensions.0,
            height: dimensions.1,
            depth_or_array_layers: 1,
        };

        let texture = device.create_texture(&wgpu::TextureDescriptor {
            label: Some(label),
            size,
            mip_level_count: 1,
            sample_count: 1,
            dimension: wgpu::TextureDimension::D2,
            format: wgpu::TextureFormat::Rgba8UnormSrgb,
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
            &rgba,
            wgpu::ImageDataLayout {
                offset: 0,
                bytes_per_row: Some(4 * dimensions.0),
                rows_per_image: Some(dimensions.1),
            },
            size,
        );

        let view = texture.create_view(&wgpu::TextureViewDescriptor::default());
        
        let sampler = device.create_sampler(&wgpu::SamplerDescriptor {
            address_mode_u: wgpu::AddressMode::ClampToEdge,
            address_mode_v: wgpu::AddressMode::ClampToEdge,
            address_mode_w: wgpu::AddressMode::ClampToEdge,
            mag_filter: wgpu::FilterMode::Linear,
            min_filter: wgpu::FilterMode::Linear,
            mipmap_filter: wgpu::FilterMode::Linear,
            ..Default::default()
        });

        Ok(Self {
            texture,
            view,
            sampler,
            size: dimensions,
            format: TextureFormat::Rgba8Srgb,
        })
    }

    /// Get the texture view.
    pub fn view(&self) -> &wgpu::TextureView {
        &self.view
    }

    /// Get the sampler.
    pub fn sampler(&self) -> &wgpu::Sampler {
        &self.sampler
    }

    /// Get the texture size.
    pub fn size(&self) -> (u32, u32) {
        self.size
    }

    /// Get the texture format.
    pub fn format(&self) -> TextureFormat {
        self.format
    }
}

/// Texture format.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum TextureFormat {
    /// RGBA 8-bit sRGB.
    Rgba8Srgb,
    /// RGBA 8-bit linear.
    Rgba8Linear,
    /// RGB 8-bit sRGB (no alpha).
    Rgb8Srgb,
    /// Depth 32-bit float.
    Depth32Float,
    /// Depth 24-bit with 8-bit stencil.
    Depth24Stencil8,
}

/// Mesh resource.
pub struct Mesh {
    /// Vertex buffer.
    vertex_buffer: wgpu::Buffer,
    
    /// Index buffer.
    index_buffer: wgpu::Buffer,
    
    /// Number of indices.
    index_count: u32,
    
    /// Number of vertices.
    vertex_count: u32,
}

impl Mesh {
    /// Create a new mesh.
    pub fn new(
        device: &wgpu::Device,
        vertices: &[u8],
        indices: &[u32],
        label: &str,
    ) -> Self {
        use wgpu::util::DeviceExt;

        let vertex_buffer = device.create_buffer_init(&wgpu::util::BufferInitDescriptor {
            label: Some(&format!("{} Vertex Buffer", label)),
            contents: vertices,
            usage: wgpu::BufferUsages::VERTEX,
        });

        let index_buffer = device.create_buffer_init(&wgpu::util::BufferInitDescriptor {
            label: Some(&format!("{} Index Buffer", label)),
            contents: bytemuck::cast_slice(indices),
            usage: wgpu::BufferUsages::INDEX,
        });

        Self {
            vertex_buffer,
            index_buffer,
            index_count: indices.len() as u32,
            vertex_count: (vertices.len() / std::mem::size_of::<super::renderer::Vertex3D>()) as u32,
        }
    }

    /// Get the vertex buffer.
    pub fn vertex_buffer(&self) -> &wgpu::Buffer {
        &self.vertex_buffer
    }

    /// Get the index buffer.
    pub fn index_buffer(&self) -> &wgpu::Buffer {
        &self.index_buffer
    }

    /// Get the index count.
    pub fn index_count(&self) -> u32 {
        self.index_count
    }

    /// Get the vertex count.
    pub fn vertex_count(&self) -> u32 {
        self.vertex_count
    }
}

/// Material properties.
#[derive(Debug, Clone)]
pub struct Material {
    /// Base color.
    pub base_color: Vec4,
    
    /// Metallic factor (0.0 - 1.0).
    pub metallic: f32,
    
    /// Roughness factor (0.0 - 1.0).
    pub roughness: f32,
    
    /// Emissive color.
    pub emissive: Vec4,
    
    /// Albedo texture ID.
    pub albedo_texture: Option<u32>,
    
    /// Normal map texture ID.
    pub normal_texture: Option<u32>,
    
    /// Metallic-roughness texture ID.
    pub metallic_roughness_texture: Option<u32>,
}

impl Default for Material {
    fn default() -> Self {
        Self {
            base_color: Vec4::new(1.0, 1.0, 1.0, 1.0),
            metallic: 0.0,
            roughness: 0.5,
            emissive: Vec4::ZERO,
            albedo_texture: None,
            normal_texture: None,
            metallic_roughness_texture: None,
        }
    }
}

/// Shader resource.
pub struct Shader {
    /// The wgpu shader module.
    module: wgpu::ShaderModule,
}

impl Shader {
    /// Create a new shader from WGSL source.
    pub fn from_wgsl(device: &wgpu::Device, source: &str, label: &str) -> Self {
        let module = device.create_shader_module(wgpu::ShaderModuleDescriptor {
            label: Some(label),
            source: wgpu::ShaderSource::Wgsl(source.into()),
        });

        Self { module }
    }

    /// Get the shader module.
    pub fn module(&self) -> &wgpu::ShaderModule {
        &self.module
    }
}

