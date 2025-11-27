//! Geometry parser for d3plot files.
//!
//! Ported from references_cpp/parsers/GeometryParser.cpp
//!
//! Parses node coordinates and element connectivity from d3plot files.
//! The geometry section starts after the control data (64 + EXTRA words).

use crate::binary::BinaryReader;
use crate::error::ParseResult;
use koodyna_core::mesh::{Element, ElementType, Mesh, Node, Part};
use koodyna_core::types::Position;
use tracing::{debug, trace};

use super::control::ControlData;
use super::narbs::{NarbsData, NarbsParser};

/// Geometry parser for d3plot files.
///
/// Parses:
/// - Node coordinates
/// - Solid element connectivity (8-node hexahedra)
/// - Thick shell connectivity (8-node)
/// - Beam connectivity (2-node)
/// - Shell connectivity (4-node)
pub struct GeometryParser<'a> {
    reader: &'a mut BinaryReader,
    control: &'a ControlData,
}

impl<'a> GeometryParser<'a> {
    /// Create a new geometry parser.
    pub fn new(reader: &'a mut BinaryReader, control: &'a ControlData) -> Self {
        Self { reader, control }
    }

    /// Parse geometry data and return a Mesh.
    pub fn parse(&mut self) -> ParseResult<Mesh> {
        let (mesh, _narbs) = self.parse_with_narbs()?;
        Ok(mesh)
    }

    /// Parse geometry data and return both Mesh and NARBS data.
    pub fn parse_with_narbs(&mut self) -> ParseResult<(Mesh, NarbsData)> {
        // Geometry section starts at: 64 + EXTRA
        let mut offset = 64 + self.control.extra.max(0) as usize;

        debug!(
            "Parsing geometry from word offset {}: {} nodes, {} solids, {} shells, {} beams",
            offset,
            self.control.numnp,
            self.control.nel8.abs(),
            self.control.nel4,
            self.control.nel2
        );

        // Create mesh with pre-allocated capacity
        let mut mesh = Mesh::with_capacity(
            self.control.numnp as usize,
            self.control.total_elements() as usize,
            self.control.total_materials() as usize,
        );

        // Parse in order: Nodes → Solids → Thick Shells → Beams → Shells → NARBS
        self.parse_nodes(&mut mesh, &mut offset)?;
        self.parse_solids(&mut mesh, &mut offset)?;
        self.parse_thick_shells(&mut mesh, &mut offset)?;
        self.parse_beams(&mut mesh, &mut offset)?;
        self.parse_shells(&mut mesh, &mut offset)?;

        // Parse NARBS section (arbitrary node/element numbering)
        let narbs = self.parse_narbs(&mut offset)?;

        // Apply real IDs from NARBS if available
        if !narbs.is_empty() {
            self.apply_narbs_ids(&mut mesh, &narbs);
        }

        // Build parts from material IDs
        self.build_parts(&mut mesh);

        debug!(
            "Geometry parsed: {} nodes, {} elements, {} parts",
            mesh.node_count(),
            mesh.element_count(),
            mesh.part_count()
        );

        Ok((mesh, narbs))
    }

    /// Parse node coordinates.
    ///
    /// Format: X(3,1): 3*NUMNP Array of nodal coordinates X1,Y1,Z1, X2,Y2,Z2, ...
    ///
    /// IMPORTANT: ls-dyna_database.txt lines 227-234
    /// NDIM=4: element connectivities are unpacked, NDIM is reset to 3
    /// NDIM=5 or 7: NDIM is reset to 3
    /// So for geometry, we always read effective_ndim (usually 3) coordinates per node!
    fn parse_nodes(&mut self, mesh: &mut Mesh, offset: &mut usize) -> ParseResult<()> {
        let numnp = self.control.numnp as usize;
        let ndim = self.control.ndim;

        if numnp == 0 {
            return Ok(());
        }

        // Calculate effective_ndim for coordinates (always 3 for standard 3D models)
        // ls-dyna_database.txt line 230-231: "If 4 then ... NDIM is reset to 3"
        let effective_ndim = if ndim == 4 || ndim == 5 || ndim == 7 {
            3
        } else {
            ndim as usize
        };

        trace!(
            "Parsing {} nodes with NDIM={}, effective_ndim={} from offset {}",
            numnp, ndim, effective_ndim, offset
        );

        // Read all coordinates at once for better performance
        let total_coords = numnp * effective_ndim;
        let coords = self.reader.read_f32_array(*offset, total_coords)?;
        *offset += total_coords;

        // Build nodes - extract x, y, z based on effective_ndim
        for i in 0..numnp {
            let base = i * effective_ndim;
            let x = coords.get(base).copied().unwrap_or(0.0);
            let y = if effective_ndim >= 2 {
                coords.get(base + 1).copied().unwrap_or(0.0)
            } else {
                0.0
            };
            let z = if effective_ndim >= 3 {
                coords.get(base + 2).copied().unwrap_or(0.0)
            } else {
                0.0
            };

            mesh.add_node(Node::new(
                (i + 1) as u32, // 1-indexed internal ID
                Position::new(x, y, z),
            ));
        }

        Ok(())
    }

