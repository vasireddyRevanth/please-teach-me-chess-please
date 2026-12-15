//! UI-agnostic chess domain logic for Chess Thing.
//!
//! This crate parses PGN into a variation-preserving game tree and exposes
//! legal moves, SAN, FEN, headers and branching. It has no GPUI or engine
//! dependencies.

mod error;
mod pgn;
mod tree;

pub use error::Error;
pub use tree::{GameTree, NodeId};
