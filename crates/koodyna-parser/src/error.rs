//! Parser-specific error types

use thiserror::Error;

/// Result type alias for parser operations
pub type ParseResult<T> = Result<T, ParseError>;

/// Parser error type
#[derive(Error, Debug)]
pub enum ParseError {
    /// I/O error
    #[error("I/O error: {0}")]
    Io(#[from] std::io::Error),

    /// Invalid file format
    #[error("Invalid d3plot format: {0}")]
    InvalidFormat(String),

    /// Unsupported format version
    #[error("Unsupported d3plot version: {0}")]
    UnsupportedVersion(f64),

    /// Failed to detect file format
    #[error("Failed to detect file format (precision/endianness)")]
    FormatDetectionFailed,

    /// Unexpected end of file
    #[error("Unexpected end of file at offset {offset}")]
    UnexpectedEof { offset: u64 },

    /// Invalid control data
    #[error("Invalid control data: {field} = {value}")]
    InvalidControlData { field: &'static str, value: i32 },

    /// Missing required data
    #[error("Missing required data: {0}")]
    MissingData(&'static str),

    /// Data corruption
    #[error("Data corruption detected at offset {offset}: {message}")]
    DataCorruption { offset: u64, message: String },

    /// Core error
    #[error(transparent)]
    Core(#[from] koodyna_core::Error),
}

impl ParseError {
    /// Create an invalid format error
    pub fn invalid_format(msg: impl Into<String>) -> Self {
        Self::InvalidFormat(msg.into())
    }

    /// Create an invalid control data error
    pub fn invalid_control(field: &'static str, value: i32) -> Self {
        Self::InvalidControlData { field, value }
    }

    /// Create a data corruption error
    pub fn corruption(offset: u64, message: impl Into<String>) -> Self {
        Self::DataCorruption {
            offset,
            message: message.into(),
        }
    }
}
