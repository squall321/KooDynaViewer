//! Mesh renderer for converting parsed mesh data to GPU buffers.

use crate::camera::Camera;
use crate::error::RenderResult;
use crate::gpu::{GpuContext, RenderSurface};
use crate::pipeline::{GpuMesh, MeshPipeline};
use crate::types::{CameraUniform, LightUniform, RenderSettings, Vertex};
use glam::{Vec3, Vec4};
use koodyna_core::mesh::{Element, ElementType, Mesh};
use std::collections::HashMap;

/// Colors for different parts (cycling palette).
const PART_COLORS: &[[f32; 4]] = &[
    [0.8, 0.2, 0.2, 1.0], // Red
    [0.2, 0.8, 0.2, 1.0], // Green
    [0.2, 0.2, 0.8, 1.0], // Blue
    [0.8, 0.8, 0.2, 1.0], // Yellow
    [0.8, 0.2, 0.8, 1.0], // Magenta
    [0.2, 0.8, 0.8, 1.0], // Cyan
    [0.9, 0.5, 0.2, 1.0], // Orange
    [0.5, 0.2, 0.9, 1.0], // Purple
    [0.2, 0.9, 0.5, 1.0], // Teal
    [0.9, 0.2, 0.5, 1.0], // Pink
];

/// Mesh renderer that converts parsed mesh data to renderable GPU meshes.
pub struct MeshRenderer {
    /// Pipeline for rendering
    pipeline: MeshPipeline,
    /// GPU meshes by part ID
    meshes: Vec<GpuMesh>,
    /// Camera uniform data
    camera_uniform: CameraUniform,
    /// Light uniform data
    light_uniform: LightUniform,
    /// Render settings
    settings: RenderSettings,
    /// Bounding box (min, max)
    bounds: Option<(Vec3, Vec3)>,
}

impl MeshRenderer {
    /// Create a new mesh renderer.
    pub fn new(gpu: &GpuContext, surface_format: wgpu::TextureFormat) -> RenderResult<Self> {
        let pipeline = MeshPipeline::new(gpu, surface_format)?;

        Ok(Self {
            pipeline,
            meshes: Vec::new(),
            camera_uniform: CameraUniform::new(),
            light_uniform: LightUniform::new(),
            settings: RenderSettings::default(),
            bounds: None,
        })
    }

    /// Load mesh data from parsed mesh.
    pub fn load_mesh(&mut self, gpu: &GpuContext, mesh: &Mesh) {
        self.meshes.clear();

        // Build node position array (0-indexed)
        let node_positions: Vec<Vec3> = mesh
            .nodes
            .iter()
            .map(|n| n.position.to_vec3())
            .collect();

        // Group elements by part
        let mut parts: HashMap<u32, Vec<&Element>> = HashMap::new();
        for elem in &mesh.elements {
            parts.entry(elem.part_id).or_default().push(elem);
        }

        // Calculate bounds
        self.calculate_bounds(&node_positions);

        // Create GPU mesh for each part
        for (part_id, elements) in parts {
            if let Some(gpu_mesh) =
                self.create_gpu_mesh(gpu, part_id, &elements, &node_positions)
            {
                self.meshes.push(gpu_mesh);
            }
        }
    }

    /// Calculate bounding box from node positions.
    fn calculate_bounds(&mut self, node_positions: &[Vec3]) {
        if node_positions.is_empty() {
            self.bounds = None;
            return;
        }

        let mut min = Vec3::splat(f32::MAX);
        let mut max = Vec3::splat(f32::MIN);

        for pos in node_positions {
            min = min.min(*pos);
            max = max.max(*pos);
        }

        self.bounds = Some((min, max));
    }

    /// Create GPU mesh from elements of a single part.
    fn create_gpu_mesh(
        &self,
        gpu: &GpuContext,
        part_id: u32,
        elements: &[&Element],
        node_positions: &[Vec3],
    ) -> Option<GpuMesh> {
        let mut vertices: Vec<Vertex> = Vec::new();
        let mut indices: Vec<u32> = Vec::new();

        // Get part color
        let color_idx = (part_id as usize) % PART_COLORS.len();
        let color = Vec4::from_array(PART_COLORS[color_idx]);

        for elem in elements {
            match elem.element_type {
                ElementType::Shell3 => {
                    // Triangle (tria3)
                    self.add_triangle(
                        &mut vertices,
                        &mut indices,
                        &elem.node_indices,
                        node_positions,
                        color,
                    );
                }
                ElementType::Shell4 => {
                    // Quad (quad4) - split into 2 triangles
                    self.add_quad(
                        &mut vertices,
                        &mut indices,
                        &elem.node_indices,
                        node_positions,
                        color,
                    );
                }
                ElementType::Solid8 => {
                    // Hexahedron (solid8) - render as 6 quads
                    self.add_hex(
                        &mut vertices,
                        &mut indices,
                        &elem.node_indices,
                        node_positions,
                        color,
                    );
                }
                ElementType::Solid6 => {
                    // Pentahedron/Wedge (solid6) - render as faces
                    self.add_penta(
                        &mut vertices,
                        &mut indices,
                        &elem.node_indices,
                        node_positions,
                        color,
                    );
                }
                ElementType::Solid4 => {
                    // Tetrahedron (solid4) - render as 4 triangles
                    self.add_tetra(
                        &mut vertices,
                        &mut indices,
                        &elem.node_indices,
                        node_positions,
                        color,
                    );
                }
                ElementType::ThickShell8 => {
                    // Thick shell - render as hexahedron
                    self.add_hex(
                        &mut vertices,
                        &mut indices,
                        &elem.node_indices,
                        node_positions,
                        color,
                    );
                }
                _ => {
                    // Skip beams, discretes, SPH for now
                    continue;
                }
            }
        }

        if vertices.is_empty() {
            return None;
        }

        Some(GpuMesh::new(
            gpu,
            &vertices,
            &indices,
            part_id as i32,
            &format!("Part {}", part_id),
        ))
    }

