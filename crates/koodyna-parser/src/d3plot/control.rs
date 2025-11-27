//! Control data structures and parsing for d3plot files.
//!
//! Ported from references_cpp/data/ControlData.cpp and
//! references_cpp/parsers/ControlDataParser.cpp
//!
//! The control data occupies the first 64+ words of a d3plot file and
//! contains metadata about the model and output configuration.

use crate::binary::BinaryReader;
use crate::error::ParseResult;
use serde::{Deserialize, Serialize};
use tracing::debug;

use super::word_addr;

/// Control data from d3plot file header.
///
/// This structure contains all the control parameters that describe
/// the model dimensions, element counts, and output configuration.
///
/// Field names follow LS-DYNA conventions (all caps).
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct ControlData {
    // === Basic dimensions ===
    /// Number of dimensions (typically 4 for 3D with rotations)
    pub ndim: i32,
    /// Number of nodes
    pub numnp: i32,
    /// Analysis code flag (2=explicit, 6=implicit)
    pub icode: i32,
    /// Number of global variables per state
    pub nglbv: i32,

    // === Output flags ===
    /// Temperature output flag
    pub it: i32,
    /// Displacement output flag (1=output, 0=no output)
    pub iu: i32,
    /// Velocity output flag
    pub iv: i32,
    /// Acceleration output flag
    pub ia: i32,

    // === Solid elements ===
    /// Number of 8-node solid elements
    pub nel8: i32,
    /// Number of solid element materials
    pub nummat8: i32,
    /// ??? (undocumented)
    pub numds: i32,
    /// ??? (undocumented)
    pub numst: i32,
    /// Number of values per solid element
    pub nv3d: i32,

    // === Beam elements ===
    /// Number of 2-node beam elements
    pub nel2: i32,
    /// Number of beam materials
    pub nummat2: i32,
    /// Number of values per beam element
    pub nv1d: i32,

    // === Shell elements ===
    /// Number of 4-node shell elements
    pub nel4: i32,
    /// Number of shell materials
    pub nummat4: i32,
    /// Number of values per shell element
    pub nv2d: i32,

    // === Integration point history ===
    /// Extra integration point history variables (solids)
    pub neiph: i32,
    /// Extra integration point history variables (shells)
    pub neips: i32,
    /// Maximum number of integration points
    pub maxint: i32,

    // === SPH ===
    /// Number of SPH nodes (also EDLOPT)
    pub nmsph: i32,
    /// Number of SPH materials
    pub ngpsph: i32,

    // === Other element types ===
    /// NARBS flag (controls additional data sections)
    pub narbs: i32,
    /// Number of thick shell elements
    pub nelt: i32,
    /// Number of thick shell materials
    pub nummatt: i32,
    /// Number of values per thick shell
    pub nv3dt: i32,

    // === Shell output flags ===
    /// Shell output flags [4]
    /// - IOSHL[0]: 1=shell stress output
    /// - IOSHL[1]: 1=shell plastic strain output
    /// - IOSHL[2]: 1=shell force resultants output
    /// - IOSHL[3]: 1=shell thickness/strain output
    pub ioshl: [i32; 4],

    /// Solid output flags [2]
    /// - IOSOL[0]: 1=solid stress output
    /// - IOSOL[1]: 1=solid plastic strain output
    pub iosol: [i32; 2],

    // === Misc control words (48-57) ===
    /// ALE material flag
    pub ialemat: i32,
    /// CFD nodal values flag
    pub ncfdv1: i32,
    /// CFD element values flag
    pub ncfdv2: i32,
    /// Adaptive remeshing flag
    pub nadapt: i32,
    /// Total number of materials
    pub nmmat: i32,
    /// Number of ALE fluid groups
    pub numfluid: i32,
    /// Node numbering flag
    pub inn: i32,
    /// Airbag particle flag
    pub npefg: i32,
    /// Time step (for reference)
    pub dt: f64,
    /// IDTDT flag (encodes multiple options)
    pub idtdt: i32,
    /// Number of extra words beyond 64
    pub extra: i32,

    // === Extended control words (64-81, when EXTRA > 0) ===
    /// Number of 20-node solid hexahedron elements
    pub nel20: i32,
    /// Number of thermal element variables (NT3D * NEL8)
    pub nt3d: i32,
    /// Number of 27-node solid hexahedron elements
    pub nel27: i32,
    /// Beam history variables per integration point
    pub neipb: i32,
    /// Number of 21-node solid pentahedron elements
    pub nel21p: i32,
    /// Number of 15-node solid tetrahedron elements
    pub nel15t: i32,
    /// Position of internal energy density for solids
    pub soleng: i32,
    /// Number of 20-node solid tetrahedron elements
    pub nel20t: i32,
    /// Number of 40-node solid pentahedron elements
    pub nel40p: i32,
    /// Number of 64-node solid hexahedron elements
    pub nel64: i32,
    /// Higher order element output flag (1=connectivity, 2=full data)
    pub quadr: i32,
    /// Cubic element output flag
    pub cubic: i32,
    /// Position of internal energy for thick shells
    pub tsheng: i32,
    /// Number of post branches
    pub nbranch: i32,
    /// Contact penetration output flag (0/1/2)
    pub penout: i32,
    /// Contact energy density output flag (0/1)
    pub engout: i32,
    /// Position of internal energy for beam elements
    pub bemeng: i32,
    /// Kinetic energy density node scalar flag (0/1)
    pub kineng: i32,

    // === Derived values ===
    /// Modal data option (derived from MAXINT sign)
    pub mdlopt: i32,
    /// Strain output flag (derived from IDTDT)
    pub istrn: i32,
    /// Node data length per state (derived)
    pub nnd: i32,
    /// Element data length per state (derived)
    pub enn: i32,
    /// Deletion data length per state (derived from MDLOPT)
    pub delnn: i32,
}

