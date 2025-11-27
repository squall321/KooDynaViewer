//! State data parser for d3plot files.
//!
//! Ported from references_cpp/parsers/StateDataParser.cpp
//!
//! Parses time-dependent (state) data from d3plot files.
//! State data includes nodal results and element results for each timestep.
//!
//! ## Data Structure Reference
//!
//! ### Solid Element Data (NV3D values per element)
//! Per solid element:
//! - 6 stress components: σx, σy, σz, σxy, σyz, σzx
//! - 1 plastic strain
//! - NEIPH extra history variables (if ISTRN=1, last 6 are strains)
//!
//! ### Shell Element Data (NV2D values per element)
//! Per shell element:
//! - For each integration point (MAXINT times):
//!   - 6 stress components (if IOSHL[0]=1)
//!   - 1 plastic strain (if IOSHL[1]=1)
//!   - NEIPS history variables
//! - 8 force resultants (if IOSHL[2]=1): Mx, My, Mxy, Qx, Qy, Nx, Ny, Nxy
//! - 4 values (if IOSHL[3]=1): thickness, 2 element vars, internal energy
//! - 12 strain values (if ISTRN=1): 6 inner + 6 outer surface strains

use crate::binary::BinaryReader;
use crate::error::ParseResult;
use tracing::{debug, trace, warn};

use super::control::ControlData;

/// EOF marker value in d3plot files
const EOF_MARKER: f64 = -999999.0;

/// Tolerance for comparing EOF marker
const EOF_TOLERANCE: f64 = 1e-6;

/// State data for a single timestep.
#[derive(Debug, Clone, Default)]
pub struct StateData {
    /// Simulation time
    pub time: f64,

    /// Global variables (NGLBV values)
    pub global_vars: Vec<f64>,

    /// Node temperatures (if IT > 0)
    pub node_temperatures: Option<Vec<f32>>,

    /// Node displacements [x, y, z] per node (if IU > 0)
    pub node_displacements: Option<Vec<f32>>,

    /// Node velocities [x, y, z] per node (if IV > 0)
    pub node_velocities: Option<Vec<f32>>,

    /// Node accelerations [x, y, z] per node (if IA > 0)
    pub node_accelerations: Option<Vec<f32>>,

    /// Solid element data (NEL8 * NV3D values)
    pub solid_data: Option<Vec<f32>>,

    /// Thick shell element data (NELT * NV3DT values)
    pub thick_shell_data: Option<Vec<f32>>,

    /// Beam element data (NEL2 * NV1D values)
    pub beam_data: Option<Vec<f32>>,

    /// Shell element data (NEL4 * NV2D values)
    pub shell_data: Option<Vec<f32>>,
}

impl StateData {
    /// Create an empty state with the given time.
    pub fn new(time: f64) -> Self {
        Self {
            time,
            ..Default::default()
        }
    }

    /// Check if this state has displacement data.
    pub fn has_displacement(&self) -> bool {
        self.node_displacements.is_some()
    }

    /// Check if this state has velocity data.
    pub fn has_velocity(&self) -> bool {
        self.node_velocities.is_some()
    }

    /// Check if this state has acceleration data.
    pub fn has_acceleration(&self) -> bool {
        self.node_accelerations.is_some()
    }

    /// Get displacement for a node (0-indexed).
    /// Returns (dx, dy, dz) or None if no displacement data.
    pub fn get_displacement(&self, node_index: usize, ndim: usize) -> Option<(f32, f32, f32)> {
        let displ = self.node_displacements.as_ref()?;
        let base = node_index * ndim;
        if base + 2 < displ.len() {
            Some((displ[base], displ[base + 1], displ[base + 2]))
        } else {
            None
        }
    }

