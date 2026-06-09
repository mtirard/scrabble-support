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

/// **Fix the four frames, free the scaffold.** Collect up to `n_samples` distinct
/// full clean-crossing supports that lay the four edge `segments` (a chirality of
/// [`crate::pinwheel::frame_segments`]) as ×9 frame words, while the connecting
/// structure (opener + spokes) is found freely by a guided randomised DFS rather
/// than hand-pinned. Per the design correction (the rigid spoke scaffold gridded
/// the board): the search may touch a frame segment only at **one non-TW interior
/// cell** (the crossing a spoke delivers) and **never** on a TW cell, so the 8
/// triples are reserved for the frame plays — the rest of the board is open.
///
/// Goal: reach `m` plays with all four frames placed. A frame play is recognised
/// when a generated clean-crossing move lies within a segment and covers both its
/// TW as new tiles; the move is only ever offered by `generate_crossing_moves`, so
/// the family invariants (single clean crossing, no incidental adjacency, gapless)
/// hold for free.
pub fn sample_frames(
    p: &Params,
    segments: &[(Bb, Bb); 4],
    n_samples: usize,
    seed: u64,
    max_attempts: u64,
) -> SampleReport {
    let openers = generate_openers(p);
    let mut rng = Rng::new(seed);
    let mut found: HashMap<Bb, Played> = HashMap::new();
    let mut attempts = 0u64;
    let mut deepest = 1usize;

    while found.len() < n_samples && attempts < max_attempts {
        attempts += 1;
        let opener = openers[rng.below(openers.len())];
        let mut budget = 400_000u64;
        let mut path = vec![opener];
        if frame_descend(
            p, segments, &opener, 1, 0u8, &mut rng, &mut budget, &mut deepest, &mut path,
        ) {
            let support = path.iter().fold(Bb::ZERO, |acc, b| acc.or(*b));
            found
                .entry(canonical(p, &support))
                .or_insert(Played { support, blocks: path.clone() });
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

/// Which frame (`0..4`) a move *completes*: the move lies within a not-yet-placed
/// segment and covers both its TW cells as new tiles (so it scores ×9). `None`
/// for a scaffold move.
fn frame_completed(m: &Bb, segments: &[(Bb, Bb); 4], done: u8) -> Option<usize> {
    for (i, (seg, tw)) in segments.iter().enumerate() {
        if done & (1 << i) != 0 {
            continue;
        }
        if m.and(*seg) == *m && m.and(*tw) == *tw {
            return Some(i);
        }
    }
    None
}

/// Guided randomised DFS for [`sample_frames`]: free clean-crossing growth that
/// must place all four frames by depth `m`. Scaffold moves are rejected if they
/// touch a pending frame's TW cells or would put a 2nd cell on a pending segment
/// (a segment carries exactly one crossing before its frame is laid). Move order:
/// frame completions first, then crossing-creators (a cell on a pending segment),
/// then the rest — random within each tier.
#[allow(clippy::too_many_arguments)]
fn frame_descend(
    p: &Params,
    segments: &[(Bb, Bb); 4],
    board: &Bb,
    depth: usize,
    done: u8,
    rng: &mut Rng,
    budget: &mut u64,
    deepest: &mut usize,
    path: &mut Vec<Bb>,
) -> bool {
    if depth > *deepest {
        *deepest = depth;
    }
    if depth == p.m {
        return done == 0b1111;
    }
    if *budget == 0 {
        return false;
    }
    // Prune: not enough plays left to place the remaining frames.
    let remaining_frames = 4 - done.count_ones() as usize;
    if p.m - depth < remaining_frames {
        return false;
    }
    *budget -= 1;

    // Classify and filter the legal clean-crossing moves into priority tiers:
    //   2 = frame completion, 1 = crossing-creator (a cell on a pending segment),
    //   0 = other scaffold. Random within a tier (shuffle, then stable sort).
    let mut tiered: Vec<(i32, Bb)> = Vec::new();
    for m in generate_crossing_moves(p, board) {
        if frame_completed(&m, segments, done).is_some() {
            tiered.push((2, m));
            continue;
        }
        // Scaffold move: must not waste any pending frame's TW, and may add at
        // most one (non-TW) cell to a pending segment (the single crossing).
        let mut ok = true;
        let mut creates_crossing = false;
        for (i, (seg, tw)) in segments.iter().enumerate() {
            if done & (1 << i) != 0 {
                continue;
            }
            if !m.and(*tw).is_zero() {
                ok = false; // would consume a triple on a connector
                break;
            }
            let added = m.and(*seg).popcount();
            if board.and(*seg).popcount() + added >= 2 {
                ok = false; // a segment carries at most one crossing pre-frame
                break;
            }
            if added == 1 {
                creates_crossing = true;
            }
        }
        if ok {
            tiered.push((if creates_crossing { 1 } else { 0 }, m));
        }
    }
    if tiered.is_empty() {
        return false;
    }
    rng.shuffle(&mut tiered); // random within tier (stable sort keeps tiers)
    tiered.sort_by_key(|&(t, _)| std::cmp::Reverse(t));

    for (_, m) in tiered {
        let nd = match frame_completed(&m, segments, done) {
            Some(i) => done | (1 << i),
            None => done,
        };
        let child = board.or(m);
        path.push(m);
        if frame_descend(p, segments, &child, depth + 1, nd, rng, budget, deepest, path) {
            return true;
        }
        path.pop();
    }
    false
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