impl ControlData {
    /// Parse control data from a BinaryReader
    pub fn parse(reader: &mut BinaryReader) -> ParseResult<Self> {
        let mut cd = ControlData::default();

        // Read basic dimensions (words 15-22)
        cd.ndim = reader.read_i32(word_addr::NDIM)?;
        cd.numnp = reader.read_i32(word_addr::NUMNP)?;
        cd.icode = reader.read_i32(word_addr::ICODE)?;
        cd.nglbv = reader.read_i32(word_addr::NGLBV)?;

        cd.it = reader.read_i32(word_addr::IT)?;
        cd.iu = reader.read_i32(word_addr::IU)?;
        cd.iv = reader.read_i32(word_addr::IV)?;
        cd.ia = reader.read_i32(word_addr::IA)?;

        // Read element and material counts (words 23-33)
        cd.nel8 = reader.read_i32(word_addr::NEL8)?;
        cd.nummat8 = reader.read_i32(word_addr::NUMMAT8)?;
        cd.numds = reader.read_i32(word_addr::NUMDS)?;
        cd.numst = reader.read_i32(word_addr::NUMST)?;
        cd.nv3d = reader.read_i32(word_addr::NV3D)?;
        cd.nel2 = reader.read_i32(word_addr::NEL2)?;
        cd.nummat2 = reader.read_i32(word_addr::NUMMAT2)?;
        cd.nv1d = reader.read_i32(word_addr::NV1D)?;
        cd.nel4 = reader.read_i32(word_addr::NEL4)?;
        cd.nummat4 = reader.read_i32(word_addr::NUMMAT4)?;
        cd.nv2d = reader.read_i32(word_addr::NV2D)?;

        // Read integration point and SPH data (words 34-38)
        cd.neiph = reader.read_i32(word_addr::NEIPH)?;
        cd.neips = reader.read_i32(word_addr::NEIPS)?;
        cd.maxint = reader.read_i32(word_addr::MAXINT)?;
        cd.nmsph = reader.read_i32(word_addr::NMSPH)?;
        cd.ngpsph = reader.read_i32(word_addr::NGPSPH)?;

        // Read other element types (words 39-42)
        cd.narbs = reader.read_i32(word_addr::NARBS)?;
        cd.nelt = reader.read_i32(word_addr::NELT)?;
        cd.nummatt = reader.read_i32(word_addr::NUMMATT)?;
        cd.nv3dt = reader.read_i32(word_addr::NV3DT)?;

        // Read IOSHL raw values (words 43-46)
        let ioshl_raw = [
            reader.read_i32(word_addr::IOSHL1)?,
            reader.read_i32(word_addr::IOSHL2)?,
            reader.read_i32(word_addr::IOSHL3)?,
            reader.read_i32(word_addr::IOSHL4)?,
        ];

        // Convert IOSHL/IOSOL flags
        Self::compute_ioshl(&mut cd, &ioshl_raw);
        Self::compute_iosol(&mut cd, &ioshl_raw);

        // Read remaining fields (words 47-57)
        cd.ialemat = reader.read_i32(word_addr::IALEMAT)?;
        cd.ncfdv1 = reader.read_i32(word_addr::NCFDV1)?;
        cd.ncfdv2 = reader.read_i32(word_addr::NCFDV2)?;
        cd.nadapt = reader.read_i32(word_addr::NADAPT)?;
        cd.nmmat = reader.read_i32(word_addr::NMMAT)?;
        cd.numfluid = reader.read_i32(word_addr::NUMFLUID)?;
        cd.inn = reader.read_i32(word_addr::INN)?;
        cd.npefg = reader.read_i32(word_addr::NPEFG)?;
        cd.dt = reader.read_f64(word_addr::DT)?;
        cd.idtdt = reader.read_i32(word_addr::IDTDT)?;
        cd.extra = reader.read_i32(word_addr::EXTRA)?;

        // Read extended control words if EXTRA > 0 (words 64+)
        if cd.extra > 0 {
            cd.nel20 = reader.read_i32(word_addr::NEL20)?;
            cd.nt3d = reader.read_i32(word_addr::NT3D)?;
            cd.nel27 = reader.read_i32(word_addr::NEL27)?;
            cd.neipb = reader.read_i32(word_addr::NEIPB)?;
            cd.nel21p = reader.read_i32(word_addr::NEL21P)?;
            cd.nel15t = reader.read_i32(word_addr::NEL15T)?;
            cd.soleng = reader.read_i32(word_addr::SOLENG)?;
            cd.nel20t = reader.read_i32(word_addr::NEL20T)?;
            cd.nel40p = reader.read_i32(word_addr::NEL40P)?;
            cd.nel64 = reader.read_i32(word_addr::NEL64)?;
            cd.quadr = reader.read_i32(word_addr::QUADR)?;
            cd.cubic = reader.read_i32(word_addr::CUBIC)?;
            cd.tsheng = reader.read_i32(word_addr::TSHENG)?;
            cd.nbranch = reader.read_i32(word_addr::NBRANCH)?;
            cd.penout = reader.read_i32(word_addr::PENOUT)?;
            cd.engout = reader.read_i32(word_addr::ENGOUT)?;
            cd.bemeng = reader.read_i32(word_addr::BEMENG)?;
            cd.kineng = reader.read_i32(word_addr::KINENG)?;
        }

        // Compute derived values
        cd.compute_derived_values();

        debug!(
            "Control data parsed: numnp={}, nel8={}, nel4={}, nel2={}",
            cd.numnp, cd.nel8, cd.nel4, cd.nel2
        );

        Ok(cd)
    }