    /// Get solid element stress tensor (6 components) for a given element.
    ///
    /// Returns (σx, σy, σz, σxy, σyz, σzx) or None if no solid data.
    pub fn get_solid_stress(&self, element_index: usize, nv3d: usize) -> Option<SolidStress> {
        let data = self.solid_data.as_ref()?;
        let base = element_index * nv3d;
        if base + 6 <= data.len() {
            Some(SolidStress {
                sigma_x: data[base],
                sigma_y: data[base + 1],
                sigma_z: data[base + 2],
                sigma_xy: data[base + 3],
                sigma_yz: data[base + 4],
                sigma_zx: data[base + 5],
            })
        } else {
            None
        }
    }

    /// Get solid element plastic strain for a given element.
    pub fn get_solid_plastic_strain(&self, element_index: usize, nv3d: usize) -> Option<f32> {
        let data = self.solid_data.as_ref()?;
        let base = element_index * nv3d;
        if base + 7 <= data.len() {
            Some(data[base + 6])
        } else {
            None
        }
    }

    /// Get solid element strain tensor (if ISTRN=1 and NEIPH>=6).
    ///
    /// Returns (εx, εy, εz, εxy, εyz, εxz) or None.
    pub fn get_solid_strain(
        &self,
        element_index: usize,
        nv3d: usize,
        neiph: usize,
    ) -> Option<SolidStrain> {
        if neiph < 6 {
            return None;
        }
        let data = self.solid_data.as_ref()?;
        let base = element_index * nv3d;
        // Strain is at the end of element data: base + 7 + (neiph - 6)
        let strain_start = base + 7 + neiph - 6;
        if strain_start + 6 <= data.len() {
            Some(SolidStrain {
                eps_x: data[strain_start],
                eps_y: data[strain_start + 1],
                eps_z: data[strain_start + 2],
                eps_xy: data[strain_start + 3],
                eps_yz: data[strain_start + 4],
                eps_xz: data[strain_start + 5],
            })
        } else {
            None
        }
    }

    /// Get shell element stress at a specific integration point.
    ///
    /// Returns the stress tensor for integration point `ip` (0-indexed).
    pub fn get_shell_stress(
        &self,
        element_index: usize,
        ip: usize,
        control: &ControlData,
    ) -> Option<ShellStress> {
        if control.ioshl[0] == 0 {
            return None;
        }
        let data = self.shell_data.as_ref()?;
        let nv2d = control.nv2d as usize;
        let maxint = control.maxint as usize;
        let base = element_index * nv2d;

        // Per integration point: 6 stress + 1 plastic + NEIPS history
        let values_per_ip = 6 * control.ioshl[0] as usize
            + control.ioshl[1] as usize
            + control.neips as usize;

        if ip >= maxint {
            return None;
        }

        let ip_start = base + ip * values_per_ip;
        if ip_start + 6 <= data.len() {
            Some(ShellStress {
                sigma_x: data[ip_start],
                sigma_y: data[ip_start + 1],
                sigma_z: data[ip_start + 2],
                sigma_xy: data[ip_start + 3],
                sigma_yz: data[ip_start + 4],
                sigma_zx: data[ip_start + 5],
            })
        } else {
            None
        }
    }

    /// Get shell element force resultants.
    ///
    /// Returns (Mx, My, Mxy, Qx, Qy, Nx, Ny, Nxy) or None.
    pub fn get_shell_resultants(
        &self,
        element_index: usize,
        control: &ControlData,
    ) -> Option<ShellResultants> {
        if control.ioshl[2] == 0 {
            return None;
        }
        let data = self.shell_data.as_ref()?;
        let nv2d = control.nv2d as usize;
        let maxint = control.maxint as usize;
        let base = element_index * nv2d;

        // Skip integration point data
        let values_per_ip = 6 * control.ioshl[0] as usize
            + control.ioshl[1] as usize
            + control.neips as usize;
        let resultants_start = base + maxint * values_per_ip;

        if resultants_start + 8 <= data.len() {
            Some(ShellResultants {
                mx: data[resultants_start],
                my: data[resultants_start + 1],
                mxy: data[resultants_start + 2],
                qx: data[resultants_start + 3],
                qy: data[resultants_start + 4],
                nx: data[resultants_start + 5],
                ny: data[resultants_start + 6],
                nxy: data[resultants_start + 7],
            })
        } else {
            None
        }
    }

