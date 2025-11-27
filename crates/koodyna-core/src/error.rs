//! Error types for koodyna-core
//!
//! Provides a unified error handling system for the entire KooDynaViewer project.

use thiserror::Error;

/// Result type alias using our custom Error
pub type Result<T> = std::result::Result<T, Error>;

/// Core error type for KooDynaViewer
#[derive(Error, Debug)]
pub enum Error {
    /// File I/O errors
    #[error("I/O error: {0}")]
    Io(#[from] std::io::Error),

    /// File not found
    #[error("File not found: {path}")]
    FileNotFound { path: String },

    /// Invalid file format
    #[error("Invalid file format: {message}")]
    InvalidFormat { message: String },

    /// Unsupported feature or format
    #[error("Unsupported: {message}")]
    Unsupported { message: String },

    /// Parse error
    #[error("Parse error at offset {offset}: {message}")]
    Parse { offset: u64, message: String },

    /// Index out of bounds
    #[error("Index out of bounds: {index} (max: {max})")]
    IndexOutOfBounds { index: usize, max: usize },

    /// Invalid data
    #[error("Invalid data: {message}")]
    InvalidData { message: String },

    /// Missing required data
    #[error("Missing required data: {field}")]
    MissingData { field: String },
}

impl Error {
    /// Create a new parse error
    pub fn parse(offset: u64, message: impl Into<String>) -> Self {
        Self::Parse {
            offset,
            message: message.into(),
        }
    }

    /// Create a new invalid format error
    pub fn invalid_format(message: impl Into<String>) -> Self {
        Self::InvalidFormat {
            message: message.into(),
        }
    }

    /// Create a new unsupported error
    pub fn unsupported(message: impl Into<String>) -> Self {
        Self::Unsupported {
            message: message.into(),
        }
    }

    /// Create a new invalid data error
    pub fn invalid_data(message: impl Into<String>) -> Self {
        Self::InvalidData {
            message: message.into(),
        }
    }

    /// Create a missing data error
    pub fn missing(field: impl Into<String>) -> Self {
        Self::MissingData {
            field: field.into(),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_error_display() {
        let err = Error::parse(100, "unexpected byte");
        assert!(err.to_string().contains("100"));
        assert!(err.to_string().contains("unexpected byte"));
    }

    #[test]
    fn test_error_from_io() {
        let io_err = std::io::Error::new(std::io::ErrorKind::NotFound, "test");
        let err: Error = io_err.into();
        assert!(matches!(err, Error::Io(_)));
    }
}