    /// Compute IOSHL flags from raw values.
    ///
    /// Based on ls-dyna_database.txt lines 344-356:
    /// - 1000 → flag is enabled (1)
    /// - other → flag is disabled (0)
    fn compute_ioshl(cd: &mut ControlData, ioshl_raw: &[i32; 4]) {
        for i in 0..4 {
            cd.ioshl[i] = if ioshl_raw[i] == 1000 { 1 } else { 0 };
        }
    }

    /// Compute IOSOL flags from raw values.
    ///
    /// Based on ls-dyna_database.txt lines 344-352:
    /// - 1000 or 999 → flag is enabled (1)
    /// - other → flag is disabled (0)
    fn compute_iosol(cd: &mut ControlData, ioshl_raw: &[i32; 4]) {
        for i in 0..2 {
            cd.iosol[i] = if ioshl_raw[i] == 1000 || ioshl_raw[i] == 999 {
                1
            } else {
                0
            };
        }
    }

    /// Compute derived values (MDLOPT, ISTRN, NND, ENN).
    ///
    /// These values are computed from the raw control data fields
    /// according to LS-DYNA documentation.
    pub fn compute_derived_values(&mut self) {
        // Compute MDLOPT from MAXINT sign (ls-dyna_database.txt lines 312-320)
        // MAXINT encoding:
        // - >= 0: MDLOPT = 0, MAXINT unchanged
        // - < -10000: MDLOPT = 2, MAXINT = |MAXINT| - 10000
        // - < 0 and >= -10000: MDLOPT = 1, MAXINT = |MAXINT|
        if self.maxint >= 0 {
            self.mdlopt = 0;
        } else if self.maxint < -10000 {
            self.mdlopt = 2;
            self.maxint = self.maxint.abs() - 10000;
        } else {
            self.mdlopt = 1;
            self.maxint = self.maxint.abs();
        }

        // Compute ISTRN (ls-dyna_database.txt lines 432-450)
        if self.idtdt >= 100 {
            // Extract digit from IDTDT
            self.istrn = (self.idtdt / 10000) % 10;
        } else {
            self.istrn = 0;

            // Check based on NV2D
            if self.nv2d > 0 {
                let computed = self.nv2d
                    - self.maxint * (6 * self.ioshl[0] + self.ioshl[1] + self.neips)
                    - 8 * self.ioshl[2]
                    - 4 * self.ioshl[3];
                if computed / 12 == 1 {
                    self.istrn = 1;
                }
            }
            // Also check based on NV3D
            else if self.nv3d > 0 && self.nv3dt != 0 && self.neiph >= 6 {
                self.istrn = 1;
            }
        }

        // Compute NND (ls-dyna_database.txt line 1838)
        // NND = ((IT+N)+effective_ndim*(IU+IV+IA))*NUMNP
        // ls-dyna_database.txt lines 230-231:
        // "If 4 then element connectivities are unpacked in the DYNA3D database and NDIM is reset to 3."
        // NDIM=4 means unpacked connectivity format, but actual dimensions is 3
        // NDIM=5,7 means MATTYP array present, actual dimensions is still 3
        let n = match self.it {
            2 => 2,         // node temperature and flux
            3 => 3,         // 3 temperatures per node
            _ if self.it / 10 == 1 => 1, // mass scaling
            _ => 0,
        };
        let effective_ndim = if self.ndim == 4 || self.ndim == 5 || self.ndim == 7 {
            3
        } else {
            self.ndim
        };
        self.nnd = ((self.it + n) + effective_ndim * (self.iu + self.iv + self.ia)) * self.numnp;

        // Compute ENN (ls-dyna_database.txt lines 1868-1869)
        // ENN = |NEL8|*NV3D + NELT*NV3DT + NEL2*NV1D + NEL4*NV2D + NMSPH*NUM_SPH_VARS
        let num_sph_vars = 0; // SPH variables (not commonly used)
        self.enn = self.nel8.abs() * self.nv3d
            + self.nelt * self.nv3dt
            + self.nel2 * self.nv1d
            + self.nel4 * self.nv2d
            + self.nmsph * num_sph_vars;

        // Compute DELNN (ls-dyna_database.txt lines 2076-2082)
        // Element deletion data: if MDLOPT > 0
        // MDLOPT=1: NUMNP floating point values
        // MDLOPT=2: (|NEL8| + NELT + NEL4 + NEL2) floating point values
        self.delnn = match self.mdlopt {
            1 => self.numnp,
            2 => self.nel8.abs() + self.nelt + self.nel4 + self.nel2,
            _ => 0,
        };
    }

