//! Binary file reader for LS-DYNA d3plot files.
//!
//! Ported from references_cpp/core/BinaryReader.cpp
//!
//! This module provides:
//! - Automatic format detection (precision and endianness)
//! - Word-addressed reading (LS-DYNA uses word addresses, not byte addresses)
//! - Support for both single (4-byte) and double (8-byte) precision

use crate::error::{ParseError, ParseResult};
use byteorder::{BigEndian, ByteOrder, LittleEndian};
use std::fs::File;
use std::io::{Cursor, Read, Seek, SeekFrom};
use std::path::Path;
use tracing::{debug, trace};

/// Trait for reading binary data from different sources
pub trait BinarySource: Read + Seek {
    fn size(&self) -> u64;
    fn try_clone_boxed(&self) -> std::io::Result<Box<dyn BinarySource + Send>>;
}

impl BinarySource for File {
    fn size(&self) -> u64 {
        self.metadata().map(|m| m.len()).unwrap_or(0)
    }

    fn try_clone_boxed(&self) -> std::io::Result<Box<dyn BinarySource + Send>> {
        Ok(Box::new(self.try_clone()?))
    }
}

impl BinarySource for Cursor<Vec<u8>> {
    fn size(&self) -> u64 {
        self.get_ref().len() as u64
    }

    fn try_clone_boxed(&self) -> std::io::Result<Box<dyn BinarySource + Send>> {
        Ok(Box::new(Cursor::new(self.get_ref().clone())))
    }
}

/// Byte order of the file
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Endian {
    Little,
    Big,
}

impl Endian {
    /// Get the system's native endianness
    #[cfg(target_endian = "little")]
    pub fn native() -> Self {
        Endian::Little
    }

    #[cfg(target_endian = "big")]
    pub fn native() -> Self {
        Endian::Big
    }
}

/// Floating-point precision of the file
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Precision {
    /// Single precision (4 bytes per word)
    Single,
    /// Double precision (8 bytes per word)
    Double,
}

impl Precision {
    /// Get the word size in bytes
    pub fn word_size(&self) -> usize {
        match self {
            Precision::Single => 4,
            Precision::Double => 8,
        }
    }
}

/// File format information
#[derive(Debug, Clone, Copy)]
pub struct FileFormat {
    pub precision: Precision,
    pub endian: Endian,
    pub word_size: usize,
    pub version: f64,
}

/// Source type for BinaryReader
enum ReaderSource {
    File(File),
    Memory(Cursor<Vec<u8>>),
}

impl Read for ReaderSource {
    fn read(&mut self, buf: &mut [u8]) -> std::io::Result<usize> {
        match self {
            ReaderSource::File(f) => f.read(buf),
            ReaderSource::Memory(c) => c.read(buf),
        }
    }
}

impl Seek for ReaderSource {
    fn seek(&mut self, pos: SeekFrom) -> std::io::Result<u64> {
        match self {
            ReaderSource::File(f) => f.seek(pos),
            ReaderSource::Memory(c) => c.seek(pos),
        }
    }
}

impl ReaderSource {
    fn try_clone(&self) -> std::io::Result<Self> {
        match self {
            ReaderSource::File(f) => Ok(ReaderSource::File(f.try_clone()?)),
            ReaderSource::Memory(c) => Ok(ReaderSource::Memory(Cursor::new(c.get_ref().clone()))),
        }
    }
}

/// Binary reader for LS-DYNA d3plot files.
///
/// This reader handles:
/// - Format detection (single/double precision, little/big endian)
/// - Word-addressed reading (LS-DYNA convention)
/// - Byte swapping when needed
///
/// # Example
///
/// ```ignore
/// let mut reader = BinaryReader::open("model.d3plot")?;
/// let ndim = reader.read_i32(15)?;  // Read NDIM at word 15
/// ```
pub struct BinaryReader {
    source: ReaderSource,
    endian: Endian,
    precision: Precision,
    word_size: usize,
    file_size: u64,
}

impl BinaryReader {
    /// Open a d3plot file and detect its format
    pub fn open<P: AsRef<Path>>(path: P) -> ParseResult<Self> {
        let path = path.as_ref();
        debug!("Opening d3plot file: {}", path.display());

        let file = File::open(path).map_err(|e| {
            if e.kind() == std::io::ErrorKind::NotFound {
                ParseError::Io(e)
            } else {
                ParseError::Io(e)
            }
        })?;

        let file_size = file.metadata()?.len();

        // Minimum size check: at least 64 words of control data
        // For single precision: 64 * 4 = 256 bytes
        // For double precision: 64 * 8 = 512 bytes
        if file_size < 256 {
            return Err(ParseError::InvalidFormat(
                "File too small for valid d3plot".into(),
            ));
        }

        let mut reader = Self {
            source: ReaderSource::File(file),
            endian: Endian::Little,
            precision: Precision::Single,
            word_size: 4,
            file_size,
        };

        reader.detect_format()?;

        debug!(
            "Detected format: {:?} precision, {:?} endian, word_size={}",
            reader.precision, reader.endian, reader.word_size
        );

        Ok(reader)
    }