    /// Add a triangle to the mesh.
    fn add_triangle(
        &self,
        vertices: &mut Vec<Vertex>,
        indices: &mut Vec<u32>,
        node_indices: &[usize],
        node_positions: &[Vec3],
        color: Vec4,
    ) {
        if node_indices.len() < 3 {
            return;
        }

        let base_idx = vertices.len() as u32;

        // Get positions (node_indices are 0-indexed into node_positions)
        let p0 = node_positions.get(node_indices[0]).copied().unwrap_or(Vec3::ZERO);
        let p1 = node_positions.get(node_indices[1]).copied().unwrap_or(Vec3::ZERO);
        let p2 = node_positions.get(node_indices[2]).copied().unwrap_or(Vec3::ZERO);

        // Calculate normal
        let normal = (p1 - p0).cross(p2 - p0).normalize_or_zero();

        vertices.push(Vertex::new(p0, normal, color));
        vertices.push(Vertex::new(p1, normal, color));
        vertices.push(Vertex::new(p2, normal, color));

        indices.push(base_idx);
        indices.push(base_idx + 1);
        indices.push(base_idx + 2);
    }

    /// Add a quad as 2 triangles.
    fn add_quad(
        &self,
        vertices: &mut Vec<Vertex>,
        indices: &mut Vec<u32>,
        node_indices: &[usize],
        node_positions: &[Vec3],
        color: Vec4,
    ) {
        if node_indices.len() < 4 {
            return;
        }

        let base_idx = vertices.len() as u32;

        let p0 = node_positions.get(node_indices[0]).copied().unwrap_or(Vec3::ZERO);
        let p1 = node_positions.get(node_indices[1]).copied().unwrap_or(Vec3::ZERO);
        let p2 = node_positions.get(node_indices[2]).copied().unwrap_or(Vec3::ZERO);
        let p3 = node_positions.get(node_indices[3]).copied().unwrap_or(Vec3::ZERO);

        let normal = (p1 - p0).cross(p3 - p0).normalize_or_zero();

        vertices.push(Vertex::new(p0, normal, color));
        vertices.push(Vertex::new(p1, normal, color));
        vertices.push(Vertex::new(p2, normal, color));
        vertices.push(Vertex::new(p3, normal, color));

        // Triangle 1: 0-1-2
        indices.push(base_idx);
        indices.push(base_idx + 1);
        indices.push(base_idx + 2);

        // Triangle 2: 0-2-3
        indices.push(base_idx);
        indices.push(base_idx + 2);
        indices.push(base_idx + 3);
    }

    /// Add a hexahedron (8-node solid) as 6 quads.
    fn add_hex(
        &self,
        vertices: &mut Vec<Vertex>,
        indices: &mut Vec<u32>,
        node_indices: &[usize],
        node_positions: &[Vec3],
        color: Vec4,
    ) {
        if node_indices.len() < 8 {
            return;
        }

        // Hex faces (LS-DYNA node ordering):
        // Face 0: 0-3-2-1 (bottom)
        // Face 1: 4-5-6-7 (top)
        // Face 2: 0-1-5-4 (front)
        // Face 3: 2-3-7-6 (back)
        // Face 4: 0-4-7-3 (left)
        // Face 5: 1-2-6-5 (right)
        let faces = [
            [0, 3, 2, 1],
            [4, 5, 6, 7],
            [0, 1, 5, 4],
            [2, 3, 7, 6],
            [0, 4, 7, 3],
            [1, 2, 6, 5],
        ];

        for face in &faces {
            let face_nodes = [
                node_indices[face[0]],
                node_indices[face[1]],
                node_indices[face[2]],
                node_indices[face[3]],
            ];
            self.add_quad(vertices, indices, &face_nodes, node_positions, color);
        }
    }

