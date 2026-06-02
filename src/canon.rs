//! D4 symmetry: the 8 rotations/reflections of the square, and the canonical
//! (lexicographically least) image of a board.
//!
//! Implemented by iterating set bits and remapping (r,c). This is O(popcount)
//! per transform rather than a SWAR bit-twiddle — chosen for obvious
//! correctness first; optimise only if profiling demands it (see ADR-0001).

use crate::bitboard::Bb;
use crate::params::Params;

/// The 8 coordinate maps of D4 on an N x N board, as (r,c) -> (r',c').
#[inline]
fn d4_maps(_n: usize) -> [fn(usize, usize, usize) -> (usize, usize); 8] {
    [
        |_n, r, c| (r, c),                 // identity
        |n, r, c| (c, n - 1 - r),          // rot 90
        |n, r, c| (n - 1 - r, n - 1 - c),  // rot 180
        |n, r, c| (n - 1 - c, r),          // rot 270
        |n, r, c| (r, n - 1 - c),          // reflect vertical axis
        |n, r, c| (n - 1 - r, c),          // reflect horizontal axis
        |_n, r, c| (c, r),                 // transpose (main diagonal)
        |n, r, c| (n - 1 - c, n - 1 - r),  // anti-diagonal
    ]
}

fn apply_map(b: &Bb, n: usize, f: fn(usize, usize, usize) -> (usize, usize)) -> Bb {
    let mut out = Bb::ZERO;
    for (r, c) in b.cells() {
        let (r2, c2) = f(n, r, c);
        out.set(r2, c2);
    }
    out
}

/// All 8 D4 images of `b`.
pub fn d4_images(p: &Params, b: &Bb) -> [Bb; 8] {
    let maps = d4_maps(p.n);
    let mut out = [Bb::ZERO; 8];
    for (i, f) in maps.iter().enumerate() {
        out[i] = apply_map(b, p.n, *f);
    }
    out
}

/// The lexicographically least D4 image — the canonical representative.
pub fn canonical(p: &Params, b: &Bb) -> Bb {
    let mut best = *b;
    for img in d4_images(p, b) {
        if img.lt(&best) {
            best = img;
        }
    }
    best
}

/// Size of the D4 orbit of `b` (1, 2, 4, or 8).
pub fn orbit_size(p: &Params, b: &Bb) -> usize {
    let imgs = d4_images(p, b);
    let mut distinct: Vec<Bb> = Vec::with_capacity(8);
    for img in imgs {
        if !distinct.contains(&img) {
            distinct.push(img);
        }
    }
    distinct.len()
}