    /// Parse solid element connectivity.
    ///
    /// Format: IX8(9, NEL8) - 8 node IDs + material ID per element
    fn parse_solids(&mut self, mesh: &mut Mesh, offset: &mut usize) -> ParseResult<()> {
        let nel8 = self.control.nel8;
        let num_solids = nel8.unsigned_abs() as usize;

        if num_solids == 0 {
            return Ok(());
        }

        trace!("Parsing {} solid elements from offset {}", num_solids, offset);

        const WORDS_PER_SOLID: usize = 9; // 8 nodes + 1 material

        for i in 0..num_solids {
            let data = self.reader.read_i32_array(*offset, WORDS_PER_SOLID)?;
            *offset += WORDS_PER_SOLID;

            // Node indices (convert to 0-indexed)
            let node_indices: Vec<usize> = data[..8]
                .iter()
                .map(|&id| (id - 1).max(0) as usize)
                .collect();

            let material_id = data[8] as u32;

            mesh.add_element(Element::new(
                (i + 1) as u32,
                ElementType::Solid8,
                material_id, // part_id = material_id
                material_id,
                node_indices,
            ));
        }

        // Handle 10-node solids (NEL8 < 0): skip extra 2 nodes per element
        if nel8 < 0 {
            *offset += 2 * num_solids;
        }

        Ok(())
    }

    /// Parse thick shell element connectivity.
    ///
    /// Format: IXT(9, NELT) - 8 node IDs + material ID per element
    fn parse_thick_shells(&mut self, mesh: &mut Mesh, offset: &mut usize) -> ParseResult<()> {
        let nelt = self.control.nelt as usize;

        if nelt == 0 {
            return Ok(());
        }

        trace!("Parsing {} thick shell elements from offset {}", nelt, offset);

        const WORDS_PER_TSHELL: usize = 9;

        for i in 0..nelt {
            let data = self.reader.read_i32_array(*offset, WORDS_PER_TSHELL)?;
            *offset += WORDS_PER_TSHELL;

            let node_indices: Vec<usize> = data[..8]
                .iter()
                .map(|&id| (id - 1).max(0) as usize)
                .collect();

            let material_id = data[8] as u32;

            mesh.add_element(Element::new(
                (i + 1) as u32,
                ElementType::ThickShell8,
                material_id,
                material_id,
                node_indices,
            ));
        }

        Ok(())
    }

    /// Parse beam element connectivity.
    ///
    /// Format: IX2(6, NEL2) - 2 nodes + orientation + 2 null + material
    fn parse_beams(&mut self, mesh: &mut Mesh, offset: &mut usize) -> ParseResult<()> {
        let nel2 = self.control.nel2 as usize;

        if nel2 == 0 {
            return Ok(());
        }

        trace!("Parsing {} beam elements from offset {}", nel2, offset);

        const WORDS_PER_BEAM: usize = 6;

        for i in 0..nel2 {
            let data = self.reader.read_i32_array(*offset, WORDS_PER_BEAM)?;
            *offset += WORDS_PER_BEAM;

            // Only first 2 are node IDs, rest are orientation/null/material
            let node_indices = vec![
                (data[0] - 1).max(0) as usize,
                (data[1] - 1).max(0) as usize,
            ];

            let material_id = data[5] as u32;

            mesh.add_element(Element::new(
                (i + 1) as u32,
                ElementType::Beam2,
                material_id,
                material_id,
                node_indices,
            ));
        }

        Ok(())
    }