    /// Create a reader from an in-memory buffer
    ///
    /// This is useful for WASM where file system access is not available.
    pub fn from_bytes(data: Vec<u8>) -> ParseResult<Self> {
        let file_size = data.len() as u64;
        debug!("Creating reader from {} bytes", file_size);

        // Minimum size check
        if file_size < 256 {
            return Err(ParseError::InvalidFormat(
                "Data too small for valid d3plot".into(),
            ));
        }

        let mut reader = Self {
            source: ReaderSource::Memory(Cursor::new(data)),
            endian: Endian::Little,
            precision: Precision::Single,
            word_size: 4,
            file_size,
        };

        reader.detect_format()?;

        debug!(
            "Detected format: {:?} precision, {:?} endian, word_size={}",
            reader.precision, reader.endian, reader.word_size
        );

        Ok(reader)
    }

    /// Create a reader from bytes with known format (for family files in memory)
    pub fn from_bytes_with_format(
        data: Vec<u8>,
        precision: Precision,
        endian: Endian,
    ) -> ParseResult<Self> {
        let file_size = data.len() as u64;
        debug!("Creating reader from {} bytes with known format", file_size);

        Ok(Self {
            source: ReaderSource::Memory(Cursor::new(data)),
            endian,
            precision,
            word_size: precision.word_size(),
            file_size,
        })
    }

    /// Open a family file (d3plot01, d3plot02, etc.) with known format
    ///
    /// Family files don't have control data, so we use the format from the base file.
    pub fn open_family<P: AsRef<Path>>(
        path: P,
        precision: Precision,
        endian: Endian,
    ) -> ParseResult<Self> {
        let path = path.as_ref();
        debug!("Opening family file: {}", path.display());

        let file = File::open(path)?;
        let file_size = file.metadata()?.len();

        Ok(Self {
            source: ReaderSource::File(file),
            endian,
            precision,
            word_size: precision.word_size(),
            file_size,
        })
    }

    /// Detect the file format by reading the version number at word 14
    ///
    /// LS-DYNA stores the version number at word address 14.
    /// Valid versions are typically between 900 and 2000.
    /// We try all 4 combinations: single/double × little/big
    fn detect_format(&mut self) -> ParseResult<()> {
        const VERSION_WORD_ADDR: u64 = 14;

        // Try 1: Single precision, little endian
        if let Some(version) = self.try_read_version(VERSION_WORD_ADDR, Precision::Single, true)? {
            if Self::is_valid_version(version) {
                self.precision = Precision::Single;
                self.endian = Endian::Little;
                self.word_size = 4;
                debug!("Format detected: Single/Little, version={}", version);
                return Ok(());
            }
        }

        // Try 2: Single precision, big endian
        if let Some(version) = self.try_read_version(VERSION_WORD_ADDR, Precision::Single, false)? {
            if Self::is_valid_version(version) {
                self.precision = Precision::Single;
                self.endian = Endian::Big;
                self.word_size = 4;
                debug!("Format detected: Single/Big, version={}", version);
                return Ok(());
            }
        }

        // Try 3: Double precision, little endian
        if let Some(version) = self.try_read_version(VERSION_WORD_ADDR, Precision::Double, true)? {
            if Self::is_valid_version(version) {
                self.precision = Precision::Double;
                self.endian = Endian::Little;
                self.word_size = 8;
                debug!("Format detected: Double/Little, version={}", version);
                return Ok(());
            }
        }

        // Try 4: Double precision, big endian
        if let Some(version) = self.try_read_version(VERSION_WORD_ADDR, Precision::Double, false)? {
            if Self::is_valid_version(version) {
                self.precision = Precision::Double;
                self.endian = Endian::Big;
                self.word_size = 8;
                debug!("Format detected: Double/Big, version={}", version);
                return Ok(());
            }
        }

        Err(ParseError::FormatDetectionFailed)
    }

    /// Try to read version with a specific format combination
    fn try_read_version(
        &mut self,
        word_addr: u64,
        precision: Precision,
        little_endian: bool,
    ) -> ParseResult<Option<f64>> {
        let word_size = precision.word_size();
        let byte_offset = word_addr * word_size as u64;

        if byte_offset + word_size as u64 > self.file_size {
            return Ok(None);
        }

        self.source.seek(SeekFrom::Start(byte_offset))?;

        let version = match precision {
            Precision::Single => {
                let mut buf = [0u8; 4];
                self.source.read_exact(&mut buf)?;
                let val = if little_endian {
                    LittleEndian::read_f32(&buf)
                } else {
                    BigEndian::read_f32(&buf)
                };
                val as f64
            }
            Precision::Double => {
                let mut buf = [0u8; 8];
                self.source.read_exact(&mut buf)?;
                if little_endian {
                    LittleEndian::read_f64(&buf)
                } else {
                    BigEndian::read_f64(&buf)
                }
            }
        };

        Ok(Some(version))
    }

