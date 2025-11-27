//! Main D3plot reader class.
//!
//! Ported from references_cpp/D3plotReader.cpp
//!
//! This is the main entry point for reading d3plot files.

use crate::binary::{BinaryReader, FileFormat};
use crate::error::ParseResult;
use koodyna_core::mesh::Mesh;
use std::path::Path;
use tracing::{debug, info};

use super::control::ControlData;
use super::family::FileFamily;
use super::geometry::GeometryParser;
use super::state::{StateData, StateParser};

/// Reader for LS-DYNA d3plot binary result files.
///
/// # Example
///
/// ```ignore
/// use koodyna_parser::D3plotReader;
///
/// let mut reader = D3plotReader::open("model/d3plot")?;
///
/// // Get file info
/// let format = reader.format();
/// println!("Version: {}", format.version);
///
/// // Read mesh (geometry)
/// let mesh = reader.read_mesh()?;
/// println!("Nodes: {}", mesh.node_count());
///
/// // Read all states (time-dependent data)
/// let states = reader.read_all_states()?;
/// println!("States: {}", states.len());
/// ```
pub struct D3plotReader {
    /// Binary reader for the base file
    reader: BinaryReader,
    /// Control data (file header)
    control: ControlData,
    /// File family (base + continuation files)
    family: FileFamily,
    /// File format info
    format: FileFormat,
    /// Current word address (for sequential reading)
    current_word: usize,
}

impl D3plotReader {
    /// Open a d3plot file.
    ///
    /// This will:
    /// 1. Open the base file
    /// 2. Detect the file format (precision, endianness)
    /// 3. Parse the control data
    /// 4. Discover continuation files (d3plot01, d3plot02, etc.)
    pub fn open<P: AsRef<Path>>(path: P) -> ParseResult<Self> {
        let path = path.as_ref();
        info!("Opening d3plot: {}", path.display());

        // Open the base file and detect format
        let mut reader = BinaryReader::open(path)?;

        // Parse control data
        let control = ControlData::parse(&mut reader)?;

        // Get file format
        let format = reader.format();

        // Discover file family
        let family = FileFamily::discover(path);

        info!(
            "d3plot opened: {} files, {} nodes, {} elements",
            family.file_count(),
            control.numnp,
            control.total_elements()
        );

        Ok(Self {
            reader,
            control,
            family,
            format,
            current_word: 0,
        })
    }

    /// Create a D3plotReader from an in-memory byte buffer.
    ///
    /// This is useful for WASM where file system access is not available.
    /// Note: This only supports single-file d3plots (no continuation files).
    pub fn from_bytes(data: Vec<u8>) -> ParseResult<Self> {
        info!("Creating D3plotReader from {} bytes", data.len());

        // Create reader from bytes
        let mut reader = BinaryReader::from_bytes(data)?;

        // Parse control data
        let control = ControlData::parse(&mut reader)?;

        // Get file format
        let format = reader.format();

        // No file family for in-memory data
        let family = FileFamily::empty();

        info!(
            "d3plot from bytes: {} nodes, {} elements",
            control.numnp,
            control.total_elements()
        );

        Ok(Self {
            reader,
            control,
            family,
            format,
            current_word: 0,
        })
    }

    /// Get the file format information.
    pub fn format(&self) -> &FileFormat {
        &self.format
    }

    /// Get the control data.
    pub fn control(&self) -> &ControlData {
        &self.control
    }

    /// Get the file family.
    pub fn family(&self) -> &FileFamily {
        &self.family
    }

    /// Get the number of nodes.
    pub fn node_count(&self) -> usize {
        self.control.numnp as usize
    }

    /// Get the number of solid elements.
    pub fn solid_count(&self) -> usize {
        self.control.nel8.unsigned_abs() as usize
    }

    /// Get the number of shell elements.
    pub fn shell_count(&self) -> usize {
        self.control.nel4 as usize
    }

    /// Get the number of beam elements.
    pub fn beam_count(&self) -> usize {
        self.control.nel2 as usize
    }