    // === Convenience methods ===

    /// Check if displacement output is enabled
    pub fn has_displacement(&self) -> bool {
        self.iu != 0
    }

    /// Check if velocity output is enabled
    pub fn has_velocity(&self) -> bool {
        self.iv != 0
    }

    /// Check if acceleration output is enabled
    pub fn has_acceleration(&self) -> bool {
        self.ia != 0
    }

    /// Check if temperature output is enabled
    pub fn has_temperature(&self) -> bool {
        self.it != 0
    }

    /// Get the total number of elements (including higher-order elements)
    pub fn total_elements(&self) -> i32 {
        self.nel8.abs()
            + self.nel4
            + self.nel2
            + self.nelt
            + self.nmsph
            + self.nel20
            + self.nel27
            + self.nel21p
            + self.nel15t
            + self.nel20t
            + self.nel40p
            + self.nel64
    }

    /// Get the total number of standard elements (excluding higher-order)
    pub fn total_standard_elements(&self) -> i32 {
        self.nel8.abs() + self.nel4 + self.nel2 + self.nelt + self.nmsph
    }

    /// Get the total number of higher-order elements
    pub fn total_higher_order_elements(&self) -> i32 {
        self.nel20 + self.nel27 + self.nel21p + self.nel15t + self.nel20t + self.nel40p + self.nel64
    }