    /// Check if a version number is valid
    ///
    /// LS-DYNA versions typically range from 900 to 2000+
    fn is_valid_version(version: f64) -> bool {
        version.is_finite() && version >= 900.0 && version <= 2000.0
    }

    /// Get the detected file format
    pub fn format(&self) -> FileFormat {
        FileFormat {
            precision: self.precision,
            endian: self.endian,
            word_size: self.word_size,
            version: self.read_version().unwrap_or(0.0),
        }
    }

    /// Get the file precision
    pub fn precision(&self) -> Precision {
        self.precision
    }

    /// Get the file endianness
    pub fn endian(&self) -> Endian {
        self.endian
    }

    /// Get the word size in bytes
    pub fn word_size(&self) -> usize {
        self.word_size
    }

    /// Get the file size in bytes
    pub fn file_size(&self) -> u64 {
        self.file_size
    }

    /// Read the version number from word 14
    pub fn read_version(&self) -> ParseResult<f64> {
        // Create a temporary clone for reading
        let mut source = self.source.try_clone()?;

        const VERSION_WORD_ADDR: usize = 14;
        let byte_offset = VERSION_WORD_ADDR * self.word_size;

        source.seek(SeekFrom::Start(byte_offset as u64))?;

        let version = self.read_float_value_from(&mut source)?;
        Ok(version)
    }

    /// Read a 32-bit integer at the given word address
    ///
    /// Note: Integers in d3plot are always 4 bytes, regardless of precision.
    /// The word_size affects the byte offset calculation.
    pub fn read_i32(&mut self, word_address: usize) -> ParseResult<i32> {
        let byte_offset = word_address * self.word_size;
        trace!("read_i32: word={}, byte_offset={}", word_address, byte_offset);

        self.source.seek(SeekFrom::Start(byte_offset as u64))?;

        let mut buf = [0u8; 4];
        self.source.read_exact(&mut buf)?;

        let value = match self.endian {
            Endian::Little => LittleEndian::read_i32(&buf),
            Endian::Big => BigEndian::read_i32(&buf),
        };

        Ok(value)
    }

    /// Read a 32-bit float at the given word address
    pub fn read_f32(&mut self, word_address: usize) -> ParseResult<f32> {
        let byte_offset = word_address * self.word_size;
        trace!("read_f32: word={}, byte_offset={}", word_address, byte_offset);

        self.source.seek(SeekFrom::Start(byte_offset as u64))?;

        match self.precision {
            Precision::Single => {
                let mut buf = [0u8; 4];
                self.source.read_exact(&mut buf)?;
                let value = match self.endian {
                    Endian::Little => LittleEndian::read_f32(&buf),
                    Endian::Big => BigEndian::read_f32(&buf),
                };
                Ok(value)
            }
            Precision::Double => {
                // Read as double, convert to float
                let mut buf = [0u8; 8];
                self.source.read_exact(&mut buf)?;
                let value = match self.endian {
                    Endian::Little => LittleEndian::read_f64(&buf),
                    Endian::Big => BigEndian::read_f64(&buf),
                };
                Ok(value as f32)
            }
        }
    }

    /// Read a 64-bit float at the given word address
    pub fn read_f64(&mut self, word_address: usize) -> ParseResult<f64> {
        let byte_offset = word_address * self.word_size;
        trace!("read_f64: word={}, byte_offset={}", word_address, byte_offset);

        self.source.seek(SeekFrom::Start(byte_offset as u64))?;
        let mut source = self.source.try_clone()?;
        self.read_float_value_from(&mut source)
    }

    /// Internal helper to read a float value based on precision from any source
    fn read_float_value_from<R: Read>(&self, source: &mut R) -> ParseResult<f64> {
        match self.precision {
            Precision::Single => {
                let mut buf = [0u8; 4];
                source.read_exact(&mut buf)?;
                let value = match self.endian {
                    Endian::Little => LittleEndian::read_f32(&buf),
                    Endian::Big => BigEndian::read_f32(&buf),
                };
                Ok(value as f64)
            }
            Precision::Double => {
                let mut buf = [0u8; 8];
                source.read_exact(&mut buf)?;
                let value = match self.endian {
                    Endian::Little => LittleEndian::read_f64(&buf),
                    Endian::Big => BigEndian::read_f64(&buf),
                };
                Ok(value)
            }
        }
    }