    /// Read the mesh (geometry) from the d3plot file.
    ///
    /// This reads:
    /// - Node coordinates
    /// - Element connectivity (solids, shells, beams, thick shells)
    /// - Part information (derived from material IDs)
    ///
    /// The mesh represents the initial (undeformed) geometry.
    pub fn read_mesh(&mut self) -> ParseResult<Mesh> {
        let mut parser = GeometryParser::new(&mut self.reader, &self.control);
        parser.parse()
    }

    /// Read all state data from all files in the family.
    ///
    /// This reads time-dependent data for all timesteps across
    /// all files in the d3plot family.
    pub fn read_all_states(&mut self) -> ParseResult<Vec<StateData>> {
        let mut all_states = Vec::new();

        info!(
            "Reading states from {} file(s)",
            self.family.file_count()
        );

        // Collect file paths first to avoid borrow conflict
        let file_paths: Vec<_> = self.family.files().map(|p| p.to_path_buf()).collect();
        let file_count = file_paths.len();

        for (file_idx, file_path) in file_paths.iter().enumerate() {
            debug!(
                "[{}/{}] Reading: {}",
                file_idx + 1,
                file_count,
                file_path.display()
            );

            let states = if file_idx == 0 {
                // Base file - use existing reader
                self.read_states_from_base()?
            } else {
                // Continuation file - open with known format
                self.read_states_from_family(file_path)?
            };

            debug!("  Found {} states", states.len());
            all_states.extend(states);
        }

        info!(
            "Completed: {} total states loaded",
            all_states.len()
        );

        Ok(all_states)
    }

    /// Read states from the base file.
    fn read_states_from_base(&mut self) -> ParseResult<Vec<StateData>> {
        let mut parser = StateParser::new(&mut self.reader, &self.control);
        parser.parse_all()
    }

    /// Read states from a continuation (family) file.
    ///
    /// Family files contain only state data, starting from word 0.
    fn read_states_from_family(&mut self, path: &Path) -> ParseResult<Vec<StateData>> {
        let mut reader =
            BinaryReader::open_family(path, self.format.precision, self.format.endian)?;

        // Family files have state data starting at offset 0
        let mut parser = StateParser::new_for_family(&mut reader, &self.control);
        parser.parse_all()
    }

    /// Get the time values for all states.
    ///
    /// This is a convenience method that reads all states and extracts
    /// just the time values.
    pub fn get_time_values(&mut self) -> ParseResult<Vec<f64>> {
        let states = self.read_all_states()?;
        Ok(states.into_iter().map(|s| s.time).collect())
    }

    /// Read states from an in-memory continuation file buffer.
    ///
    /// This is used in WASM to load states from family files that are
    /// provided as byte buffers.
    pub fn read_states_from_family_bytes(&self, data: Vec<u8>) -> ParseResult<Vec<StateData>> {
        use crate::binary::BinaryReader;

        let mut reader =
            BinaryReader::from_bytes_with_format(data, self.format.precision, self.format.endian)?;

        // Family files have state data starting at offset 0
        let mut parser = StateParser::new_for_family(&mut reader, &self.control);
        parser.parse_all()
    }
}

/// Builder for creating D3plotReader with custom options.
#[derive(Debug)]
pub struct D3plotReaderBuilder {
    path: std::path::PathBuf,
    lazy_load: bool,
}

impl D3plotReaderBuilder {
    /// Create a new builder for the given path.
    pub fn new<P: AsRef<Path>>(path: P) -> Self {
        Self {
            path: path.as_ref().to_path_buf(),
            lazy_load: false,
        }
    }

    /// Enable lazy loading (don't read geometry until needed).
    pub fn lazy_load(mut self, lazy: bool) -> Self {
        self.lazy_load = lazy;
        self
    }

    /// Build the D3plotReader.
    pub fn build(self) -> ParseResult<D3plotReader> {
        D3plotReader::open(&self.path)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    // Note: These tests require actual d3plot files to run
    // They are marked as ignored by default

    #[test]
    #[ignore]
    fn test_open_d3plot() {
        let reader = D3plotReader::open("test_data/d3plot").unwrap();
        assert!(reader.node_count() > 0);
    }
}
