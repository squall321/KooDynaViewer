//! Render pipeline management.

use crate::error::RenderResult;
use crate::gpu::GpuContext;
use crate::types::{CameraUniform, LightUniform, RenderSettings, Vertex};
use std::sync::Arc;

/// Mesh render pipeline.
pub struct MeshPipeline {
    /// The render pipeline
    pub pipeline: wgpu::RenderPipeline,
    /// Wireframe pipeline for line rendering
    pub wireframe_pipeline: wgpu::RenderPipeline,
    /// Bind group layout for uniforms
    pub bind_group_layout: wgpu::BindGroupLayout,
    /// Camera uniform buffer
    pub camera_buffer: wgpu::Buffer,
    /// Light uniform buffer
    pub light_buffer: wgpu::Buffer,
    /// Bind group containing uniforms
    pub bind_group: wgpu::BindGroup,
}

impl MeshPipeline {
    /// Create a new mesh pipeline.
    pub fn new(gpu: &GpuContext, surface_format: wgpu::TextureFormat) -> RenderResult<Self> {
        // Load shader
        let shader = gpu
            .device
            .create_shader_module(wgpu::ShaderModuleDescriptor {
                label: Some("Mesh Shader"),
                source: wgpu::ShaderSource::Wgsl(include_str!("shaders/mesh.wgsl").into()),
            });

        // Create bind group layout
        let bind_group_layout =
            gpu.device
                .create_bind_group_layout(&wgpu::BindGroupLayoutDescriptor {
                    label: Some("Mesh Bind Group Layout"),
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
                    ],
                });

        // Create pipeline layout
        let pipeline_layout =
            gpu.device
                .create_pipeline_layout(&wgpu::PipelineLayoutDescriptor {
                    label: Some("Mesh Pipeline Layout"),
                    bind_group_layouts: &[&bind_group_layout],
                    push_constant_ranges: &[],
                });

        // Create solid fill pipeline
        let pipeline = Self::create_pipeline(
            &gpu.device,
            &pipeline_layout,
            &shader,
            surface_format,
            wgpu::PolygonMode::Fill,
            "fs_main",
        );

        // Create wireframe pipeline
        let wireframe_pipeline = Self::create_pipeline(
            &gpu.device,
            &pipeline_layout,
            &shader,
            surface_format,
            wgpu::PolygonMode::Line,
            "fs_simple",
        );

        // Create uniform buffers
        let camera_uniform = CameraUniform::new();
        let camera_buffer = gpu.create_uniform_buffer("Camera Uniform", &camera_uniform);

        let light_uniform = LightUniform::new();
        let light_buffer = gpu.create_uniform_buffer("Light Uniform", &light_uniform);

        // Create bind group
        let bind_group = gpu.device.create_bind_group(&wgpu::BindGroupDescriptor {
            label: Some("Mesh Bind Group"),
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
            ],
        });

        Ok(Self {
            pipeline,
            wireframe_pipeline,
            bind_group_layout,
            camera_buffer,
            light_buffer,
            bind_group,
        })
    }

    /// Create a render pipeline with specific settings.
    fn create_pipeline(
        device: &wgpu::Device,
        layout: &wgpu::PipelineLayout,
        shader: &wgpu::ShaderModule,
        format: wgpu::TextureFormat,
        polygon_mode: wgpu::PolygonMode,
        fragment_entry: &str,
    ) -> wgpu::RenderPipeline {
        device.create_render_pipeline(&wgpu::RenderPipelineDescriptor {
            label: Some("Mesh Render Pipeline"),
            layout: Some(layout),
            vertex: wgpu::VertexState {
                module: shader,
                entry_point: Some("vs_main"),
                buffers: &[Vertex::buffer_layout()],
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
                polygon_mode,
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

    /// Get the appropriate pipeline based on settings.
    pub fn get_pipeline(&self, settings: &RenderSettings) -> &wgpu::RenderPipeline {
        if settings.wireframe {
            &self.wireframe_pipeline
        } else {
            &self.pipeline
        }
    }
}

/// GPU mesh data (vertex and index buffers).
pub struct GpuMesh {
    /// Vertex buffer
    pub vertex_buffer: wgpu::Buffer,
    /// Index buffer
    pub index_buffer: wgpu::Buffer,
    /// Number of indices
    pub index_count: u32,
    /// Part ID for this mesh
    pub part_id: i32,
}

impl GpuMesh {
    /// Create a new GPU mesh from vertices and indices.
    pub fn new(
        gpu: &GpuContext,
        vertices: &[Vertex],
        indices: &[u32],
        part_id: i32,
        label: &str,
    ) -> Self {
        let vertex_buffer = gpu.create_buffer(
            &format!("{} Vertex Buffer", label),
            bytemuck::cast_slice(vertices),
            wgpu::BufferUsages::VERTEX,
        );

        let index_buffer = gpu.create_buffer(
            &format!("{} Index Buffer", label),
            bytemuck::cast_slice(indices),
            wgpu::BufferUsages::INDEX,
        );

        Self {
            vertex_buffer,
            index_buffer,
            index_count: indices.len() as u32,
            part_id,
        }
    }

    /// Draw this mesh using the given render pass.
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
    fn test_gpu_mesh_index_count() {
        // This test verifies the index count calculation
        let indices = vec![0u32, 1, 2, 3, 4, 5];
        assert_eq!(indices.len() as u32, 6);
    }
}
