//! Export functionality for screenshots and data.
//!
//! Provides export capabilities for images, CSV, and other formats.

use crate::error::{RenderError, RenderResult};
use crate::gpu::GpuContext;
use glam::Vec3;
use std::io::Write;
use std::path::Path;

/// Image format for export.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default)]
pub enum ImageFormat {
    /// PNG format (lossless)
    #[default]
    Png,
    /// JPEG format (lossy)
    Jpeg,
    /// BMP format (uncompressed)
    Bmp,
    /// TIFF format
    Tiff,
}

impl ImageFormat {
    /// Get file extension for the format.
    pub fn extension(&self) -> &'static str {
        match self {
            ImageFormat::Png => "png",
            ImageFormat::Jpeg => "jpg",
            ImageFormat::Bmp => "bmp",
            ImageFormat::Tiff => "tiff",
        }
    }

    /// Get MIME type for the format.
    pub fn mime_type(&self) -> &'static str {
        match self {
            ImageFormat::Png => "image/png",
            ImageFormat::Jpeg => "image/jpeg",
            ImageFormat::Bmp => "image/bmp",
            ImageFormat::Tiff => "image/tiff",
        }
    }
}

/// Screenshot capture settings.
#[derive(Debug, Clone)]
pub struct ScreenshotSettings {
    /// Output width (0 = use current)
    pub width: u32,
    /// Output height (0 = use current)
    pub height: u32,
    /// Image format
    pub format: ImageFormat,
    /// JPEG quality (0-100)
    pub jpeg_quality: u8,
    /// Include transparent background
    pub transparent: bool,
    /// Supersampling factor (1 = none, 2 = 2x, 4 = 4x)
    pub supersample: u32,
}

impl Default for ScreenshotSettings {
    fn default() -> Self {
        Self {
            width: 0,
            height: 0,
            format: ImageFormat::Png,
            jpeg_quality: 90,
            transparent: false,
            supersample: 1,
        }
    }
}

/// Data export format.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default)]
pub enum DataFormat {
    /// CSV format
    #[default]
    Csv,
    /// JSON format
    Json,
    /// VTK format (for visualization)
    Vtk,
    /// STL format (for 3D printing)
    Stl,
    /// OBJ format (for 3D modeling)
    Obj,
}

impl DataFormat {
    /// Get file extension for the format.
    pub fn extension(&self) -> &'static str {
        match self {
            DataFormat::Csv => "csv",
            DataFormat::Json => "json",
            DataFormat::Vtk => "vtk",
            DataFormat::Stl => "stl",
            DataFormat::Obj => "obj",
        }
    }
}

/// Exporter for various output formats.
#[derive(Debug, Clone, Default)]
pub struct Exporter {
    /// Screenshot settings
    pub screenshot_settings: ScreenshotSettings,
    /// Default data format
    pub data_format: DataFormat,
}

impl Exporter {
    /// Create a new exporter.
    pub fn new() -> Self {
        Self::default()
    }

    /// Export node data to CSV.
    pub fn export_nodes_csv<W: Write>(
        &self,
        writer: &mut W,
        nodes: &[(u32, Vec3)],
        include_header: bool,
    ) -> RenderResult<()> {
        if include_header {
            writeln!(writer, "id,x,y,z").map_err(|e| RenderError::BufferCreation(e.to_string()))?;
        }

        for (id, pos) in nodes {
            writeln!(writer, "{},{},{},{}", id, pos.x, pos.y, pos.z)
                .map_err(|e| RenderError::BufferCreation(e.to_string()))?;
        }

        Ok(())
    }

    /// Export element connectivity to CSV.
    pub fn export_elements_csv<W: Write>(
        &self,
        writer: &mut W,
        elements: &[(u32, u32, Vec<usize>)], // (id, part_id, node_indices)
        include_header: bool,
    ) -> RenderResult<()> {
        if include_header {
            writeln!(writer, "id,part_id,nodes")
                .map_err(|e| RenderError::BufferCreation(e.to_string()))?;
        }

        for (id, part_id, nodes) in elements {
            let nodes_str: Vec<String> = nodes.iter().map(|n| n.to_string()).collect();
            writeln!(writer, "{},{},{}", id, part_id, nodes_str.join(";"))
                .map_err(|e| RenderError::BufferCreation(e.to_string()))?;
        }

        Ok(())
    }

