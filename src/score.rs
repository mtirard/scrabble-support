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

use crate::premium::Premiums;
use crate::profile::Profile;
use crate::topology::Topology;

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

/// The 19-field structural aggregate. **Thin shim over [`Profile::of`]** since
/// ADR-0006 — the single `word_cells` traversal lives in `profile.rs`; this name
/// is kept so `harness`/`tests` import paths don't churn.
pub fn features(prem: &Premiums, topo: &Topology) -> Features {
    Profile::of(prem, topo).features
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
///
/// **Thin shim over [`Profile::of`]** since ADR-0006 — the leverage map is built
/// in the same single traversal that produces [`Features`].
pub fn upper_bound(prem: &Premiums, topo: &Topology) -> u32 {
    Profile::of(prem, topo).upper_bound
}
