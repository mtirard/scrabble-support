//! Monte-Carlo support generator. Random restarts + randomised DFS with
//! backtracking try to play a full perfect game (m full-rack plays). Reuses the
//! Engine A move-gen/legality core unchanged. Also answers the existence probe:
//! can a random game reach m bingos at all?

use std::collections::HashSet;

use crate::bitboard::Bb;
use crate::canon::canonical;
use crate::movegen::{generate_moves, generate_openers};
use crate::params::Params;

/// Tiny deterministic PRNG (xorshift64) — reproducible from a seed, no deps.
pub struct Rng(u64);

impl Rng {
    pub fn new(seed: u64) -> Rng {
        Rng(seed.max(1))
    }
    #[inline]
    fn next(&mut self) -> u64 {
        let mut x = self.0;
        x ^= x << 13;
        x ^= x >> 7;
        x ^= x << 17;
        self.0 = x;
        x
    }
    fn below(&mut self, n: usize) -> usize {
        (self.next() % n as u64) as usize
    }
    fn shuffle<T>(&mut self, v: &mut [T]) {
        for i in (1..v.len()).rev() {
            let j = self.below(i + 1);
            v.swap(i, j);
        }
    }
}

pub struct SampleReport {
    pub supports: Vec<Bb>,
    pub attempts: u64,
    /// Deepest depth any attempt reached (existence signal).
    pub deepest: usize,
}

/// Randomised DFS from `board` (at `depth` plays) trying to reach `p.m`. Returns
/// a full-depth board if found within `budget` node expansions. Updates `deepest`.
fn descend(
    p: &Params,
    board: &Bb,
    depth: usize,
    rng: &mut Rng,
    budget: &mut u64,
    deepest: &mut usize,
) -> Option<Bb> {
    if depth > *deepest {
        *deepest = depth;
    }
    if depth == p.m {
        return Some(*board);
    }
    if *budget == 0 {
        return None;
    }
    *budget -= 1;

    let mut moves = generate_moves(p, board);
    rng.shuffle(&mut moves);
    for new in moves {
        let child = board.or(new);
        if let Some(full) = descend(p, &child, depth + 1, rng, budget, deepest) {
            return Some(full);
        }
    }
    None
}

/// Collect up to `n_samples` distinct canonical full supports.
pub fn sample(p: &Params, n_samples: usize, seed: u64, max_attempts: u64) -> SampleReport {
    let mut rng = Rng::new(seed);
    let openers = generate_openers(p);
    let mut found: HashSet<Bb> = HashSet::new();
    let mut attempts = 0u64;
    let mut deepest = 0usize;

    while found.len() < n_samples && attempts < max_attempts {
        attempts += 1;
        let opener = openers[rng.below(openers.len())];
        // Budget per attempt grows generously with m; restart on exhaustion.
        let mut budget = 200_000u64;
        if let Some(full) = descend(p, &opener, 1, &mut rng, &mut budget, &mut deepest) {
            found.insert(canonical(p, &full));
        }
    }

    SampleReport {
        supports: found.into_iter().collect(),
        attempts,
        deepest,
    }
}
