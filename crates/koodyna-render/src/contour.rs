//! Contour rendering for scalar visualization.

use crate::colormap::{ColorMap, ColorMapType, ContourSettings, ContourType};
use crate::error::RenderResult;
use crate::gpu::GpuContext;
use crate::types::{CameraUniform, LightUniform};
use bytemuck::{Pod, Zeroable};
use glam::Vec3;

/// Vertex with scalar value for contour rendering.
#[repr(C)]
#[derive(Copy, Clone, Debug, Pod, Zeroable)]
pub struct ContourVertex {
    pub position: [f32; 3],
    pub normal: [f32; 3],
    pub scalar: f32,
    _padding: f32, // Align to 32 bytes
}

impl ContourVertex {
    pub fn new(position: Vec3, normal: Vec3, scalar: f32) -> Self {
        Self {
            position: position.to_array(),
            normal: normal.to_array(),
            scalar,
            _padding: 0.0,
        }
    }

    /// Vertex buffer layout for wgpu.
    pub fn buffer_layout() -> wgpu::VertexBufferLayout<'static> {
        wgpu::VertexBufferLayout {
            array_stride: std::mem::size_of::<ContourVertex>() as wgpu::BufferAddress,
            step_mode: wgpu::VertexStepMode::Vertex,
            attributes: &[
                // Position
                wgpu::VertexAttribute {
                    offset: 0,
                    shader_location: 0,
                    format: wgpu::VertexFormat::Float32x3,
                },
                // Normal
                wgpu::VertexAttribute {
                    offset: std::mem::size_of::<[f32; 3]>() as wgpu::BufferAddress,
                    shader_location: 1,
                    format: wgpu::VertexFormat::Float32x3,
                },
                // Scalar
                wgpu::VertexAttribute {
                    offset: std::mem::size_of::<[f32; 6]>() as wgpu::BufferAddress,
                    shader_location: 2,
                    format: wgpu::VertexFormat::Float32,
                },
            ],
        }
    }
}

/// Contour uniform data sent to GPU.
#[repr(C)]
#[derive(Copy, Clone, Debug, Pod, Zeroable)]
pub struct ContourUniform {
    pub min_value: f32,
    pub max_value: f32,
    pub num_levels: u32,
    pub flags: u32, // bit 0: reversed, bit 1: show_lighting
}

impl ContourUniform {
    pub fn new() -> Self {
        Self {
            min_value: 0.0,
            max_value: 1.0,
            num_levels: 0,
            flags: 2, // show_lighting by default
        }
    }

    pub fn from_settings(settings: &ContourSettings) -> Self {
        let mut flags = 0u32;
        if settings.color_map.reversed {
            flags |= 1;
        }
        flags |= 2; // Always show lighting for now

        Self {
            min_value: settings.color_map.min_value,
            max_value: settings.color_map.max_value,
            num_levels: settings.color_map.num_levels,
            flags,
        }
    }
}

impl Default for ContourUniform {
    fn default() -> Self {
        Self::new()
    }
}

/// Contour pipeline for rendering scalar fields.
pub struct ContourPipeline {
    /// The render pipeline with lighting
    pub pipeline: wgpu::RenderPipeline,
    /// Pipeline without lighting (flat)
    pub flat_pipeline: wgpu::RenderPipeline,
    /// Pipeline with isolines
    pub isoline_pipeline: wgpu::RenderPipeline,
    /// Bind group layout
    pub bind_group_layout: wgpu::BindGroupLayout,
    /// Camera uniform buffer
    pub camera_buffer: wgpu::Buffer,
    /// Light uniform buffer
    pub light_buffer: wgpu::Buffer,
    /// Contour uniform buffer
    pub contour_buffer: wgpu::Buffer,
    /// Color map texture
    pub color_map_texture: wgpu::Texture,
    /// Color map texture view
    pub color_map_view: wgpu::TextureView,
    /// Color map sampler
    pub color_map_sampler: wgpu::Sampler,
    /// Bind group
    pub bind_group: wgpu::BindGroup,
}