    /// Add a tetrahedron (4-node solid) as 4 triangles.
    fn add_tetra(
        &self,
        vertices: &mut Vec<Vertex>,
        indices: &mut Vec<u32>,
        node_indices: &[usize],
        node_positions: &[Vec3],
        color: Vec4,
    ) {
        if node_indices.len() < 4 {
            return;
        }

        // Tetra faces:
        let faces = [[0, 2, 1], [0, 1, 3], [1, 2, 3], [0, 3, 2]];

        for face in &faces {
            let face_nodes = [
                node_indices[face[0]],
                node_indices[face[1]],
                node_indices[face[2]],
            ];
            self.add_triangle(vertices, indices, &face_nodes, node_positions, color);
        }
    }

    /// Add a pentahedron/wedge (6-node solid) as faces.
    fn add_penta(
        &self,
        vertices: &mut Vec<Vertex>,
        indices: &mut Vec<u32>,
        node_indices: &[usize],
        node_positions: &[Vec3],
        color: Vec4,
    ) {
        if node_indices.len() < 6 {
            return;
        }

        // Penta faces:
        // 2 triangular faces + 3 quad faces
        let tri_faces = [[0, 2, 1], [3, 4, 5]];
        let quad_faces = [[0, 1, 4, 3], [1, 2, 5, 4], [0, 3, 5, 2]];

        for face in &tri_faces {
            let face_nodes = [
                node_indices[face[0]],
                node_indices[face[1]],
                node_indices[face[2]],
            ];
            self.add_triangle(vertices, indices, &face_nodes, node_positions, color);
        }

        for face in &quad_faces {
            let face_nodes = [
                node_indices[face[0]],
                node_indices[face[1]],
                node_indices[face[2]],
                node_indices[face[3]],
            ];
            self.add_quad(vertices, indices, &face_nodes, node_positions, color);
        }
    }

    /// Update camera from Camera struct.
    pub fn update_camera(&mut self, gpu: &GpuContext, camera: &Camera) {
        self.camera_uniform
            .update(camera.view_projection_matrix(), camera.position());
        self.pipeline.update_camera(gpu, &self.camera_uniform);
    }

    /// Update light settings.
    pub fn update_light(&mut self, gpu: &GpuContext, light: &LightUniform) {
        self.light_uniform = *light;
        self.pipeline.update_light(gpu, &self.light_uniform);
    }

    /// Set render settings.
    pub fn set_settings(&mut self, settings: RenderSettings) {
        self.settings = settings;
    }

    /// Get render settings.
    pub fn settings(&self) -> &RenderSettings {
        &self.settings
    }

    /// Get mutable render settings.
    pub fn settings_mut(&mut self) -> &mut RenderSettings {
        &mut self.settings
    }

    /// Get bounding box.
    pub fn bounds(&self) -> Option<(Vec3, Vec3)> {
        self.bounds
    }

    /// Get mesh count.
    pub fn mesh_count(&self) -> usize {
        self.meshes.len()
    }

    /// Render all meshes.
    pub fn render(
        &self,
        gpu: &GpuContext,
        surface: &RenderSurface,
        output: &wgpu::SurfaceTexture,
    ) -> RenderResult<()> {
        let view = output
            .texture
            .create_view(&wgpu::TextureViewDescriptor::default());

        let mut encoder = gpu
            .device
            .create_command_encoder(&wgpu::CommandEncoderDescriptor {
                label: Some("Render Encoder"),
            });

        {
            let mut render_pass = encoder.begin_render_pass(&wgpu::RenderPassDescriptor {
                label: Some("Mesh Render Pass"),
                color_attachments: &[Some(wgpu::RenderPassColorAttachment {
                    view: &view,
                    resolve_target: None,
                    ops: wgpu::Operations {
                        load: wgpu::LoadOp::Clear(self.settings.clear_color),
                        store: wgpu::StoreOp::Store,
                    },
                })],
                depth_stencil_attachment: Some(wgpu::RenderPassDepthStencilAttachment {
                    view: &surface.depth_view,
                    depth_ops: Some(wgpu::Operations {
                        load: wgpu::LoadOp::Clear(1.0),
                        store: wgpu::StoreOp::Store,
                    }),
                    stencil_ops: None,
                }),
                timestamp_writes: None,
                occlusion_query_set: None,
            });

            // Set pipeline
            render_pass.set_pipeline(self.pipeline.get_pipeline(&self.settings));
            render_pass.set_bind_group(0, &self.pipeline.bind_group, &[]);

            // Draw all meshes
            for mesh in &self.meshes {
                mesh.draw(&mut render_pass);
            }
        }

        gpu.queue.submit(std::iter::once(encoder.finish()));

        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_part_colors_count() {
        assert!(PART_COLORS.len() >= 10);
    }

    #[test]
    fn test_part_color_cycling() {
        // Colors should cycle for different part IDs
        let color1 = PART_COLORS[0 % PART_COLORS.len()];
        let color2 = PART_COLORS[10 % PART_COLORS.len()];
        assert_eq!(color1, color2);
    }
}
