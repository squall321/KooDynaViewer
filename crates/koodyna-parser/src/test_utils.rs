//! Test utilities for parser module testing.
//!
//! Provides helper functions and mock data for unit tests.

use crate::binary::{Endian, Precision};
use crate::d3plot::ControlData;
use std::io::{Cursor, Write};

/// Create a mock d3plot binary buffer with specified format.
///
/// This creates a minimal d3plot-like buffer for testing parsers.
pub struct MockD3plotBuilder {
    buffer: Vec<u8>,
    precision: Precision,
    endian: Endian,
}

impl MockD3plotBuilder {
    /// Create a new builder with single precision, little endian format.
    pub fn new() -> Self {
        Self {
            buffer: Vec::new(),
            precision: Precision::Single,
            endian: Endian::Little,
        }
    }

    /// Set the precision.
    pub fn precision(mut self, precision: Precision) -> Self {
        self.precision = precision;
        self
    }

    /// Set the endianness.
    pub fn endian(mut self, endian: Endian) -> Self {
        self.endian = endian;
        self
    }

    /// Get the word size in bytes.
    pub fn word_size(&self) -> usize {
        self.precision.word_size()
    }

    /// Write an i32 value at the specified word offset.
    pub fn write_i32(&mut self, word_offset: usize, value: i32) {
        let byte_offset = word_offset * self.word_size();
        self.ensure_size(byte_offset + 4);

        let bytes = match self.endian {
            Endian::Little => value.to_le_bytes(),
            Endian::Big => value.to_be_bytes(),
        };
        self.buffer[byte_offset..byte_offset + 4].copy_from_slice(&bytes);
    }

    /// Write an f32 value at the specified word offset.
    pub fn write_f32(&mut self, word_offset: usize, value: f32) {
        let byte_offset = word_offset * self.word_size();

        match self.precision {
            Precision::Single => {
                self.ensure_size(byte_offset + 4);
                let bytes = match self.endian {
                    Endian::Little => value.to_le_bytes(),
                    Endian::Big => value.to_be_bytes(),
                };
                self.buffer[byte_offset..byte_offset + 4].copy_from_slice(&bytes);
            }
            Precision::Double => {
                self.ensure_size(byte_offset + 8);
                let bytes = match self.endian {
                    Endian::Little => (value as f64).to_le_bytes(),
                    Endian::Big => (value as f64).to_be_bytes(),
                };
                self.buffer[byte_offset..byte_offset + 8].copy_from_slice(&bytes);
            }
        }
    }

    /// Write an f64 value at the specified word offset.
    pub fn write_f64(&mut self, word_offset: usize, value: f64) {
        let byte_offset = word_offset * self.word_size();

        match self.precision {
            Precision::Single => {
                self.ensure_size(byte_offset + 4);
                let bytes = match self.endian {
                    Endian::Little => (value as f32).to_le_bytes(),
                    Endian::Big => (value as f32).to_be_bytes(),
                };
                self.buffer[byte_offset..byte_offset + 4].copy_from_slice(&bytes);
            }
            Precision::Double => {
                self.ensure_size(byte_offset + 8);
                let bytes = match self.endian {
                    Endian::Little => value.to_le_bytes(),
                    Endian::Big => value.to_be_bytes(),
                };
                self.buffer[byte_offset..byte_offset + 8].copy_from_slice(&bytes);
            }
        }
    }

    /// Ensure the buffer is at least the given size.
    fn ensure_size(&mut self, min_size: usize) {
        if self.buffer.len() < min_size {
            self.buffer.resize(min_size, 0);
        }
    }

    /// Build the buffer.
    pub fn build(self) -> Vec<u8> {
        self.buffer
    }
}

impl Default for MockD3plotBuilder {
    fn default() -> Self {
        Self::new()
    }
}

/// Create a minimal ControlData for testing.
pub fn create_test_control_data() -> ControlData {
    ControlData {
        ndim: 3,
        numnp: 8,
        icode: 2,
        nglbv: 0,
        it: 0,
        iu: 1,
        iv: 0,
        ia: 0,
        nel8: 1,
        nummat8: 1,
        numds: 0,
        numst: 0,
        nv3d: 7,
        nel2: 0,
        nummat2: 0,
        nv1d: 0,
        nel4: 0,
        nummat4: 0,
        nv2d: 0,
        neiph: 0,
        neips: 0,
        maxint: 3,
        nmsph: 0,
        ngpsph: 0,
        narbs: 0,
        nelt: 0,
        nummatt: 0,
        nv3dt: 0,
        ioshl: [0, 0, 0, 0],
        iosol: [0, 0],
        ialemat: 0,
        dt: 0.0,
        idtdt: 0,
        extra: 0,
        mdlopt: 0,
        istrn: 0,
        nnd: 24, // 3 * 8 nodes for displacement
        enn: 7,  // nv3d for 1 solid
        ..Default::default()
    }
}

/// Create a ControlData with shells for testing.
pub fn create_test_control_data_shells() -> ControlData {
    ControlData {
        ndim: 3,
        numnp: 4,
        icode: 2,
        nglbv: 0,
        it: 0,
        iu: 1,
        iv: 0,
        ia: 0,
        nel8: 0,
        nummat8: 0,
        numds: 0,
        numst: 0,
        nv3d: 0,
        nel2: 0,
        nummat2: 0,
        nv1d: 0,
        nel4: 1,
        nummat4: 1,
        nv2d: 33,
        neiph: 0,
        neips: 0,
        maxint: 3,
        nmsph: 0,
        ngpsph: 0,
        narbs: 0,
        nelt: 0,
        nummatt: 0,
        nv3dt: 0,
        ioshl: [1, 1, 1, 1],
        iosol: [0, 0],
        ialemat: 0,
        dt: 0.0,
        idtdt: 0,
        extra: 0,
        mdlopt: 0,
        istrn: 0,
        nnd: 12, // 3 * 4 nodes
        enn: 33, // nv2d for 1 shell
        ..Default::default()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_mock_builder_i32() {
        let mut builder = MockD3plotBuilder::new();
        builder.write_i32(0, 42);
        builder.write_i32(1, -100);

        let buf = builder.build();
        assert_eq!(buf.len(), 8);
        assert_eq!(i32::from_le_bytes([buf[0], buf[1], buf[2], buf[3]]), 42);
        assert_eq!(i32::from_le_bytes([buf[4], buf[5], buf[6], buf[7]]), -100);
    }

    #[test]
    fn test_mock_builder_f32() {
        let mut builder = MockD3plotBuilder::new();
        builder.write_f32(0, 3.14);

        let buf = builder.build();
        assert_eq!(buf.len(), 4);
        let val = f32::from_le_bytes([buf[0], buf[1], buf[2], buf[3]]);
        assert!((val - 3.14).abs() < 0.001);
    }

    #[test]
    fn test_mock_builder_double_precision() {
        let mut builder = MockD3plotBuilder::new().precision(Precision::Double);
        builder.write_f64(0, 3.14159265358979);

        let buf = builder.build();
        assert_eq!(buf.len(), 8);
        let val = f64::from_le_bytes([
            buf[0], buf[1], buf[2], buf[3], buf[4], buf[5], buf[6], buf[7],
        ]);
        assert!((val - 3.14159265358979).abs() < 1e-10);
    }

    #[test]
    fn test_control_data_creation() {
        let cd = create_test_control_data();
        assert_eq!(cd.numnp, 8);
        assert_eq!(cd.nel8, 1);
        assert!(cd.has_displacement());
        assert!(!cd.has_velocity());
    }
}