    /// Get the total number of materials
    pub fn total_materials(&self) -> i32 {
        self.nummat8 + self.nummat4 + self.nummat2 + self.nummatt + self.ngpsph
    }

    /// Check if model has solid elements (8-node or 10-node)
    pub fn has_solids(&self) -> bool {
        self.nel8 != 0
    }

    /// Check if model has higher-order solid elements
    pub fn has_higher_order_solids(&self) -> bool {
        self.nel20 > 0
            || self.nel27 > 0
            || self.nel21p > 0
            || self.nel15t > 0
            || self.nel20t > 0
            || self.nel40p > 0
            || self.nel64 > 0
    }

    /// Check if model has shell elements
    pub fn has_shells(&self) -> bool {
        self.nel4 > 0
    }

    /// Check if model has beam elements
    pub fn has_beams(&self) -> bool {
        self.nel2 > 0
    }

    /// Check if model has thick shell elements
    pub fn has_thick_shells(&self) -> bool {
        self.nelt > 0
    }

    /// Check if model has SPH particles
    pub fn has_sph(&self) -> bool {
        self.nmsph > 0
    }

    /// Check if NARBS section is present
    pub fn has_narbs(&self) -> bool {
        self.narbs != 0
    }

    /// Check if thermal data output is enabled
    pub fn has_thermal_data(&self) -> bool {
        self.nt3d > 0
    }

    /// Check if contact penetration output is enabled
    pub fn has_contact_penetration(&self) -> bool {
        self.penout > 0
    }

    /// Check if contact energy density output is enabled
    pub fn has_contact_energy(&self) -> bool {
        self.engout > 0
    }

    /// Check if kinetic energy density output is enabled
    pub fn has_kinetic_energy(&self) -> bool {
        self.kineng > 0
    }

    /// Get the number of coordinate dimensions for nodes.
    ///
    /// LS-DYNA always stores 3 coordinates (x,y,z) for each node,
    /// regardless of the NDIM flag value.
    pub fn dimensions(&self) -> i32 {
        // Node coordinates are always 3D (x, y, z)
        3
    }

    /// Get the raw NDIM flag value.
    pub fn ndim_flag(&self) -> i32 {
        self.ndim
    }

