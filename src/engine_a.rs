//! Engine A: layered enumeration over canonical supports.
//!
//! Each support is held once, by its D4-canonical form. Because legality is
//! memoryless we can expand a single canonical representative per orbit and
//! canonicalise its children — that recovers every canonical child. The layer
//! at depth d is exactly the set of canonical supports of `d*K` cells reachable
//! in d plays. Frontier sizes per depth are the feasibility signal (ADR-0001).

use std::collections::HashSet;

use crate::bitboard::Bb;
use crate::canon::canonical;
use crate::movegen::{generate_moves, generate_openers};
use crate::params::Params;

pub struct Enumeration {
    /// `frontier[d]` = number of distinct canonical supports at depth d+1
    /// (so `frontier[0]` is the opener count). Length == depth explored.
    pub frontier: Vec<usize>,
    /// Canonical supports at the final explored depth.
    pub final_layer: Vec<Bb>,
}

/// Enumerate up to `max_depth` plies (capped at m). Returns per-depth frontier
/// sizes and the final layer.
pub fn enumerate(p: &Params, max_depth: usize) -> Enumeration {
    let depth_cap = max_depth.min(p.m);

    // Depth 1: canonical openers.
    let mut layer: HashSet<Bb> = HashSet::new();
    for opener in generate_openers(p) {
        layer.insert(canonical(p, &opener));
    }

    let mut frontier = vec![layer.len()];
    for _ in 2..=depth_cap {
        let mut next: HashSet<Bb> = HashSet::new();
        for board in &layer {
            for new in generate_moves(p, board) {
                next.insert(canonical(p, &board.or(new)));
            }
        }
        frontier.push(next.len());
        layer = next;
    }

    Enumeration {
        frontier,
        final_layer: layer.into_iter().collect(),
    }
}
