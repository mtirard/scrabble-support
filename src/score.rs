//! Topology-aware structural features and the analytic, solver-independent score
//! ceiling (ADR-0005). The old order-independent proxy counted *all* occupied
//! premium cells and ignored reuse and word-multiplier structure; these features
//! are computed over the `Topology`'s words, so premiums count only the tile that
//! first lays them, word-multipliers stack per word, and the reuse term is first
//! class. Tags below mirror ADR-0005 Appendix A ([R] = computed here).
//!
//! All features are dictionary-free (they need only the topology and the premium
//! masks). The static dictionary-aware metrics (Appendix A.F) and the exotic
//! spectral/homology ones (computed in WL from the emitted substrate) live
//! elsewhere.

use crate::bitboard::Bb;
use crate::canon::d4_images;
use crate::fill::word_cells;
use crate::params::Params;
use crate::premium::Premiums;
use crate::topology::{Topology, Word};
use crate::words::{BAG, VALUES};

#[derive(Clone, Debug, Default)]
pub struct Features {
    // A. Premium exploitation — *new tiles only* (each cell is new in one word).
    pub tw: u32,
    pub dw: u32,
    pub tl: u32,
    pub dl: u32,
    /// Σ over words of the word-multiplier its new tiles earn (×1 if none).
    pub word_mult_sum: u32,
    /// Largest single-word multiplier (×4/×6/×9 = stacked word premiums).
    pub max_word_mult: u32,
    /// Words whose new tiles stack ≥2 word premiums (multiplier ≥ 4).
    pub stacked_words: u32,
    /// New tiles on a letter premium *inside* a word-multiplied word (double-dip).
    pub double_dip: u32,

    // B. Reuse term (ADR-0004's lever).
    /// Total reused cells across all words = crossing-graph edge count.
    pub total_reuse: u32,
    /// Most overlaps carried by a single word (multi-crossing weave).
    pub max_overlaps_per_word: u32,
    /// Reused cells sitting on any premium square.
    pub reuse_on_premium: u32,

    // C. Word geometry.
    pub word_count: u32,
    pub word_len_sum: u32,
    pub longest_word: u32,
    /// Words longer than K+1 (the tree family's fixed length).
    pub words_over_kp1: u32,

    // D. Crossing-graph topology (nodes = turns, edges = overlaps).
    /// edges − (m−1): distance from a tree (0 for the clean crossing-tree family).
    pub cyclomatic: u32,
    /// Largest crossing-graph node degree (own overlaps + times reused).
    pub max_degree: u32,

    // E. Board-spatial / shape.
    /// Occupied fraction of the support's axis-aligned bounding box.
    pub bbox_fill: f64,
    /// Euclidean distance of the occupied centroid from the board centre.
    pub centroid_offset: f64,
    /// Min L1 distance (cells differing) to a non-identity D4 image of the support.
    pub symmetry_residual: u32,
}

/// Word multiplier a word's *new* tiles earn (reused cells contribute none).
fn word_mult(prem: &Premiums, word: &Word) -> u32 {
    let mut m = 1u32;
    for (i, &(r, c)) in word_cells(word).iter().enumerate() {
        if word.overlaps.iter().any(|o| o.index - 1 == i) {
            continue; // reused tile: no word premium
        }
        if prem.tw.get(r, c) {
            m *= 3;
        } else if prem.dw.get(r, c) {
            m *= 2;
        }
    }
    m
}

/// The support's occupied cell-set (union of every word's cells).
fn occupied(topo: &Topology) -> Bb {
    let mut b = Bb::ZERO;
    for t in &topo.turns {
        for (r, c) in word_cells(&t.word) {
            b.set(r, c);
        }
    }
    b
}

fn board_spatial(topo: &Topology) -> (f64, f64, u32) {
    let p = Params::new(topo.n, topo.k, topo.m);
    let occ = occupied(topo);
    let cells = occ.cells();
    let n = cells.len() as f64;

    let (mut rmin, mut rmax, mut cmin, mut cmax) = (usize::MAX, 0usize, usize::MAX, 0usize);
    let (mut rsum, mut csum) = (0f64, 0f64);
    for &(r, c) in &cells {
        rmin = rmin.min(r);
        rmax = rmax.max(r);
        cmin = cmin.min(c);
        cmax = cmax.max(c);
        rsum += r as f64;
        csum += c as f64;
    }
    let bbox_area = ((rmax - rmin + 1) * (cmax - cmin + 1)) as f64;
    let bbox_fill = n / bbox_area;

    let centre = (topo.n / 2) as f64;
    let (rc, cc) = (rsum / n, csum / n);
    let centroid_offset = ((rc - centre).powi(2) + (cc - centre).powi(2)).sqrt();

    let symmetry_residual = d4_images(&p, &occ)
        .iter()
        .skip(1) // image 0 is the identity
        .map(|img| occ.xor(*img).popcount())
        .min()
        .unwrap_or(0);

    (bbox_fill, centroid_offset, symmetry_residual)
}

