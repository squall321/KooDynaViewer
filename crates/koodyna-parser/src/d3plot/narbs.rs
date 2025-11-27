//! NARBS section parser for d3plot files.
//!
//! Ported from references_cpp/parsers/NARBSParser.cpp
//!
//! NARBS (Arbitrary Numbering) section contains user-defined IDs for nodes
//! and elements, allowing mapping between internal (0-based) indices and
//! user-facing IDs.

use std::collections::HashMap;

use crate::binary::BinaryReader;
use crate::error::ParseResult;
use tracing::{debug, trace};

use super::control::ControlData;

/// Element type for ID lookups.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum ElementType {
    Solid,
    Beam,
    Shell,
    ThickShell,
}

/// NARBS data containing node and element ID mappings.
///
/// When NARBS > 0 in control data, this section provides the mapping
/// from internal indices to user-defined IDs.
#[derive(Debug, Clone, Default)]
pub struct NarbsData {
    /// Node IDs (user ID for each internal node index)
    pub node_ids: Vec<i32>,
    /// Solid element IDs
    pub solid_ids: Vec<i32>,
    /// Thick shell element IDs
    pub thick_shell_ids: Vec<i32>,
    /// Beam element IDs
    pub beam_ids: Vec<i32>,
    /// Shell element IDs
    pub shell_ids: Vec<i32>,
    /// Material type numbers
    pub material_types: Vec<i32>,

    // Reverse lookup maps (user ID → internal index)
    node_id_to_index: HashMap<i32, usize>,
    solid_id_to_index: HashMap<i32, usize>,
    thick_shell_id_to_index: HashMap<i32, usize>,
    beam_id_to_index: HashMap<i32, usize>,
    shell_id_to_index: HashMap<i32, usize>,
}

impl NarbsData {
    /// Check if NARBS data is present.
    pub fn is_empty(&self) -> bool {
        self.node_ids.is_empty()
            && self.solid_ids.is_empty()
            && self.thick_shell_ids.is_empty()
            && self.beam_ids.is_empty()
            && self.shell_ids.is_empty()
    }

    /// Get the real (user) node ID for an internal index.
    ///
    /// Returns (index + 1) if no NARBS data is available.
    pub fn get_real_node_id(&self, internal_index: usize) -> i32 {
        if self.node_ids.is_empty() || internal_index >= self.node_ids.len() {
            return (internal_index + 1) as i32;
        }
        self.node_ids[internal_index]
    }

    /// Get the real (user) element ID for an internal index.
    ///
    /// Returns (index + 1) if no NARBS data is available.
    pub fn get_real_element_id(&self, element_type: ElementType, internal_index: usize) -> i32 {
        let ids = match element_type {
            ElementType::Solid => &self.solid_ids,
            ElementType::Beam => &self.beam_ids,
            ElementType::Shell => &self.shell_ids,
            ElementType::ThickShell => &self.thick_shell_ids,
        };

        if ids.is_empty() || internal_index >= ids.len() {
            return (internal_index + 1) as i32;
        }
        ids[internal_index]
    }

    /// Get the internal index for a real (user) node ID.
    ///
    /// Returns (real_id - 1) if not found (assumes sequential numbering).
    pub fn get_internal_node_index(&self, real_id: i32) -> usize {
        if let Some(&index) = self.node_id_to_index.get(&real_id) {
            return index;
        }
        // Assume sequential if not in map
        (real_id - 1).max(0) as usize
    }

    /// Get the internal index for a real (user) element ID.
    ///
    /// Returns (real_id - 1) if not found (assumes sequential numbering).
    pub fn get_internal_element_index(&self, element_type: ElementType, real_id: i32) -> usize {
        let map = match element_type {
            ElementType::Solid => &self.solid_id_to_index,
            ElementType::Beam => &self.beam_id_to_index,
            ElementType::Shell => &self.shell_id_to_index,
            ElementType::ThickShell => &self.thick_shell_id_to_index,
        };

        if let Some(&index) = map.get(&real_id) {
            return index;
        }
        // Assume sequential if not in map
        (real_id - 1).max(0) as usize
    }
}

