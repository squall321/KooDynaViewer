//! Render error types

use thiserror::Error;

/// Result type alias for render operations
pub type RenderResult<T> = Result<T, RenderError>;

/// Render error type
#[derive(Error, Debug)]
pub enum RenderError {
    /// GPU adapter not found
    #[error("No suitable GPU adapter found")]
    NoAdapter,

    /// Failed to create GPU device
    #[error("Failed to create GPU device: {0}")]
    DeviceCreation(String),

    /// Surface configuration error
    #[error("Surface configuration error: {0}")]
    SurfaceConfig(String),

    /// Shader compilation error
    #[error("Shader compilation error: {0}")]
    ShaderCompilation(String),

    /// Buffer creation error
    #[error("Buffer creation error: {0}")]
    BufferCreation(String),

    /// Core error
    #[error(transparent)]
    Core(#[from] koodyna_core::Error),
}