impl ContourPipeline {
    /// Create a new contour pipeline.
    pub fn new(gpu: &GpuContext, surface_format: wgpu::TextureFormat) -> RenderResult<Self> {
        // Load shader
        let shader = gpu
            .device
            .create_shader_module(wgpu::ShaderModuleDescriptor {
                label: Some("Contour Shader"),
                source: wgpu::ShaderSource::Wgsl(include_str!("shaders/contour.wgsl").into()),
            });

        // Create bind group layout
        let bind_group_layout =
            gpu.device
                .create_bind_group_layout(&wgpu::BindGroupLayoutDescriptor {
                    label: Some("Contour Bind Group Layout"),
                    entries: &[
                        // Camera uniform
                        wgpu::BindGroupLayoutEntry {
                            binding: 0,
                            visibility: wgpu::ShaderStages::VERTEX | wgpu::ShaderStages::FRAGMENT,
                            ty: wgpu::BindingType::Buffer {
                                ty: wgpu::BufferBindingType::Uniform,
                                has_dynamic_offset: false,
                                min_binding_size: None,
                            },
                            count: None,
                        },
                        // Light uniform
                        wgpu::BindGroupLayoutEntry {
                            binding: 1,
                            visibility: wgpu::ShaderStages::FRAGMENT,
                            ty: wgpu::BindingType::Buffer {
                                ty: wgpu::BufferBindingType::Uniform,
                                has_dynamic_offset: false,
                                min_binding_size: None,
                            },
                            count: None,
                        },
                        // Contour uniform
                        wgpu::BindGroupLayoutEntry {
                            binding: 2,
                            visibility: wgpu::ShaderStages::FRAGMENT,
                            ty: wgpu::BindingType::Buffer {
                                ty: wgpu::BufferBindingType::Uniform,
                                has_dynamic_offset: false,
                                min_binding_size: None,
                            },
                            count: None,
                        },
                        // Color map texture
                        wgpu::BindGroupLayoutEntry {
                            binding: 3,
                            visibility: wgpu::ShaderStages::FRAGMENT,
                            ty: wgpu::BindingType::Texture {
                                sample_type: wgpu::TextureSampleType::Float { filterable: true },
                                view_dimension: wgpu::TextureViewDimension::D1,
                                multisampled: false,
                            },
                            count: None,
                        },
                        // Color map sampler
                        wgpu::BindGroupLayoutEntry {
                            binding: 4,
                            visibility: wgpu::ShaderStages::FRAGMENT,
                            ty: wgpu::BindingType::Sampler(wgpu::SamplerBindingType::Filtering),
                            count: None,
                        },
                    ],
                });

        // Create pipeline layout
        let pipeline_layout =
            gpu.device
                .create_pipeline_layout(&wgpu::PipelineLayoutDescriptor {
                    label: Some("Contour Pipeline Layout"),
                    bind_group_layouts: &[&bind_group_layout],
                    push_constant_ranges: &[],
                });

        // Create pipelines
        let pipeline = Self::create_pipeline(
            &gpu.device,
            &pipeline_layout,
            &shader,
            surface_format,
            "fs_main",
        );

        let flat_pipeline = Self::create_pipeline(
            &gpu.device,
            &pipeline_layout,
            &shader,
            surface_format,
            "fs_flat",
        );

        let isoline_pipeline = Self::create_pipeline(
            &gpu.device,
            &pipeline_layout,
            &shader,
            surface_format,
            "fs_isolines",
        );

        // Create uniform buffers
        let camera_uniform = CameraUniform::new();
        let camera_buffer = gpu.create_uniform_buffer("Contour Camera Uniform", &camera_uniform);

        let light_uniform = LightUniform::new();
        let light_buffer = gpu.create_uniform_buffer("Contour Light Uniform", &light_uniform);

        let contour_uniform = ContourUniform::new();
        let contour_buffer = gpu.create_uniform_buffer("Contour Uniform", &contour_uniform);

        // Create default color map texture
        let color_map = ColorMap::new(ColorMapType::Rainbow);
        let texture_data = color_map.generate_texture_data(256);

        let color_map_texture = gpu.device.create_texture(&wgpu::TextureDescriptor {
            label: Some("Color Map Texture"),
            size: wgpu::Extent3d {
                width: 256,
                height: 1,
                depth_or_array_layers: 1,
            },
            mip_level_count: 1,
            sample_count: 1,
            dimension: wgpu::TextureDimension::D1,
            format: wgpu::TextureFormat::Rgba8UnormSrgb,
            usage: wgpu::TextureUsages::TEXTURE_BINDING | wgpu::TextureUsages::COPY_DST,
            view_formats: &[],
        });

        gpu.queue.write_texture(
            wgpu::ImageCopyTexture {
                texture: &color_map_texture,
                mip_level: 0,
                origin: wgpu::Origin3d::ZERO,
                aspect: wgpu::TextureAspect::All,
            },
            &texture_data,
            wgpu::ImageDataLayout {
                offset: 0,
                bytes_per_row: Some(256 * 4),
                rows_per_image: Some(1),
            },
            wgpu::Extent3d {
                width: 256,
                height: 1,
                depth_or_array_layers: 1,
            },
        );

        let color_map_view = color_map_texture.create_view(&wgpu::TextureViewDescriptor::default());

        let color_map_sampler = gpu.device.create_sampler(&wgpu::SamplerDescriptor {
            label: Some("Color Map Sampler"),
            address_mode_u: wgpu::AddressMode::ClampToEdge,
            address_mode_v: wgpu::AddressMode::ClampToEdge,
            address_mode_w: wgpu::AddressMode::ClampToEdge,
            mag_filter: wgpu::FilterMode::Linear,
            min_filter: wgpu::FilterMode::Linear,
            ..Default::default()
        });

        // Create bind group
        let bind_group = gpu.device.create_bind_group(&wgpu::BindGroupDescriptor {
            label: Some("Contour Bind Group"),
            layout: &bind_group_layout,
            entries: &[
                wgpu::BindGroupEntry {
                    binding: 0,
                    resource: camera_buffer.as_entire_binding(),
                },
                wgpu::BindGroupEntry {
                    binding: 1,
                    resource: light_buffer.as_entire_binding(),
                },
                wgpu::BindGroupEntry {
                    binding: 2,
                    resource: contour_buffer.as_entire_binding(),
                },
                wgpu::BindGroupEntry {
                    binding: 3,
                    resource: wgpu::BindingResource::TextureView(&color_map_view),
                },
                wgpu::BindGroupEntry {
                    binding: 4,
                    resource: wgpu::BindingResource::Sampler(&color_map_sampler),
                },
            ],
        });

        Ok(Self {
            pipeline,
            flat_pipeline,
            isoline_pipeline,
            bind_group_layout,
            camera_buffer,
            light_buffer,
            contour_buffer,
            color_map_texture,
            color_map_view,
            color_map_sampler,
            bind_group,
        })
    }