    /// Read an array of 32-bit integers starting at the given word address
    ///
    /// Note: This reads `count` integers, each at consecutive word addresses.
    /// For single precision, integers are stored every 4 bytes.
    /// For double precision, integers are stored every 8 bytes (with 4 bytes padding).
    pub fn read_i32_array(&mut self, word_address: usize, count: usize) -> ParseResult<Vec<i32>> {
        let mut result = Vec::with_capacity(count);

        for i in 0..count {
            result.push(self.read_i32(word_address + i)?);
        }

        Ok(result)
    }

    /// Read an array of floats starting at the given word address
    pub fn read_f32_array(&mut self, word_address: usize, count: usize) -> ParseResult<Vec<f32>> {
        let byte_offset = word_address * self.word_size;
        trace!(
            "read_f32_array: word={}, count={}, byte_offset={}",
            word_address,
            count,
            byte_offset
        );

        self.source.seek(SeekFrom::Start(byte_offset as u64))?;

        let mut result = Vec::with_capacity(count);

        match self.precision {
            Precision::Single => {
                // Read all at once for better performance
                let mut buf = vec![0u8; count * 4];
                self.source.read_exact(&mut buf)?;

                for chunk in buf.chunks_exact(4) {
                    let value = match self.endian {
                        Endian::Little => LittleEndian::read_f32(chunk),
                        Endian::Big => BigEndian::read_f32(chunk),
                    };
                    result.push(value);
                }
            }
            Precision::Double => {
                // Read as doubles, convert to floats
                let mut buf = vec![0u8; count * 8];
                self.source.read_exact(&mut buf)?;

                for chunk in buf.chunks_exact(8) {
                    let value = match self.endian {
                        Endian::Little => LittleEndian::read_f64(chunk),
                        Endian::Big => BigEndian::read_f64(chunk),
                    };
                    result.push(value as f32);
                }
            }
        }

        Ok(result)
    }

    /// Read an array of 64-bit floats starting at the given word address
    pub fn read_f64_array(&mut self, word_address: usize, count: usize) -> ParseResult<Vec<f64>> {
        let byte_offset = word_address * self.word_size;
        trace!(
            "read_f64_array: word={}, count={}, byte_offset={}",
            word_address,
            count,
            byte_offset
        );

        self.source.seek(SeekFrom::Start(byte_offset as u64))?;

        let mut result = Vec::with_capacity(count);

        match self.precision {
            Precision::Single => {
                let mut buf = vec![0u8; count * 4];
                self.source.read_exact(&mut buf)?;

                for chunk in buf.chunks_exact(4) {
                    let value = match self.endian {
                        Endian::Little => LittleEndian::read_f32(chunk),
                        Endian::Big => BigEndian::read_f32(chunk),
                    };
                    result.push(value as f64);
                }
            }
            Precision::Double => {
                let mut buf = vec![0u8; count * 8];
                self.source.read_exact(&mut buf)?;

                for chunk in buf.chunks_exact(8) {
                    let value = match self.endian {
                        Endian::Little => LittleEndian::read_f64(chunk),
                        Endian::Big => BigEndian::read_f64(chunk),
                    };
                    result.push(value);
                }
            }
        }

        Ok(result)
    }

    /// Seek to a specific word address
    pub fn seek_to_word(&mut self, word_address: usize) -> ParseResult<()> {
        let byte_offset = word_address * self.word_size;
        self.source.seek(SeekFrom::Start(byte_offset as u64))?;
        Ok(())
    }

    /// Get the current position as a word address
    pub fn current_word_address(&mut self) -> ParseResult<usize> {
        let pos = self.source.stream_position()?;
        Ok((pos as usize) / self.word_size)
    }

    /// Get the total number of words in the file
    pub fn total_words(&self) -> usize {
        (self.file_size as usize) / self.word_size
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_endian_native() {
        let native = Endian::native();
        #[cfg(target_endian = "little")]
        assert_eq!(native, Endian::Little);
        #[cfg(target_endian = "big")]
        assert_eq!(native, Endian::Big);
    }

    #[test]
    fn test_precision_word_size() {
        assert_eq!(Precision::Single.word_size(), 4);
        assert_eq!(Precision::Double.word_size(), 8);
    }

    #[test]
    fn test_is_valid_version() {
        assert!(BinaryReader::is_valid_version(960.0));
        assert!(BinaryReader::is_valid_version(1000.0));
        assert!(BinaryReader::is_valid_version(1500.0));
        assert!(!BinaryReader::is_valid_version(500.0));
        assert!(!BinaryReader::is_valid_version(3000.0));
        assert!(!BinaryReader::is_valid_version(f64::NAN));
        assert!(!BinaryReader::is_valid_version(f64::INFINITY));
    }
}