    /// Export results to CSV.
    pub fn export_results_csv<W: Write>(
        &self,
        writer: &mut W,
        headers: &[&str],
        data: &[Vec<f64>],
        include_header: bool,
    ) -> RenderResult<()> {
        if include_header {
            writeln!(writer, "{}", headers.join(","))
                .map_err(|e| RenderError::BufferCreation(e.to_string()))?;
        }

        for row in data {
            let row_str: Vec<String> = row.iter().map(|v| format!("{:.6}", v)).collect();
            writeln!(writer, "{}", row_str.join(","))
                .map_err(|e| RenderError::BufferCreation(e.to_string()))?;
        }

        Ok(())
    }

    /// Export mesh to OBJ format.
    pub fn export_obj<W: Write>(
        &self,
        writer: &mut W,
        vertices: &[Vec3],
        normals: &[Vec3],
        faces: &[[usize; 3]], // Triangle faces (0-indexed)
    ) -> RenderResult<()> {
        // Write header
        writeln!(writer, "# Exported from KooDynaViewer")
            .map_err(|e| RenderError::BufferCreation(e.to_string()))?;
        writeln!(writer, "# Vertices: {}", vertices.len())
            .map_err(|e| RenderError::BufferCreation(e.to_string()))?;
        writeln!(writer, "# Faces: {}", faces.len())
            .map_err(|e| RenderError::BufferCreation(e.to_string()))?;
        writeln!(writer).map_err(|e| RenderError::BufferCreation(e.to_string()))?;

        // Write vertices
        for v in vertices {
            writeln!(writer, "v {} {} {}", v.x, v.y, v.z)
                .map_err(|e| RenderError::BufferCreation(e.to_string()))?;
        }

        writeln!(writer).map_err(|e| RenderError::BufferCreation(e.to_string()))?;

        // Write normals
        for n in normals {
            writeln!(writer, "vn {} {} {}", n.x, n.y, n.z)
                .map_err(|e| RenderError::BufferCreation(e.to_string()))?;
        }

        writeln!(writer).map_err(|e| RenderError::BufferCreation(e.to_string()))?;

        // Write faces (OBJ uses 1-indexed)
        for face in faces {
            writeln!(
                writer,
                "f {}//{} {}//{} {}//{}",
                face[0] + 1,
                face[0] + 1,
                face[1] + 1,
                face[1] + 1,
                face[2] + 1,
                face[2] + 1
            )
            .map_err(|e| RenderError::BufferCreation(e.to_string()))?;
        }

        Ok(())
    }

    /// Export mesh to STL format (ASCII).
    pub fn export_stl_ascii<W: Write>(
        &self,
        writer: &mut W,
        name: &str,
        triangles: &[(Vec3, Vec3, Vec3, Vec3)], // (v0, v1, v2, normal)
    ) -> RenderResult<()> {
        writeln!(writer, "solid {}", name)
            .map_err(|e| RenderError::BufferCreation(e.to_string()))?;

        for (v0, v1, v2, normal) in triangles {
            writeln!(writer, "  facet normal {} {} {}", normal.x, normal.y, normal.z)
                .map_err(|e| RenderError::BufferCreation(e.to_string()))?;
            writeln!(writer, "    outer loop")
                .map_err(|e| RenderError::BufferCreation(e.to_string()))?;
            writeln!(writer, "      vertex {} {} {}", v0.x, v0.y, v0.z)
                .map_err(|e| RenderError::BufferCreation(e.to_string()))?;
            writeln!(writer, "      vertex {} {} {}", v1.x, v1.y, v1.z)
                .map_err(|e| RenderError::BufferCreation(e.to_string()))?;
            writeln!(writer, "      vertex {} {} {}", v2.x, v2.y, v2.z)
                .map_err(|e| RenderError::BufferCreation(e.to_string()))?;
            writeln!(writer, "    endloop")
                .map_err(|e| RenderError::BufferCreation(e.to_string()))?;
            writeln!(writer, "  endfacet")
                .map_err(|e| RenderError::BufferCreation(e.to_string()))?;
        }

        writeln!(writer, "endsolid {}", name)
            .map_err(|e| RenderError::BufferCreation(e.to_string()))?;

        Ok(())
    }