    fn create_pipeline(
        device: &wgpu::Device,
        layout: &wgpu::PipelineLayout,
        shader: &wgpu::ShaderModule,
        format: wgpu::TextureFormat,
        fragment_entry: &str,
    ) -> wgpu::RenderPipeline {
        device.create_render_pipeline(&wgpu::RenderPipelineDescriptor {
            label: Some("Contour Render Pipeline"),
            layout: Some(layout),
            vertex: wgpu::VertexState {
                module: shader,
                entry_point: Some("vs_main"),
                buffers: &[ContourVertex::buffer_layout()],
                compilation_options: wgpu::PipelineCompilationOptions::default(),
            },
            fragment: Some(wgpu::FragmentState {
                module: shader,
                entry_point: Some(fragment_entry),
                targets: &[Some(wgpu::ColorTargetState {
                    format,
                    blend: Some(wgpu::BlendState::ALPHA_BLENDING),
                    write_mask: wgpu::ColorWrites::ALL,
                })],
                compilation_options: wgpu::PipelineCompilationOptions::default(),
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
            multisample: wgpu::MultisampleState {
                count: 1,
                mask: !0,
                alpha_to_coverage_enabled: false,
            },
            multiview: None,
            cache: None,
        })
    }

    /// Update camera uniform.
    pub fn update_camera(&self, gpu: &GpuContext, camera: &CameraUniform) {
        gpu.update_buffer(&self.camera_buffer, camera);
    }

    /// Update light uniform.
    pub fn update_light(&self, gpu: &GpuContext, light: &LightUniform) {
        gpu.update_buffer(&self.light_buffer, light);
    }

    /// Update contour settings.
    pub fn update_contour(&self, gpu: &GpuContext, settings: &ContourSettings) {
        let uniform = ContourUniform::from_settings(settings);
        gpu.update_buffer(&self.contour_buffer, &uniform);
    }

    /// Update color map texture.
    pub fn update_color_map(&self, gpu: &GpuContext, color_map: &ColorMap) {
        let texture_data = color_map.generate_texture_data(256);

        gpu.queue.write_texture(
            wgpu::ImageCopyTexture {
                texture: &self.color_map_texture,
                mip_level: 0,
                origin: wgpu::Origin3d::ZERO,
                aspect: wgpu::TextureAspect::All,
            },
            &texture_data,
            wgpu::ImageDataLayout {
                offset: 0,
                bytes_per_row: Some(256 * 4),
                rows_per_image: Some(1),
            },
            wgpu::Extent3d {
                width: 256,
                height: 1,
                depth_or_array_layers: 1,
            },
        );
    }
}

/// GPU mesh with contour data.
pub struct ContourMesh {
    /// Vertex buffer
    pub vertex_buffer: wgpu::Buffer,
    /// Index buffer
    pub index_buffer: wgpu::Buffer,
    /// Number of indices
    pub index_count: u32,
}

impl ContourMesh {
    /// Create a new contour mesh.
    pub fn new(gpu: &GpuContext, vertices: &[ContourVertex], indices: &[u32], label: &str) -> Self {
        let vertex_buffer = gpu.create_buffer(
            &format!("{} Contour Vertex Buffer", label),
            bytemuck::cast_slice(vertices),
            wgpu::BufferUsages::VERTEX,
        );

        let index_buffer = gpu.create_buffer(
            &format!("{} Contour Index Buffer", label),
            bytemuck::cast_slice(indices),
            wgpu::BufferUsages::INDEX,
        );

        Self {
            vertex_buffer,
            index_buffer,
            index_count: indices.len() as u32,
        }
    }

    /// Draw this mesh.
    pub fn draw<'a>(&'a self, render_pass: &mut wgpu::RenderPass<'a>) {
        render_pass.set_vertex_buffer(0, self.vertex_buffer.slice(..));
        render_pass.set_index_buffer(self.index_buffer.slice(..), wgpu::IndexFormat::Uint32);
        render_pass.draw_indexed(0..self.index_count, 0, 0..1);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_contour_vertex_size() {
        // Position (12) + Normal (12) + Scalar (4) + Padding (4) = 32 bytes
        assert_eq!(std::mem::size_of::<ContourVertex>(), 32);
    }

    #[test]
    fn test_contour_uniform_size() {
        // min_value (4) + max_value (4) + num_levels (4) + flags (4) = 16 bytes
        assert_eq!(std::mem::size_of::<ContourUniform>(), 16);
    }

    #[test]
    fn test_contour_uniform_flags() {
        let mut settings = ContourSettings::default();
        settings.color_map.reversed = true;

        let uniform = ContourUniform::from_settings(&settings);

        // Should have reversed flag set
        assert_eq!(uniform.flags & 1, 1);
        // Should have lighting flag set
        assert_eq!(uniform.flags & 2, 2);
    }
}
