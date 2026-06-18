//! Enumeration of Scrabble "perfect supports" — the cell-patterns reachable by
//! a game in which every move plays the whole rack. Letters are ignored; only
//! cell occupancy and placement legality matter. See CONTEXT.md and the spec.

pub mod bitboard;
pub mod board;
pub mod calibrate;
pub mod canon;
pub mod draw;
pub mod engine_a;
pub mod fill;
pub mod fill_closure;
pub mod game;
pub mod harness;
pub mod legality;
pub mod movegen;
pub mod params;
pub mod pinwheel;
pub mod premium;
pub mod profile;
pub mod render;
pub mod sample;
pub mod score;
pub mod solve;
pub mod topology;
pub mod witness;
pub mod words;
pub mod x27;

pub use bitboard::Bb;
pub use params::Params;