    /// Export mesh to STL format (binary).
    pub fn export_stl_binary<W: Write>(
        &self,
        writer: &mut W,
        triangles: &[(Vec3, Vec3, Vec3, Vec3)], // (v0, v1, v2, normal)
    ) -> RenderResult<()> {
        // Write 80-byte header
        let header = [0u8; 80];
        writer
            .write_all(&header)
            .map_err(|e| RenderError::BufferCreation(e.to_string()))?;

        // Write triangle count
        let count = triangles.len() as u32;
        writer
            .write_all(&count.to_le_bytes())
            .map_err(|e| RenderError::BufferCreation(e.to_string()))?;

        // Write triangles
        for (v0, v1, v2, normal) in triangles {
            // Normal
            writer
                .write_all(&normal.x.to_le_bytes())
                .map_err(|e| RenderError::BufferCreation(e.to_string()))?;
            writer
                .write_all(&normal.y.to_le_bytes())
                .map_err(|e| RenderError::BufferCreation(e.to_string()))?;
            writer
                .write_all(&normal.z.to_le_bytes())
                .map_err(|e| RenderError::BufferCreation(e.to_string()))?;

            // Vertex 0
            writer
                .write_all(&v0.x.to_le_bytes())
                .map_err(|e| RenderError::BufferCreation(e.to_string()))?;
            writer
                .write_all(&v0.y.to_le_bytes())
                .map_err(|e| RenderError::BufferCreation(e.to_string()))?;
            writer
                .write_all(&v0.z.to_le_bytes())
                .map_err(|e| RenderError::BufferCreation(e.to_string()))?;

            // Vertex 1
            writer
                .write_all(&v1.x.to_le_bytes())
                .map_err(|e| RenderError::BufferCreation(e.to_string()))?;
            writer
                .write_all(&v1.y.to_le_bytes())
                .map_err(|e| RenderError::BufferCreation(e.to_string()))?;
            writer
                .write_all(&v1.z.to_le_bytes())
                .map_err(|e| RenderError::BufferCreation(e.to_string()))?;

            // Vertex 2
            writer
                .write_all(&v2.x.to_le_bytes())
                .map_err(|e| RenderError::BufferCreation(e.to_string()))?;
            writer
                .write_all(&v2.y.to_le_bytes())
                .map_err(|e| RenderError::BufferCreation(e.to_string()))?;
            writer
                .write_all(&v2.z.to_le_bytes())
                .map_err(|e| RenderError::BufferCreation(e.to_string()))?;

            // Attribute byte count (unused)
            writer
                .write_all(&[0u8; 2])
                .map_err(|e| RenderError::BufferCreation(e.to_string()))?;
        }

        Ok(())
    }

    /// Export to VTK format (legacy ASCII).
    pub fn export_vtk<W: Write>(
        &self,
        writer: &mut W,
        vertices: &[Vec3],
        cells: &[(Vec<usize>, u8)], // (node_indices, cell_type)
        point_data: Option<(&str, &[f32])>,
        cell_data: Option<(&str, &[f32])>,
    ) -> RenderResult<()> {
        // Header
        writeln!(writer, "# vtk DataFile Version 3.0")
            .map_err(|e| RenderError::BufferCreation(e.to_string()))?;
        writeln!(writer, "KooDynaViewer Export")
            .map_err(|e| RenderError::BufferCreation(e.to_string()))?;
        writeln!(writer, "ASCII")
            .map_err(|e| RenderError::BufferCreation(e.to_string()))?;
        writeln!(writer, "DATASET UNSTRUCTURED_GRID")
            .map_err(|e| RenderError::BufferCreation(e.to_string()))?;

        // Points
        writeln!(writer, "POINTS {} float", vertices.len())
            .map_err(|e| RenderError::BufferCreation(e.to_string()))?;
        for v in vertices {
            writeln!(writer, "{} {} {}", v.x, v.y, v.z)
                .map_err(|e| RenderError::BufferCreation(e.to_string()))?;
        }

        // Cells
        let cell_size: usize = cells.iter().map(|(nodes, _)| nodes.len() + 1).sum();
        writeln!(writer, "CELLS {} {}", cells.len(), cell_size)
            .map_err(|e| RenderError::BufferCreation(e.to_string()))?;
        for (nodes, _) in cells {
            let nodes_str: Vec<String> = nodes.iter().map(|n| n.to_string()).collect();
            writeln!(writer, "{} {}", nodes.len(), nodes_str.join(" "))
                .map_err(|e| RenderError::BufferCreation(e.to_string()))?;
        }

        // Cell types
        writeln!(writer, "CELL_TYPES {}", cells.len())
            .map_err(|e| RenderError::BufferCreation(e.to_string()))?;
        for (_, cell_type) in cells {
            writeln!(writer, "{}", cell_type)
                .map_err(|e| RenderError::BufferCreation(e.to_string()))?;
        }

        // Point data
        if let Some((name, data)) = point_data {
            writeln!(writer, "POINT_DATA {}", vertices.len())
                .map_err(|e| RenderError::BufferCreation(e.to_string()))?;
            writeln!(writer, "SCALARS {} float 1", name)
                .map_err(|e| RenderError::BufferCreation(e.to_string()))?;
            writeln!(writer, "LOOKUP_TABLE default")
                .map_err(|e| RenderError::BufferCreation(e.to_string()))?;
            for value in data {
                writeln!(writer, "{}", value)
                    .map_err(|e| RenderError::BufferCreation(e.to_string()))?;
            }
        }

        // Cell data
        if let Some((name, data)) = cell_data {
            writeln!(writer, "CELL_DATA {}", cells.len())
                .map_err(|e| RenderError::BufferCreation(e.to_string()))?;
            writeln!(writer, "SCALARS {} float 1", name)
                .map_err(|e| RenderError::BufferCreation(e.to_string()))?;
            writeln!(writer, "LOOKUP_TABLE default")
                .map_err(|e| RenderError::BufferCreation(e.to_string()))?;
            for value in data {
                writeln!(writer, "{}", value)
                    .map_err(|e| RenderError::BufferCreation(e.to_string()))?;
            }
        }

        Ok(())
    }
}