pub fn features(prem: &Premiums, topo: &Topology) -> Features {
    let m = topo.turns.len() as u32;
    let kp1 = topo.k + 1;

    let mut f = Features {
        word_count: m,
        ..Default::default()
    };

    // Crossing-graph degree accumulator (per turn id, 1-based).
    let mut degree = vec![0u32; topo.turns.len() + 1];

    for t in &topo.turns {
        let w = &t.word;
        let cells = word_cells(w);

        f.word_len_sum += w.length as u32;
        f.longest_word = f.longest_word.max(w.length as u32);
        if w.length > kp1 {
            f.words_over_kp1 += 1;
        }

        let wm = word_mult(prem, w);
        f.word_mult_sum += wm;
        f.max_word_mult = f.max_word_mult.max(wm);
        if wm >= 4 {
            f.stacked_words += 1;
        }

        // New-tile premium counts and the double-dip (letter premium under a word
        // multiplier). Each cell is a new tile in exactly one word.
        for (i, &(r, c)) in cells.iter().enumerate() {
            if w.overlaps.iter().any(|o| o.index - 1 == i) {
                continue;
            }
            if prem.tw.get(r, c) {
                f.tw += 1;
            }
            if prem.dw.get(r, c) {
                f.dw += 1;
            }
            let on_tl = prem.tl.get(r, c);
            let on_dl = prem.dl.get(r, c);
            if on_tl {
                f.tl += 1;
            }
            if on_dl {
                f.dl += 1;
            }
            if (on_tl || on_dl) && wm >= 2 {
                f.double_dip += 1;
            }
        }

        // Reuse + crossing-graph edges.
        let no = w.overlaps.len() as u32;
        f.total_reuse += no;
        f.max_overlaps_per_word = f.max_overlaps_per_word.max(no);
        degree[t.id] += no;
        for o in &w.overlaps {
            degree[o.cross_turn] += 1;
            let (r, c) = cells[o.index - 1];
            if prem.tw.get(r, c) || prem.dw.get(r, c) || prem.tl.get(r, c) || prem.dl.get(r, c) {
                f.reuse_on_premium += 1;
            }
        }
    }

    f.cyclomatic = f.total_reuse.saturating_sub(m.saturating_sub(1));
    f.max_degree = degree.iter().copied().max().unwrap_or(0);

    let (bbox_fill, centroid_offset, symmetry_residual) = board_spatial(topo);
    f.bbox_fill = bbox_fill;
    f.centroid_offset = centroid_offset;
    f.symmetry_residual = symmetry_residual;

    f
}

/// Letter multiplier of a single cell (1, 2, or 3).
fn letter_mult(prem: &Premiums, r: usize, c: usize) -> u32 {
    if prem.tl.get(r, c) {
        3
    } else if prem.dl.get(r, c) {
        2
    } else {
        1
    }
}

/// The 98 tile point values of the bag, sorted descending (blanks excluded — they
/// score 0 and only ever displace a real tile at a loss, so the ceiling uses none).
fn bag_values_desc() -> Vec<u32> {
    let mut v = Vec::with_capacity(98);
    for l in 0..26 {
        for _ in 0..BAG[l] {
            v.push(VALUES[l]);
        }
    }
    v.sort_unstable_by(|a, b| b.cmp(a));
    v
}

/// Analytic, solver-independent upper bound on a topology's total score.
///
/// Multipliers are geometrically fixed by the topology, not by the letters, so
/// each new-tile cell `c` carries a fixed *leverage*
/// `L(c) = letter_mult(c)·word_mult(w₀) + Σ_{w reusing c} word_mult(w)`,
/// where `w₀` is the word that first lays `c` and the sum is over later words that
/// reuse it (≤1 in the clean crossing family — one perpendicular word per cell).
/// Then `total = 50·m + Σ_c value(c)·L(c)`. The 98 new tiles carry exactly the
/// bag's values, so the ceiling pairs the largest values with the largest
/// leverages (rearrangement inequality). This drops only the dictionary / word-
/// validity constraint — the very thing the weak solver is tied to.
pub fn upper_bound(prem: &Premiums, topo: &Topology) -> u32 {
    // Index new-tile cells by flat (r,c) so reuse leverage can be added to the
    // physical tile, wherever it was first laid.
    use std::collections::HashMap;
    let mut leverage: HashMap<(usize, usize), u32> = HashMap::new();

    let wmults: Vec<u32> = topo.turns.iter().map(|t| word_mult(prem, &t.word)).collect();

    for (ti, t) in topo.turns.iter().enumerate() {
        let w = &t.word;
        let cells = word_cells(w);
        for (i, &(r, c)) in cells.iter().enumerate() {
            if w.overlaps.iter().any(|o| o.index - 1 == i) {
                // Reused here: this word's multiplier pays out on the existing tile.
                *leverage.entry((r, c)).or_insert(0) += wmults[ti];
            } else {
                // New tile of this word: letter premium × this word's multiplier.
                *leverage.entry((r, c)).or_insert(0) += letter_mult(prem, r, c) * wmults[ti];
            }
        }
    }

    let mut levs: Vec<u32> = leverage.into_values().collect();
    levs.sort_unstable_by(|a, b| b.cmp(a));
    let values = bag_values_desc();

    let uplift: u32 = levs.iter().zip(values.iter()).map(|(&l, &v)| l * v).sum();
    50 * topo.turns.len() as u32 + uplift
}
