//! # koodyna-core
//!
//! Core data structures and algorithms for KooDynaViewer.
//!
//! This crate provides:
//! - Mesh data structures (nodes, elements, parts)
//! - Topology operations
//! - Mathematical utilities
//! - Common error types

pub mod error;
pub mod mesh;
pub mod types;

pub use error::{Error, Result};
pub use mesh::{Element, ElementType, Mesh, Node, Part};
pub use types::*;