/// NARBS section parser.
pub struct NarbsParser<'a> {
    reader: &'a mut BinaryReader,
    control: &'a ControlData,
}

impl<'a> NarbsParser<'a> {
    /// Create a new NARBS parser.
    pub fn new(reader: &'a mut BinaryReader, control: &'a ControlData) -> Self {
        Self { reader, control }
    }

    /// Parse the NARBS section starting at the given offset.
    ///
    /// Returns the parsed data and updates the offset to point past the section.
    pub fn parse(&mut self, offset: &mut usize) -> ParseResult<NarbsData> {
        // ls-dyna_database.txt lines 667-724
        // NARBS section contains arbitrary node and element numbering
        //
        // NARBS section structure:
        // - Header (10 or 16 words): counts and offsets
        //   Word 0: NSORT = NUMNP (or -NUMNP if pointer array)
        //   Word 1: NSRH = |NEL8|
        //   Word 2: NSRB = NEL2
        //   Word 3: NSRS = NEL4
        //   Word 4: NSRT = NELT
        //   Word 5-9: Additional header data (NSORTD, NSRHD, etc.)
        //   Words 10-15: Additional header data (if NSORT < 0)
        // - Data arrays (node IDs, element IDs, etc.)

        if self.control.narbs == 0 {
            debug!("No NARBS section (NARBS=0)");
            return Ok(NarbsData::default());
        }

        debug!(
            "Parsing NARBS section ({} words) at offset {}",
            self.control.narbs, offset
        );

        let mut data = NarbsData::default();

        // Read NARBS header to determine structure
        let nsort = self.reader.read_i32(*offset)?;
        trace!("NARBS header: NSORT={}", nsort);

        // Determine header size based on NSORT value
        // If NSORT < 0, it indicates a pointer array format (16 words header)
        // If NSORT > 0, it's the direct array format (10 words header)
        let header_size = if nsort < 0 { 16 } else { 10 };

        // Skip header
        *offset += header_size;
        trace!("Skipped {} word NARBS header, new offset={}", header_size, offset);

        // 1. Node IDs (NSORT = NUMNP)
        let numnp = self.control.numnp as usize;
        if numnp > 0 {
            data.node_ids.reserve(numnp);
            for i in 0..numnp {
                let node_id = self.reader.read_i32(*offset)?;
                data.node_id_to_index.insert(node_id, i);
                data.node_ids.push(node_id);
                *offset += 1;
            }
            trace!("  Node IDs: {}", data.node_ids.len());
        }

        // 2. Solid element IDs (NSORT8 = |NEL8|)
        let num_solids = self.control.nel8.unsigned_abs() as usize;
        if num_solids > 0 {
            data.solid_ids.reserve(num_solids);
            for i in 0..num_solids {
                let elem_id = self.reader.read_i32(*offset)?;
                data.solid_id_to_index.insert(elem_id, i);
                data.solid_ids.push(elem_id);
                *offset += 1;
            }
            trace!("  Solid element IDs: {}", data.solid_ids.len());
        }

        // 3. Thick shell element IDs (NSORTT = NELT)
        let num_thick_shells = self.control.nelt as usize;
        if num_thick_shells > 0 {
            data.thick_shell_ids.reserve(num_thick_shells);
            for i in 0..num_thick_shells {
                let elem_id = self.reader.read_i32(*offset)?;
                data.thick_shell_id_to_index.insert(elem_id, i);
                data.thick_shell_ids.push(elem_id);
                *offset += 1;
            }
            trace!("  Thick shell element IDs: {}", data.thick_shell_ids.len());
        }

        // 4. Beam element IDs (NSORT2 = NEL2)
        let num_beams = self.control.nel2 as usize;
        if num_beams > 0 {
            data.beam_ids.reserve(num_beams);
            for i in 0..num_beams {
                let elem_id = self.reader.read_i32(*offset)?;
                data.beam_id_to_index.insert(elem_id, i);
                data.beam_ids.push(elem_id);
                *offset += 1;
            }
            trace!("  Beam element IDs: {}", data.beam_ids.len());
        }

        // 5. Shell element IDs (NSORT4 = NEL4)
        let num_shells = self.control.nel4 as usize;
        if num_shells > 0 {
            data.shell_ids.reserve(num_shells);
            for i in 0..num_shells {
                let elem_id = self.reader.read_i32(*offset)?;
                data.shell_id_to_index.insert(elem_id, i);
                data.shell_ids.push(elem_id);
                *offset += 1;
            }
            trace!("  Shell element IDs: {}", data.shell_ids.len());
        }

        // 6. Material type numbers (NSORTM)
        // Remaining words in NARBS are material types
        // Following C++ reference exactly:
        // size_t remaining = control_data_.NARBS - total_read;
        let total_read = data.node_ids.len()
            + data.solid_ids.len()
            + data.thick_shell_ids.len()
            + data.beam_ids.len()
            + data.shell_ids.len();
        let narbs_total = self.control.narbs as usize;
        let remaining = narbs_total.saturating_sub(total_read);

        if remaining > 0 {
            data.material_types.reserve(remaining);
            for _ in 0..remaining {
                let mat_type = self.reader.read_i32(*offset)?;
                data.material_types.push(mat_type);
                *offset += 1;
            }
            trace!("  Material types: {}", data.material_types.len());
        }

        debug!("NARBS parsing completed");
        Ok(data)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_narbs_data_empty() {
        let data = NarbsData::default();
        assert!(data.is_empty());
    }

    #[test]
    fn test_narbs_data_default_ids() {
        let data = NarbsData::default();

        // Without NARBS data, should return sequential IDs
        assert_eq!(data.get_real_node_id(0), 1);
        assert_eq!(data.get_real_node_id(99), 100);
        assert_eq!(data.get_real_element_id(ElementType::Solid, 0), 1);
        assert_eq!(data.get_real_element_id(ElementType::Shell, 49), 50);
    }

    #[test]
    fn test_narbs_data_with_ids() {
        let mut data = NarbsData::default();

        // Add some custom node IDs
        data.node_ids = vec![100, 200, 300];
        data.node_id_to_index.insert(100, 0);
        data.node_id_to_index.insert(200, 1);
        data.node_id_to_index.insert(300, 2);

        assert!(!data.is_empty());
        assert_eq!(data.get_real_node_id(0), 100);
        assert_eq!(data.get_real_node_id(1), 200);
        assert_eq!(data.get_real_node_id(2), 300);

        // Out of range should fallback to sequential
        assert_eq!(data.get_real_node_id(10), 11);

        // Reverse lookup
        assert_eq!(data.get_internal_node_index(100), 0);
        assert_eq!(data.get_internal_node_index(200), 1);
        assert_eq!(data.get_internal_node_index(999), 998); // Not in map, assume sequential
    }

    #[test]
    fn test_element_id_lookups() {
        let mut data = NarbsData::default();

        // Add shell IDs
        data.shell_ids = vec![1001, 1002, 1003];
        data.shell_id_to_index.insert(1001, 0);
        data.shell_id_to_index.insert(1002, 1);
        data.shell_id_to_index.insert(1003, 2);

        assert_eq!(data.get_real_element_id(ElementType::Shell, 0), 1001);
        assert_eq!(data.get_real_element_id(ElementType::Shell, 2), 1003);
        assert_eq!(data.get_internal_element_index(ElementType::Shell, 1002), 1);

        // Solid IDs are empty, should return sequential
        assert_eq!(data.get_real_element_id(ElementType::Solid, 5), 6);
    }
}