/// VTK cell types.
pub mod vtk_cell_types {
    pub const VTK_VERTEX: u8 = 1;
    pub const VTK_LINE: u8 = 3;
    pub const VTK_TRIANGLE: u8 = 5;
    pub const VTK_QUAD: u8 = 9;
    pub const VTK_TETRA: u8 = 10;
    pub const VTK_HEXAHEDRON: u8 = 12;
    pub const VTK_WEDGE: u8 = 13;
    pub const VTK_PYRAMID: u8 = 14;
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::io::Cursor;

    #[test]
    fn test_export_nodes_csv() {
        let exporter = Exporter::new();
        let mut output = Cursor::new(Vec::new());

        let nodes = vec![
            (1, Vec3::new(0.0, 0.0, 0.0)),
            (2, Vec3::new(1.0, 0.0, 0.0)),
            (3, Vec3::new(0.0, 1.0, 0.0)),
        ];

        exporter.export_nodes_csv(&mut output, &nodes, true).unwrap();

        let result = String::from_utf8(output.into_inner()).unwrap();
        assert!(result.contains("id,x,y,z"));
        assert!(result.contains("1,0,0,0"));
        assert!(result.contains("2,1,0,0"));
        assert!(result.contains("3,0,1,0"));
    }

    #[test]
    fn test_export_obj() {
        let exporter = Exporter::new();
        let mut output = Cursor::new(Vec::new());

        let vertices = vec![
            Vec3::new(0.0, 0.0, 0.0),
            Vec3::new(1.0, 0.0, 0.0),
            Vec3::new(0.0, 1.0, 0.0),
        ];

        let normals = vec![Vec3::new(0.0, 0.0, 1.0); 3];

        let faces = vec![[0, 1, 2]];

        exporter
            .export_obj(&mut output, &vertices, &normals, &faces)
            .unwrap();

        let result = String::from_utf8(output.into_inner()).unwrap();
        assert!(result.contains("v 0 0 0"));
        assert!(result.contains("v 1 0 0"));
        assert!(result.contains("vn 0 0 1"));
        assert!(result.contains("f 1//1 2//2 3//3"));
    }

    #[test]
    fn test_export_stl_ascii() {
        let exporter = Exporter::new();
        let mut output = Cursor::new(Vec::new());

        let triangles = vec![(
            Vec3::new(0.0, 0.0, 0.0),
            Vec3::new(1.0, 0.0, 0.0),
            Vec3::new(0.0, 1.0, 0.0),
            Vec3::new(0.0, 0.0, 1.0),
        )];

        exporter
            .export_stl_ascii(&mut output, "test", &triangles)
            .unwrap();

        let result = String::from_utf8(output.into_inner()).unwrap();
        assert!(result.contains("solid test"));
        assert!(result.contains("facet normal 0 0 1"));
        assert!(result.contains("endsolid test"));
    }

    #[test]
    fn test_export_stl_binary() {
        let exporter = Exporter::new();
        let mut output = Cursor::new(Vec::new());

        let triangles = vec![(
            Vec3::new(0.0, 0.0, 0.0),
            Vec3::new(1.0, 0.0, 0.0),
            Vec3::new(0.0, 1.0, 0.0),
            Vec3::new(0.0, 0.0, 1.0),
        )];

        exporter.export_stl_binary(&mut output, &triangles).unwrap();

        let data = output.into_inner();
        // 80 header + 4 count + 50 per triangle
        assert_eq!(data.len(), 80 + 4 + 50);
    }

    #[test]
    fn test_image_format() {
        assert_eq!(ImageFormat::Png.extension(), "png");
        assert_eq!(ImageFormat::Jpeg.mime_type(), "image/jpeg");
    }
}