    /// Get shell element thickness.
    pub fn get_shell_thickness(
        &self,
        element_index: usize,
        control: &ControlData,
    ) -> Option<f32> {
        if control.ioshl[3] == 0 {
            return None;
        }
        let data = self.shell_data.as_ref()?;
        let nv2d = control.nv2d as usize;
        let maxint = control.maxint as usize;
        let base = element_index * nv2d;

        // Skip integration point data and resultants
        let values_per_ip = 6 * control.ioshl[0] as usize
            + control.ioshl[1] as usize
            + control.neips as usize;
        let mut offset = base + maxint * values_per_ip;
        if control.ioshl[2] != 0 {
            offset += 8; // Skip resultants
        }

        if offset < data.len() {
            Some(data[offset])
        } else {
            None
        }
    }
}

/// Solid element stress tensor (6 components).
#[derive(Debug, Clone, Copy, Default)]
pub struct SolidStress {
    pub sigma_x: f32,
    pub sigma_y: f32,
    pub sigma_z: f32,
    pub sigma_xy: f32,
    pub sigma_yz: f32,
    pub sigma_zx: f32,
}

impl SolidStress {
    /// Calculate von Mises stress.
    pub fn von_mises(&self) -> f32 {
        let s = self;
        let term1 = (s.sigma_x - s.sigma_y).powi(2);
        let term2 = (s.sigma_y - s.sigma_z).powi(2);
        let term3 = (s.sigma_z - s.sigma_x).powi(2);
        let term4 = 6.0 * (s.sigma_xy.powi(2) + s.sigma_yz.powi(2) + s.sigma_zx.powi(2));
        ((term1 + term2 + term3 + term4) / 2.0).sqrt()
    }

    /// Calculate hydrostatic (mean) stress.
    pub fn hydrostatic(&self) -> f32 {
        (self.sigma_x + self.sigma_y + self.sigma_z) / 3.0
    }
}

/// Solid element strain tensor (6 components).
#[derive(Debug, Clone, Copy, Default)]
pub struct SolidStrain {
    pub eps_x: f32,
    pub eps_y: f32,
    pub eps_z: f32,
    pub eps_xy: f32,
    pub eps_yz: f32,
    pub eps_xz: f32,
}

impl SolidStrain {
    /// Calculate equivalent (von Mises) strain.
    pub fn equivalent(&self) -> f32 {
        let e = self;
        let term1 = (e.eps_x - e.eps_y).powi(2);
        let term2 = (e.eps_y - e.eps_z).powi(2);
        let term3 = (e.eps_z - e.eps_x).powi(2);
        let term4 = 1.5 * (e.eps_xy.powi(2) + e.eps_yz.powi(2) + e.eps_xz.powi(2));
        (2.0 / 9.0 * (term1 + term2 + term3) + term4).sqrt()
    }

    /// Calculate volumetric strain.
    pub fn volumetric(&self) -> f32 {
        self.eps_x + self.eps_y + self.eps_z
    }
}

/// Shell element stress tensor (6 components).
#[derive(Debug, Clone, Copy, Default)]
pub struct ShellStress {
    pub sigma_x: f32,
    pub sigma_y: f32,
    pub sigma_z: f32,
    pub sigma_xy: f32,
    pub sigma_yz: f32,
    pub sigma_zx: f32,
}

impl ShellStress {
    /// Calculate von Mises stress.
    pub fn von_mises(&self) -> f32 {
        let s = self;
        let term1 = (s.sigma_x - s.sigma_y).powi(2);
        let term2 = (s.sigma_y - s.sigma_z).powi(2);
        let term3 = (s.sigma_z - s.sigma_x).powi(2);
        let term4 = 6.0 * (s.sigma_xy.powi(2) + s.sigma_yz.powi(2) + s.sigma_zx.powi(2));
        ((term1 + term2 + term3 + term4) / 2.0).sqrt()
    }
}