    /// Check if MATTYP section is present in geometry data.
    ///
    /// NDIM encoding (ls-dyna_database.txt lines 227-238):
    /// - 3 = 2D analysis, no MATTYP
    /// - 4 = 3D analysis, no MATTYP
    /// - 5 = MATTYP section present
    /// - 7 = MATTYP section present + rigid body flag
    /// - 8 = rigid body motion data at end of state
    /// - 9 = rigid road surface data included
    pub fn has_mattyp(&self) -> bool {
        self.ndim == 5 || self.ndim == 7
    }

    /// Check if rigid body motion data is included at end of each state.
    ///
    /// Returns true if NDIM is 8 or 9.
    pub fn has_rigid_body_motion(&self) -> bool {
        self.ndim == 8 || self.ndim == 9
    }

    /// Check if rigid road surface data is included.
    ///
    /// Returns true if NDIM is 9.
    pub fn has_rigid_road_surface(&self) -> bool {
        self.ndim == 9
    }

    /// Get the geometry start offset (in words).
    ///
    /// Geometry data starts at word 64 + EXTRA.
    pub fn geometry_start_offset(&self) -> usize {
        64 + self.extra.max(0) as usize
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_compute_mdlopt() {
        let mut cd = ControlData::default();

        // Test MDLOPT = 0 case
        cd.maxint = 3;
        cd.compute_derived_values();
        assert_eq!(cd.mdlopt, 0);
        assert_eq!(cd.maxint, 3);

        // Test MDLOPT = 1 case
        cd.maxint = -5;
        cd.compute_derived_values();
        assert_eq!(cd.mdlopt, 1);
        assert_eq!(cd.maxint, 5);

        // Test MDLOPT = 2 case
        cd.maxint = -10003;
        cd.compute_derived_values();
        assert_eq!(cd.mdlopt, 2);
        assert_eq!(cd.maxint, 3);
    }

    #[test]
    fn test_flags() {
        let mut cd = ControlData::default();
        cd.iu = 1;
        cd.iv = 1;
        cd.ia = 0;
        cd.nel8 = 100;
        cd.nel4 = 200;

        assert!(cd.has_displacement());
        assert!(cd.has_velocity());
        assert!(!cd.has_acceleration());
        assert!(cd.has_solids());
        assert!(cd.has_shells());
    }

    #[test]
    fn test_ioshl_computation() {
        let mut cd = ControlData::default();
        let ioshl_raw = [1000, 1000, 0, 1000];

        ControlData::compute_ioshl(&mut cd, &ioshl_raw);

        assert_eq!(cd.ioshl[0], 1); // Shell stress output enabled
        assert_eq!(cd.ioshl[1], 1); // Shell plastic strain enabled
        assert_eq!(cd.ioshl[2], 0); // Shell force resultants disabled
        assert_eq!(cd.ioshl[3], 1); // Shell thickness enabled
    }

    #[test]
    fn test_iosol_computation() {
        let mut cd = ControlData::default();
        let ioshl_raw = [999, 1000, 0, 0];

        ControlData::compute_iosol(&mut cd, &ioshl_raw);

        assert_eq!(cd.iosol[0], 1); // 999 means enabled
        assert_eq!(cd.iosol[1], 1); // 1000 means enabled
    }

    #[test]
    fn test_total_elements() {
        let mut cd = ControlData::default();
        cd.nel8 = 100;
        cd.nel4 = 200;
        cd.nel2 = 50;
        cd.nelt = 10;
        cd.nmsph = 5;

        assert_eq!(cd.total_elements(), 365);

        // Test with negative NEL8 (10-node solids)
        cd.nel8 = -100;
        assert_eq!(cd.total_elements(), 365);
    }

    #[test]
    fn test_total_materials() {
        let mut cd = ControlData::default();
        cd.nummat8 = 5;
        cd.nummat4 = 10;
        cd.nummat2 = 2;
        cd.nummatt = 1;
        cd.ngpsph = 0;

        assert_eq!(cd.total_materials(), 18);
    }

    #[test]
    fn test_dimensions() {
        let mut cd = ControlData::default();

        // dimensions() always returns 3 (x, y, z coordinates)
        cd.ndim = 3;
        assert_eq!(cd.dimensions(), 3);

        cd.ndim = 4;
        assert_eq!(cd.dimensions(), 3);

        cd.ndim = 5;
        assert_eq!(cd.dimensions(), 3);
    }

    #[test]
    fn test_ndim_flags() {
        let mut cd = ControlData::default();

        // Test MATTYP flags (NDIM = 5 or 7)
        cd.ndim = 4;
        assert!(!cd.has_mattyp());
        assert!(!cd.has_rigid_body_motion());
        assert!(!cd.has_rigid_road_surface());

        cd.ndim = 5;
        assert!(cd.has_mattyp());
        assert!(!cd.has_rigid_body_motion());

        cd.ndim = 7;
        assert!(cd.has_mattyp());
        assert!(!cd.has_rigid_body_motion());

        // Test rigid body motion flags (NDIM = 8 or 9)
        cd.ndim = 8;
        assert!(!cd.has_mattyp());
        assert!(cd.has_rigid_body_motion());
        assert!(!cd.has_rigid_road_surface());

        cd.ndim = 9;
        assert!(cd.has_rigid_body_motion());
        assert!(cd.has_rigid_road_surface());
    }

    #[test]
    fn test_geometry_start_offset() {
        let mut cd = ControlData::default();

        cd.extra = 0;
        assert_eq!(cd.geometry_start_offset(), 64);

        cd.extra = 64;
        assert_eq!(cd.geometry_start_offset(), 128);

        // Negative EXTRA should be treated as 0
        cd.extra = -1;
        assert_eq!(cd.geometry_start_offset(), 64);
    }

    #[test]
    fn test_element_type_flags() {
        let mut cd = ControlData::default();

        // All zero
        assert!(!cd.has_solids());
        assert!(!cd.has_shells());
        assert!(!cd.has_beams());
        assert!(!cd.has_thick_shells());
        assert!(!cd.has_sph());

        // Set values
        cd.nel8 = 1;
        cd.nel4 = 1;
        cd.nel2 = 1;
        cd.nelt = 1;
        cd.nmsph = 1;

        assert!(cd.has_solids());
        assert!(cd.has_shells());
        assert!(cd.has_beams());
        assert!(cd.has_thick_shells());
        assert!(cd.has_sph());

        // Negative NEL8 still counts as having solids
        cd.nel8 = -10;
        assert!(cd.has_solids());
    }

    #[test]
    fn test_narbs_flag() {
        let mut cd = ControlData::default();

        assert!(!cd.has_narbs());

        cd.narbs = 100;
        assert!(cd.has_narbs());
    }

    #[test]
    fn test_nnd_computation() {
        let mut cd = ControlData::default();
        cd.numnp = 100;
        cd.ndim = 4; // NDIM=4,5,7 means effective_ndim=3
        cd.it = 0;
        cd.iu = 1;
        cd.iv = 1;
        cd.ia = 0;

        cd.compute_derived_values();

        // NND = ((IT+N) + effective_ndim*(IU+IV+IA)) * NUMNP
        // NDIM=4 → effective_ndim=3
        // N = 0 for IT=0
        // NND = (0 + 3*(1+1+0)) * 100 = 600
        assert_eq!(cd.nnd, 600);
    }

    #[test]
    fn test_enn_computation() {
        let mut cd = ControlData::default();
        cd.nel8 = 10;
        cd.nv3d = 7;
        cd.nel4 = 20;
        cd.nv2d = 33;
        cd.nel2 = 5;
        cd.nv1d = 6;
        cd.nelt = 2;
        cd.nv3dt = 21;

        cd.compute_derived_values();

        // ENN = |NEL8|*NV3D + NELT*NV3DT + NEL2*NV1D + NEL4*NV2D
        // ENN = 10*7 + 2*21 + 5*6 + 20*33 = 70 + 42 + 30 + 660 = 802
        assert_eq!(cd.enn, 802);
    }
}
