//! Enumeration of Scrabble "perfect supports" — the cell-patterns reachable by
//! a game in which every move plays the whole rack. Letters are ignored; only
//! cell occupancy and placement legality matter. See CONTEXT.md and the spec.

pub mod bitboard;
pub mod canon;
pub mod engine_a;
pub mod legality;
pub mod movegen;
pub mod params;
pub mod premium;
pub mod render;
pub mod sample;
pub mod score;
pub mod witness;

pub use bitboard::Bb;
pub use params::Params;