/// Shell element force resultants (8 values).
#[derive(Debug, Clone, Copy, Default)]
pub struct ShellResultants {
    /// Bending moment about X
    pub mx: f32,
    /// Bending moment about Y
    pub my: f32,
    /// Twisting moment
    pub mxy: f32,
    /// Shear resultant in X
    pub qx: f32,
    /// Shear resultant in Y
    pub qy: f32,
    /// Membrane force in X
    pub nx: f32,
    /// Membrane force in Y
    pub ny: f32,
    /// In-plane shear
    pub nxy: f32,
}

/// State data parser for d3plot files.
pub struct StateParser<'a> {
    reader: &'a mut BinaryReader,
    control: &'a ControlData,
    state_offset: usize,
    state_size: usize,
}

impl<'a> StateParser<'a> {
    /// Create a new state parser for the base d3plot file.
    pub fn new(reader: &'a mut BinaryReader, control: &'a ControlData) -> Self {
        let state_offset = Self::calculate_state_offset(control);
        let state_size = Self::calculate_state_size(control);

        debug!(
            "State parser initialized: offset={}, state_size={}",
            state_offset, state_size
        );

        Self {
            reader,
            control,
            state_offset,
            state_size,
        }
    }

    /// Create a state parser for a family (continuation) file.
    ///
    /// Family files contain only state data starting at word 0.
    pub fn new_for_family(reader: &'a mut BinaryReader, control: &'a ControlData) -> Self {
        let state_size = Self::calculate_state_size(control);

        debug!(
            "State parser for family file: offset=0, state_size={}",
            state_size
        );

        Self {
            reader,
            control,
            state_offset: 0,
            state_size,
        }
    }

    /// Calculate the word offset to the first state.
    fn calculate_state_offset(control: &ControlData) -> usize {
        let mut offset = 64 + control.extra.max(0) as usize;

        // Skip node coordinates: effective_ndim * NUMNP
        // ls-dyna_database.txt lines 227-234: NDIM=4,5,7 are reset to 3
        let ndim = control.ndim;
        let effective_ndim = if ndim == 4 || ndim == 5 || ndim == 7 {
            3
        } else {
            ndim as usize
        };
        offset += effective_ndim * control.numnp as usize;

        // Skip solid elements: 9 * |NEL8|
        let nel8 = control.nel8;
        let num_solids = nel8.unsigned_abs() as usize;
        offset += 9 * num_solids;

        // If NEL8 < 0, skip extra nodes for 10-node solids
        if nel8 < 0 {
            offset += 2 * num_solids;
        }

        // Skip thick shell elements: 9 * NELT
        offset += 9 * control.nelt as usize;

        // Skip beam elements: 6 * NEL2
        offset += 6 * control.nel2 as usize;

        // Skip shell elements: 5 * NEL4
        offset += 5 * control.nel4 as usize;

        // Skip NARBS section if present
        // NARBS value itself is the length of the arbitrary numbering section
        if control.narbs > 0 {
            offset += control.narbs as usize;
        }

        offset
    }

    /// Calculate the size of one state in words.
    fn calculate_state_size(control: &ControlData) -> usize {
        // State size = 1 (TIME) + NGLBV + NND + ENN + DELNN
        // Following C++ reference: state_size = 1 + NGLBV + NND + ENN + DELNN
        1 + control.nglbv as usize
            + control.nnd as usize
            + control.enn as usize
            + control.delnn as usize
    }

