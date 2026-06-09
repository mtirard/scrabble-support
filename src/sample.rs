//! Monte-Carlo support generator. Random restarts + randomised DFS with
//! backtracking try to play a full perfect game (m full-rack plays). Reuses the
//! Engine A move-gen/legality core unchanged. Also answers the existence probe:
//! can a random game reach m bingos at all?

use std::collections::HashMap;

use crate::bitboard::Bb;
use crate::canon::canonical;
use crate::movegen::{
    generate_clean_moves, generate_crossing_moves, generate_moves, generate_openers,
};
use crate::params::Params;

/// Which support family the playout draws moves from.
///   * `Tree` — clean crossing-tree (one overlap per play, length `K+1`).
///   * `Crossing` — clean multi-overlap crossings, any length `>= K+1`; still no
///     incidental adjacency, so it still converts to a topology.
///   * `Geometric` — the unrestricted legal family (may form incidental words;
///     does not convert to a dictionary topology).
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Family {
    Tree,
    Crossing,
    Geometric,
}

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
    /// A uniform `f64` in the open interval (0, 1) — log-safe (never 0 or 1), for
    /// the realiser's Gumbel-perturbed value ordering (see `solve`). 53 mantissa
    /// bits + the +0.5 centring keep it off both endpoints.
    pub fn unit(&mut self) -> f64 {
        ((self.next() >> 11) as f64 + 0.5) / ((1u64 << 53) as f64)
    }
    fn shuffle<T>(&mut self, v: &mut [T]) {
        for i in (1..v.len()).rev() {
            let j = self.below(i + 1);
            v.swap(i, j);
        }
    }
}

/// A sampled support together with one valid play order: `blocks[i]` is the K
/// new cells of the (i+1)-th play (block 0 is the opener).
#[derive(Clone)]
pub struct Played {
    pub support: Bb,
    pub blocks: Vec<Bb>,
}

pub struct SampleReport {
    pub supports: Vec<Played>,
    pub attempts: u64,
    /// Deepest depth any attempt reached (existence signal).
    pub deepest: usize,
}

/// Move-selection bias for the randomised DFS. "Contact" of a play = the number
/// of (new-cell, occupied-cell) adjacencies; low contact reaches outward into
/// empty space (sparse, tendril-like), high contact fills in (dense, blobby).
#[derive(Clone, Copy, PartialEq)]
pub enum Bias {
    Uniform,
    Sparse,
    Dense,
}

#[inline]
fn contact(new: &Bb, occ: &Bb) -> u32 {
    new.dilate().and(*occ).popcount()
}

/// Order moves for exploration under the given bias (random tie-break).
fn order_moves(moves: &mut Vec<Bb>, occ: &Bb, bias: Bias, rng: &mut Rng) {
    rng.shuffle(moves); // random baseline / tie-break
    match bias {
        Bias::Uniform => {}
        Bias::Sparse => moves.sort_by_key(|m| contact(m, occ)),
        Bias::Dense => moves.sort_by_key(|m| std::cmp::Reverse(contact(m, occ))),
    }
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
    bias: Bias,
    family: Family,
    path: &mut Vec<Bb>,
) -> bool {
    if depth > *deepest {
        *deepest = depth;
    }
    if depth == p.m {
        return true;
    }
    if *budget == 0 {
        return false;
    }
    *budget -= 1;

    let mut moves = match family {
        Family::Tree => generate_clean_moves(p, board),
        Family::Crossing => generate_crossing_moves(p, board),
        Family::Geometric => generate_moves(p, board),
    };
    order_moves(&mut moves, board, bias, rng);
    for new in moves {
        let child = board.or(new);
        path.push(new);
        if descend(p, &child, depth + 1, rng, budget, deepest, bias, family, path) {
            return true;
        }
        path.pop();
    }
    false
}

/// Collect up to `n_samples` distinct full supports that **extend the pinwheel
/// seed** ([`crate::pinwheel::core_blocks`]) — the 8 hand-built plays whose three
/// ×9 frame words cover 6 triple-word squares as new tiles. The seed is the fixed
/// prefix of every attempt; the randomised DFS only fills the remaining `m-8`
/// plays (from the `Crossing` family, the seed's family), so the 6-TW / three-×9
/// floor holds for every returned support by construction. No corpus filtering:
/// the growth sampler reaches this much TW coverage with probability ≈ 0, which
/// is the whole reason to seed. (The all-8-TW ideal,
/// [`crate::pinwheel::all8_frame_core`], is provably un-completable to m=14 — see
/// its docs — so the sampler seeds the 3-frame core instead.)
pub fn sample_pinwheel(
    p: &Params,
    n_samples: usize,
    seed: u64,
    max_attempts: u64,
    bias: Bias,
) -> SampleReport {
    let core = crate::pinwheel::core_blocks();
    assert!(core.len() <= p.m, "seed has more plays than m");
    let core_board = core.iter().fold(Bb::ZERO, |acc, b| acc.or(*b));

    let mut rng = Rng::new(seed);
    let mut found: HashMap<Bb, Played> = HashMap::new();
    let mut attempts = 0u64;
    let mut deepest = core.len();

    while found.len() < n_samples && attempts < max_attempts {
        attempts += 1;
        let mut budget = 200_000u64;
        let mut path = core.clone();
        if descend(
            p,
            &core_board,
            core.len(),
            &mut rng,
            &mut budget,
            &mut deepest,
            bias,
            Family::Crossing,
            &mut path,
        ) {
            let support = path.iter().fold(Bb::ZERO, |acc, b| acc.or(*b));
            found
                .entry(canonical(p, &support))
                .or_insert(Played { support, blocks: path });
        }
    }

    let mut keyed: Vec<(Bb, Played)> = found.into_iter().collect();
    keyed.sort_by_key(|(canon, _)| canon.0);

    SampleReport {
        supports: keyed.into_iter().map(|(_, pl)| pl).collect(),
        attempts,
        deepest,
    }
}

/// Collect up to `n_samples` distinct canonical full supports.
pub fn sample(
    p: &Params,
    n_samples: usize,
    seed: u64,
    max_attempts: u64,
    bias: Bias,
    family: Family,
) -> SampleReport {
    let mut rng = Rng::new(seed);
    let openers = generate_openers(p);
    // canonical form -> one representative play order (dedup by support shape).
    let mut found: HashMap<Bb, Played> = HashMap::new();
    let mut attempts = 0u64;
    let mut deepest = 0usize;

    while found.len() < n_samples && attempts < max_attempts {
        attempts += 1;
        let opener = openers[rng.below(openers.len())];
        // Budget per attempt grows generously with m; restart on exhaustion.
        let mut budget = 200_000u64;
        let mut path = vec![opener];
        if descend(p, &opener, 1, &mut rng, &mut budget, &mut deepest, bias, family, &mut path) {
            let support = path.iter().fold(Bb::ZERO, |acc, b| acc.or(*b));
            found
                .entry(canonical(p, &support))
                .or_insert(Played { support, blocks: path });
        }
    }

    // Canonical, process-stable order. `HashMap` iteration is randomised per
    // process, which shuffles the returned supports (the *set* is deterministic
    // given the seed, but the order is not) — that silently breaks any
    // index-aligned dataset A/B. Sort by the canonical-support bits so dataset
    // index `i` is reproducible across runs.
    let mut keyed: Vec<(Bb, Played)> = found.into_iter().collect();
    keyed.sort_by_key(|(canon, _)| canon.0);

    SampleReport {
        supports: keyed.into_iter().map(|(_, pl)| pl).collect(),
        attempts,
        deepest,
    }
}
