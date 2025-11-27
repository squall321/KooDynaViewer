//! Common render types and structures.

use bytemuck::{Pod, Zeroable};
use glam::{Mat4, Vec3, Vec4};

/// Vertex data for mesh rendering.
///
/// Layout: position (3 floats) + normal (3 floats) + color (4 floats)
#[repr(C)]
#[derive(Copy, Clone, Debug, Pod, Zeroable)]
pub struct Vertex {
    pub position: [f32; 3],
    pub normal: [f32; 3],
    pub color: [f32; 4],
}

impl Vertex {
    /// Vertex buffer layout for wgpu.
    pub fn buffer_layout() -> wgpu::VertexBufferLayout<'static> {
        wgpu::VertexBufferLayout {
            array_stride: std::mem::size_of::<Vertex>() as wgpu::BufferAddress,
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
                // Color
                wgpu::VertexAttribute {
                    offset: std::mem::size_of::<[f32; 6]>() as wgpu::BufferAddress,
                    shader_location: 2,
                    format: wgpu::VertexFormat::Float32x4,
                },
            ],
        }
    }

    /// Create a vertex with position, normal, and color.
    pub fn new(position: Vec3, normal: Vec3, color: Vec4) -> Self {
        Self {
            position: position.to_array(),
            normal: normal.to_array(),
            color: color.to_array(),
        }
    }
}

/// Camera uniform data sent to GPU.
#[repr(C)]
#[derive(Copy, Clone, Debug, Pod, Zeroable)]
pub struct CameraUniform {
    /// View-projection matrix
    pub view_proj: [[f32; 4]; 4],
    /// Camera position in world space
    pub camera_pos: [f32; 4],
}

impl CameraUniform {
    pub fn new() -> Self {
        Self {
            view_proj: Mat4::IDENTITY.to_cols_array_2d(),
            camera_pos: [0.0, 0.0, 0.0, 1.0],
        }
    }

    pub fn update(&mut self, view_proj: Mat4, camera_pos: Vec3) {
        self.view_proj = view_proj.to_cols_array_2d();
        self.camera_pos = [camera_pos.x, camera_pos.y, camera_pos.z, 1.0];
    }
}

impl Default for CameraUniform {
    fn default() -> Self {
        Self::new()
    }
}

/// Light uniform data sent to GPU.
#[repr(C)]
#[derive(Copy, Clone, Debug, Pod, Zeroable)]
pub struct LightUniform {
    /// Light direction (normalized)
    pub direction: [f32; 4],
    /// Ambient light color
    pub ambient: [f32; 4],
    /// Diffuse light color
    pub diffuse: [f32; 4],
    /// Specular light color
    pub specular: [f32; 4],
}

impl LightUniform {
    pub fn new() -> Self {
        Self {
            direction: [0.5, 0.5, 1.0, 0.0],
            ambient: [0.2, 0.2, 0.2, 1.0],
            diffuse: [0.8, 0.8, 0.8, 1.0],
            specular: [1.0, 1.0, 1.0, 1.0],
        }
    }
}

impl Default for LightUniform {
    fn default() -> Self {
        Self::new()
    }
}

/// Render settings.
#[derive(Debug, Clone)]
pub struct RenderSettings {
    /// Background color
    pub clear_color: wgpu::Color,
    /// Enable wireframe mode
    pub wireframe: bool,
    /// Enable backface culling
    pub cull_backfaces: bool,
    /// Enable depth testing
    pub depth_test: bool,
    /// Polygon fill mode
    pub polygon_mode: wgpu::PolygonMode,
}

impl Default for RenderSettings {
    fn default() -> Self {
        Self {
            clear_color: wgpu::Color {
                r: 0.1,
                g: 0.1,
                b: 0.15,
                a: 1.0,
            },
            wireframe: false,
            cull_backfaces: true,
            depth_test: true,
            polygon_mode: wgpu::PolygonMode::Fill,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_vertex_size() {
        // Position (3) + Normal (3) + Color (4) = 10 floats = 40 bytes
        assert_eq!(std::mem::size_of::<Vertex>(), 40);
    }

    #[test]
    fn test_camera_uniform_size() {
        // view_proj (64) + camera_pos (16) = 80 bytes
        assert_eq!(std::mem::size_of::<CameraUniform>(), 80);
    }

    #[test]
    fn test_light_uniform_size() {
        // 4 * 16 = 64 bytes
        assert_eq!(std::mem::size_of::<LightUniform>(), 64);
    }
}