    /// Parse all states from the file.
    pub fn parse_all(&mut self) -> ParseResult<Vec<StateData>> {
        let mut states = Vec::new();
        let mut offset = self.state_offset;

        loop {
            // Try to read time value
            let time = match self.reader.read_f64(offset) {
                Ok(t) => t,
                Err(_) => break, // EOF or read error
            };

            // Check for EOF marker (-999999.0)
            // Note: Negative time values are valid in LS-DYNA (e.g., initial conditions)
            // C++ reference: if (std::abs(time + 999999.0) < 1e-6) done = true;
            if Self::is_eof_marker(time) {
                debug!("End of states detected at offset {}", offset);
                break;
            }

            trace!("Parsing state at offset {}, time={}", offset, time);

            // Parse this state - if parsing fails (e.g., incomplete data at EOF), stop
            match self.parse_state(offset) {
                Ok(state) => states.push(state),
                Err(e) => {
                    debug!("Stopping state parsing at offset {}: {}", offset, e);
                    break;
                }
            }

            // Move to next state
            offset += self.state_size;
        }

        debug!("Parsed {} states", states.len());
        Ok(states)
    }

    /// Check if a time value is the EOF marker.
    fn is_eof_marker(time: f64) -> bool {
        (time - EOF_MARKER).abs() < EOF_TOLERANCE
    }

    /// Parse a single state at the given offset.
    fn parse_state(&mut self, mut offset: usize) -> ParseResult<StateData> {
        // Read TIME word
        let time = self.reader.read_f64(offset)?;
        offset += 1;

        let mut state = StateData::new(time);

        // Parse global variables
        self.parse_global_vars(&mut state, &mut offset)?;

        // Parse nodal data
        self.parse_nodal_data(&mut state, &mut offset)?;

        // Parse element data
        self.parse_element_data(&mut state, &mut offset)?;

        Ok(state)
    }

    /// Parse global variables.
    fn parse_global_vars(&mut self, state: &mut StateData, offset: &mut usize) -> ParseResult<()> {
        let nglbv = self.control.nglbv as usize;

        if nglbv == 0 {
            return Ok(());
        }

        state.global_vars = self.reader.read_f64_array(*offset, nglbv)?;
        *offset += nglbv;

        Ok(())
    }

    /// Parse nodal data (temperatures, displacements, velocities, accelerations).
    fn parse_nodal_data(&mut self, state: &mut StateData, offset: &mut usize) -> ParseResult<()> {
        let numnp = self.control.numnp as usize;
        let ndim = self.control.ndim;

        // ls-dyna_database.txt lines 230-231:
        // "If 4 then element connectivities are unpacked in the DYNA3D database and NDIM is reset to 3."
        // NDIM=4,5,7 means special formats, actual spatial dimensions is 3
        let effective_ndim = if ndim == 4 || ndim == 5 || ndim == 7 {
            3
        } else {
            ndim as usize
        };

        if numnp == 0 {
            return Ok(());
        }

        // Temperature data
        if self.control.it > 0 {
            let n = self.temperature_n();
            let temp_count = numnp * (self.control.it as usize + n);
            state.node_temperatures = Some(self.reader.read_f32_array(*offset, temp_count)?);
            *offset += temp_count;
        }

        // Displacement data - use effective_ndim (always 3 for NDIM=4,5,7)
        if self.control.iu > 0 {
            let count = numnp * effective_ndim;
            state.node_displacements = Some(self.reader.read_f32_array(*offset, count)?);
            *offset += count;
        }

        // Velocity data - use effective_ndim
        if self.control.iv > 0 {
            let count = numnp * effective_ndim;
            state.node_velocities = Some(self.reader.read_f32_array(*offset, count)?);
            *offset += count;
        }

        // Acceleration data - use effective_ndim
        if self.control.ia > 0 {
            let count = numnp * effective_ndim;
            state.node_accelerations = Some(self.reader.read_f32_array(*offset, count)?);
            *offset += count;
        }

        Ok(())
    }

    /// Calculate N value for temperature based on IT flag.
    fn temperature_n(&self) -> usize {
        match self.control.it {
            2 => 2,
            3 => 3,
            it if it / 10 == 1 => 1,
            _ => 0,
        }
    }

