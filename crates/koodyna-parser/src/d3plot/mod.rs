//! D3plot file parser module
//!
//! This module provides parsers for LS-DYNA d3plot binary result files.
//!
//! ## File Structure
//!
//! A d3plot file consists of:
//! 1. Control Data (64+ words) - File metadata and dimensions
//! 2. Geometry Data - Nodes, elements, parts
//! 3. State Data - Time-dependent results (repeated for each timestep)
//!
//! ## Usage
//!
//! ```ignore
//! use koodyna_parser::d3plot::D3plotReader;
//!
//! let mut reader = D3plotReader::open("model.d3plot")?;
//! let mesh = reader.read_mesh()?;
//! let states = reader.read_all_states()?;
//! ```

mod control;
mod family;
mod geometry;
mod narbs;
mod reader;
mod state;

pub use control::ControlData;
pub use family::FileFamily;
pub use geometry::GeometryParser;
pub use narbs::{ElementType, NarbsData, NarbsParser};
pub use reader::D3plotReader;
pub use state::{
    ShellResultants, ShellStress, SolidStrain, SolidStress, StateData, StateParser,
};

/// Word address constants for d3plot control data
///
/// Based on LS-DYNA Database Binary Output documentation
pub mod word_addr {
    // Title (words 0-9): 10 words = 40 characters (single) or 80 chars (double)
    pub const TITLE_START: usize = 0;
    pub const TITLE_LENGTH: usize = 10;

    // Run time (words 10-12)
    pub const RUNTIME_START: usize = 10;

    // File type and version (word 14)
    pub const FILETYPE: usize = 14;

    // Control words (words 15-63)
    pub const NDIM: usize = 15; // Number of dimensions (4 for 3D)
    pub const NUMNP: usize = 16; // Number of nodes
    pub const ICODE: usize = 17; // Analysis code flag
    pub const NGLBV: usize = 18; // Number of global variables

    pub const IT: usize = 19; // Temperature flag
    pub const IU: usize = 20; // Displacement flag
    pub const IV: usize = 21; // Velocity flag
    pub const IA: usize = 22; // Acceleration flag

    pub const NEL8: usize = 23; // Number of 8-node solid elements
    pub const NUMMAT8: usize = 24; // Number of solid materials
    pub const NUMDS: usize = 25; // ??? (undocumented)
    pub const NUMST: usize = 26; // ??? (undocumented)
    pub const NV3D: usize = 27; // Number of values per solid element
    pub const NEL2: usize = 28; // Number of 2-node beam elements
    pub const NUMMAT2: usize = 29; // Number of beam materials
    pub const NV1D: usize = 30; // Number of values per beam element
    pub const NEL4: usize = 31; // Number of 4-node shell elements
    pub const NUMMAT4: usize = 32; // Number of shell materials
    pub const NV2D: usize = 33; // Number of values per shell element

    pub const NEIPH: usize = 34; // Extra integration point history (solids)
    pub const NEIPS: usize = 35; // Extra integration point history (shells)
    pub const MAXINT: usize = 36; // Maximum number of integration points
    pub const NMSPH: usize = 37; // Number of SPH nodes (or EDLOPT)
    pub const NGPSPH: usize = 38; // Number of SPH materials

    pub const NARBS: usize = 39; // NARBS flag
    pub const NELT: usize = 40; // Number of thick shell elements
    pub const NUMMATT: usize = 41; // Number of thick shell materials
    pub const NV3DT: usize = 42; // Number of values per thick shell

    pub const IOSHL1: usize = 43; // Shell output flag 1
    pub const IOSHL2: usize = 44; // Shell output flag 2
    pub const IOSHL3: usize = 45; // Shell output flag 3
    pub const IOSHL4: usize = 46; // Shell output flag 4

    pub const IALEMAT: usize = 47; // ALE material flag

    // More control words (words 48-57)
    pub const NCFDV1: usize = 48; // CFD nodal values (pressure, etc.)
    pub const NCFDV2: usize = 49; // CFD element values
    pub const NADAPT: usize = 50; // Adaptive remeshing flag
    pub const NMMAT: usize = 51; // Total number of materials
    pub const NUMFLUID: usize = 52; // Total number of ALE fluid groups
    pub const INN: usize = 53; // Node numbering flag
    pub const NPEFG: usize = 54; // Airbag particles flag (NPEFG > 0)
    pub const DT: usize = 55; // Time step (as float) - but often 0 or other meaning
    pub const IDTDT: usize = 56; // IDTDT flag
    pub const EXTRA: usize = 57; // Additional number of control words (ls-dyna_database.txt line 436)
                                 // If EXTRA > 0, there are EXTRA control words after the first 64 words

    // Words 58-63 used by D3THDT and INTFOR
    pub const NSTP: usize = 58; // Number of SPH element blocks (d3thdt)
    pub const IFLAGD: usize = 59; // Number of node blocks + 1000 flag (d3thdt)
    pub const NSTH: usize = 60; // Number of solid element blocks (d3thdt)
    pub const NSTB: usize = 61; // Number of beam element blocks (d3thdt)
    pub const NSTS: usize = 62; // Number of shell element blocks (d3thdt)
    pub const NSTT: usize = 63; // Number of thick shell element blocks (d3thdt)

    // Extended control words (words 64+, when EXTRA > 0)
    // ls-dyna_database.txt: "If (EXTRA > 0) Extra control words are written after the first 64 words"
    pub const NEL20: usize = 64; // Number of 20-node solid hexahedron elements
    pub const NT3D: usize = 65; // Number of thermal element variables
    pub const NEL27: usize = 66; // Number of 27-node solid hexahedron elements
    pub const NEIPB: usize = 67; // Beam history variables per integration point
    pub const NEL21P: usize = 68; // Number of 21-node solid pentahedron elements
    pub const NEL15T: usize = 69; // Number of 15-node solid tetrahedron elements
    pub const SOLENG: usize = 70; // Position of internal energy density for solids
    pub const NEL20T: usize = 71; // Number of 20-node solid tetrahedron elements
    pub const NEL40P: usize = 72; // Number of 40-node solid pentahedron elements
    pub const NEL64: usize = 73; // Number of 64-node solid hexahedron elements
    pub const QUADR: usize = 74; // Higher order element output flag
    pub const CUBIC: usize = 75; // Cubic element output flag
    pub const TSHENG: usize = 76; // Position of internal energy for thick shells
    pub const NBRANCH: usize = 77; // Number of post branches
    pub const PENOUT: usize = 78; // Contact penetration output flag (0/1/2)
    pub const ENGOUT: usize = 79; // Contact energy density output flag (0/1)
    pub const BEMENG: usize = 80; // Position of internal energy for beam elements
    pub const KINENG: usize = 81; // Kinetic energy density node scalar flag (0/1)
}
