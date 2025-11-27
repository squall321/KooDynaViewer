//! # koodyna-parser
//!
//! LS-DYNA file parsers for KooDynaViewer.
//!
//! This crate provides parsers for:
//! - d3plot binary result files
//! - binout files (future)
//!
//! ## Example
//!
//! ```ignore
//! use koodyna_parser::d3plot::D3plotReader;
//!
//! let mut reader = D3plotReader::open("model.d3plot")?;
//! let mesh = reader.read_mesh()?;
//! let states = reader.read_all_states()?;
//! ```

pub mod binary;
pub mod d3plot;
pub mod error;

#[cfg(test)]
pub mod test_utils;

pub use binary::{BinaryReader, Endian, Precision};
pub use d3plot::{D3plotReader, StateData};
pub use error::{ParseError, ParseResult};