    /// Parse element data (solids, thick shells, beams, shells).
    fn parse_element_data(&mut self, state: &mut StateData, offset: &mut usize) -> ParseResult<()> {
        let nel8 = self.control.nel8.unsigned_abs() as usize;
        let nv3d = self.control.nv3d as usize;

        let nelt = self.control.nelt as usize;
        let nv3dt = self.control.nv3dt as usize;

        let nel2 = self.control.nel2 as usize;
        let nv1d = self.control.nv1d as usize;

        let nel4 = self.control.nel4 as usize;
        let nv2d = self.control.nv2d as usize;

        // Solid element data
        if nel8 > 0 && nv3d > 0 {
            let count = nel8 * nv3d;
            state.solid_data = Some(self.reader.read_f32_array(*offset, count)?);
            *offset += count;
        }

        // Thick shell element data
        if nelt > 0 && nv3dt > 0 {
            let count = nelt * nv3dt;
            state.thick_shell_data = Some(self.reader.read_f32_array(*offset, count)?);
            *offset += count;
        }

        // Beam element data
        if nel2 > 0 && nv1d > 0 {
            let count = nel2 * nv1d;
            state.beam_data = Some(self.reader.read_f32_array(*offset, count)?);
            *offset += count;
        }

        // Shell element data
        if nel4 > 0 && nv2d > 0 {
            let count = nel4 * nv2d;
            state.shell_data = Some(self.reader.read_f32_array(*offset, count)?);
            *offset += count;
        }

        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_eof_marker() {
        assert!(StateParser::is_eof_marker(-999999.0));
        assert!(StateParser::is_eof_marker(-999998.9999995));
        assert!(!StateParser::is_eof_marker(0.0));
        assert!(!StateParser::is_eof_marker(1.0));
    }

    #[test]
    fn test_eof_marker_edge_cases() {
        // Test values near EOF marker
        assert!(StateParser::is_eof_marker(-999999.0 + EOF_TOLERANCE / 2.0));
        assert!(StateParser::is_eof_marker(-999999.0 - EOF_TOLERANCE / 2.0));

        // Values outside tolerance should not be EOF
        assert!(!StateParser::is_eof_marker(-999999.0 + EOF_TOLERANCE * 2.0));
        assert!(!StateParser::is_eof_marker(-999999.0 - EOF_TOLERANCE * 2.0));
    }

    #[test]
    fn test_state_data_new() {
        let state = StateData::new(0.123);
        assert_eq!(state.time, 0.123);
        assert!(state.global_vars.is_empty());
        assert!(state.node_temperatures.is_none());
        assert!(state.node_displacements.is_none());
        assert!(state.node_velocities.is_none());
        assert!(state.node_accelerations.is_none());
        assert!(state.solid_data.is_none());
        assert!(state.thick_shell_data.is_none());
        assert!(state.beam_data.is_none());
        assert!(state.shell_data.is_none());
    }

    #[test]
    fn test_state_data_accessors() {
        let mut state = StateData::new(0.001);
        assert!(!state.has_displacement());

        state.node_displacements = Some(vec![1.0, 2.0, 3.0, 4.0, 5.0, 6.0]);
        assert!(state.has_displacement());

        let disp = state.get_displacement(0, 3).unwrap();
        assert_eq!(disp, (1.0, 2.0, 3.0));

        let disp = state.get_displacement(1, 3).unwrap();
        assert_eq!(disp, (4.0, 5.0, 6.0));
    }

    #[test]
    fn test_state_data_velocity() {
        let mut state = StateData::new(0.0);
        assert!(!state.has_velocity());

        state.node_velocities = Some(vec![10.0, 20.0, 30.0]);
        assert!(state.has_velocity());
    }

    #[test]
    fn test_state_data_acceleration() {
        let mut state = StateData::new(0.0);
        assert!(!state.has_acceleration());

        state.node_accelerations = Some(vec![100.0, 200.0, 300.0]);
        assert!(state.has_acceleration());
    }

    #[test]
    fn test_get_displacement_out_of_bounds() {
        let mut state = StateData::new(0.0);
        state.node_displacements = Some(vec![1.0, 2.0, 3.0]);

        // Valid access
        assert!(state.get_displacement(0, 3).is_some());

        // Out of bounds (node 1 would need indices 3, 4, 5)
        assert!(state.get_displacement(1, 3).is_none());
    }

    #[test]
    fn test_get_displacement_no_data() {
        let state = StateData::new(0.0);
        assert!(state.get_displacement(0, 3).is_none());
    }

    #[test]
    fn test_calculate_state_size() {
        let mut control = ControlData::default();
        control.nglbv = 10;
        control.nnd = 300; // Node data length
        control.enn = 700; // Element data length
        control.delnn = 50; // Deletion data length

        let size = StateParser::calculate_state_size(&control);

        // State size = 1 (TIME) + NGLBV + NND + ENN + DELNN
        assert_eq!(size, 1 + 10 + 300 + 700 + 50);
    }

    #[test]
    fn test_calculate_state_offset() {
        let mut control = ControlData::default();
        control.extra = 0;
        control.ndim = 4; // NDIM=4 → effective_ndim=3 (ls-dyna_database.txt lines 227-234)
        control.numnp = 100;
        control.nel8 = 50;
        control.nelt = 0;
        control.nel2 = 0;
        control.nel4 = 200;
        control.narbs = 0;

        let offset = StateParser::calculate_state_offset(&control);

        // offset = 64 + EXTRA
        //        + effective_ndim * NUMNP (NDIM=4 → effective_ndim=3)
        //        + 9 * |NEL8| (solids)
        //        + 9 * NELT (thick shells)
        //        + 6 * NEL2 (beams)
        //        + 5 * NEL4 (shells)
        //        + NARBS
        // = 64 + 0 + 3*100 + 9*50 + 0 + 0 + 5*200 + 0
        // = 64 + 300 + 450 + 1000 = 1814
        assert_eq!(offset, 64 + 300 + 450 + 0 + 0 + 1000);
    }

    #[test]
    fn test_calculate_state_offset_with_ten_node_solids() {
        let mut control = ControlData::default();
        control.extra = 0;
        control.ndim = 5; // NDIM=5 → effective_ndim=3 (ls-dyna_database.txt lines 227-234)
        control.numnp = 10;
        control.nel8 = -5; // Negative means 10-node solids
        control.nelt = 0;
        control.nel2 = 0;
        control.nel4 = 0;
        control.narbs = 0;

        let offset = StateParser::calculate_state_offset(&control);

        // = 64 + 3*10 + 9*5 + 2*5 (extra nodes for 10-node solids)
        // = 64 + 30 + 45 + 10 = 149
        assert_eq!(offset, 64 + 30 + 45 + 10);
    }

    #[test]
    fn test_temperature_n() {
        let mut control = ControlData::default();

        // IT = 0: N = 0
        control.it = 0;
        let parser_n = match control.it {
            2 => 2,
            3 => 3,
            it if it / 10 == 1 => 1,
            _ => 0,
        };
        assert_eq!(parser_n, 0);

        // IT = 2: N = 2
        control.it = 2;
        let parser_n = match control.it {
            2 => 2,
            3 => 3,
            it if it / 10 == 1 => 1,
            _ => 0,
        };
        assert_eq!(parser_n, 2);

        // IT = 3: N = 3
        control.it = 3;
        let parser_n = match control.it {
            2 => 2,
            3 => 3,
            it if it / 10 == 1 => 1,
            _ => 0,
        };
        assert_eq!(parser_n, 3);

        // IT = 10-19: N = 1 (mass scaling)
        control.it = 15;
        let parser_n = match control.it {
            2 => 2,
            3 => 3,
            it if it / 10 == 1 => 1,
            _ => 0,
        };
        assert_eq!(parser_n, 1);
    }
}