    /// Parse shell element connectivity.
    ///
    /// Format: IX4(5, NEL4) - 4 node IDs + material ID per element
    fn parse_shells(&mut self, mesh: &mut Mesh, offset: &mut usize) -> ParseResult<()> {
        let nel4 = self.control.nel4 as usize;

        if nel4 == 0 {
            return Ok(());
        }

        trace!("Parsing {} shell elements from offset {}", nel4, offset);

        const WORDS_PER_SHELL: usize = 5;

        for i in 0..nel4 {
            let data = self.reader.read_i32_array(*offset, WORDS_PER_SHELL)?;
            *offset += WORDS_PER_SHELL;

            let node_indices: Vec<usize> = data[..4]
                .iter()
                .map(|&id| (id - 1).max(0) as usize)
                .collect();

            let material_id = data[4] as u32;

            // Determine if triangle (node3 == node4) or quad
            let element_type = if data[2] == data[3] {
                ElementType::Shell3
            } else {
                ElementType::Shell4
            };

            let final_indices = if element_type == ElementType::Shell3 {
                node_indices[..3].to_vec()
            } else {
                node_indices
            };

            mesh.add_element(Element::new(
                (i + 1) as u32,
                element_type,
                material_id,
                material_id,
                final_indices,
            ));
        }

        Ok(())
    }

    /// Parse NARBS section (arbitrary node/element numbering).
    fn parse_narbs(&mut self, offset: &mut usize) -> ParseResult<NarbsData> {
        let mut parser = NarbsParser::new(self.reader, self.control);
        parser.parse(offset)
    }

    /// Apply real IDs from NARBS data to mesh nodes and elements.
    fn apply_narbs_ids(&self, mesh: &mut Mesh, narbs: &NarbsData) {
        // Update node IDs
        for (index, node) in mesh.nodes.iter_mut().enumerate() {
            node.id = narbs.get_real_node_id(index) as u32;
        }

        // Update element IDs based on type
        // Track element type counts for proper indexing
        let mut solid_idx = 0usize;
        let mut thick_shell_idx = 0usize;
        let mut beam_idx = 0usize;
        let mut shell_idx = 0usize;

        for element in &mut mesh.elements {
            let real_id = match element.element_type {
                ElementType::Solid8 | ElementType::Solid4 | ElementType::Solid6 => {
                    let id = narbs.get_real_element_id(
                        super::narbs::ElementType::Solid,
                        solid_idx,
                    );
                    solid_idx += 1;
                    id
                }
                ElementType::ThickShell8 => {
                    let id = narbs.get_real_element_id(
                        super::narbs::ElementType::ThickShell,
                        thick_shell_idx,
                    );
                    thick_shell_idx += 1;
                    id
                }
                ElementType::Beam2 => {
                    let id = narbs.get_real_element_id(
                        super::narbs::ElementType::Beam,
                        beam_idx,
                    );
                    beam_idx += 1;
                    id
                }
                ElementType::Shell4 | ElementType::Shell3 => {
                    let id = narbs.get_real_element_id(
                        super::narbs::ElementType::Shell,
                        shell_idx,
                    );
                    shell_idx += 1;
                    id
                }
                _ => element.id as i32,
            };
            element.id = real_id as u32;
        }

        trace!(
            "Applied NARBS IDs: {} nodes, {} solids, {} thick shells, {} beams, {} shells",
            mesh.node_count(),
            solid_idx,
            thick_shell_idx,
            beam_idx,
            shell_idx
        );
    }

    /// Build parts from unique material IDs in elements.
    fn build_parts(&self, mesh: &mut Mesh) {
        use std::collections::BTreeSet;

        // Collect unique material IDs
        let material_ids: BTreeSet<u32> = mesh
            .elements
            .iter()
            .map(|e| e.material_id)
            .collect();

        // Create parts
        for &mat_id in &material_ids {
            mesh.add_part(Part::new(mat_id, mat_id));
        }

        // Update part element indices
        mesh.update_part_indices();
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    // Integration tests would require actual d3plot files
    // These are placeholder tests for the logic

    #[test]
    fn test_node_index_conversion() {
        // 1-indexed to 0-indexed conversion
        let id: i32 = 5;
        let index = (id - 1).max(0) as usize;
        assert_eq!(index, 4);

        // Handle edge case of 0 or negative
        let id: i32 = 0;
        let index = (id - 1).max(0) as usize;
        assert_eq!(index, 0);
    }
}
