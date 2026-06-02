//! Move generation. A move is just its `new_mask` (the K new cells).
//!
//! For a non-opener play the K new cells are exactly a window of K *consecutive
//! empties* along a line: the cells strictly between them are already occupied,
//! so gaplessness holds by construction (reused tiles). We then keep only the
//! windows whose placement touches the existing structure (connection).

use crate::bitboard::Bb;
use crate::legality::is_legal_play;
use crate::params::Params;

/// Empties of one line as sorted flat bit indices.
fn line_empties(line: &Bb, occ: &Bb) -> Vec<usize> {
    line.and_not(*occ).bits()
}

fn mask_of(indices: &[usize]) -> Bb {
    let mut b = Bb::ZERO;
    for &i in indices {
        b = b.or(Bb::from_bit(i));
    }
    b
}

/// All legal non-opener plays onto a non-empty board.
pub fn generate_moves(p: &Params, occ: &Bb) -> Vec<Bb> {
    debug_assert!(!occ.is_zero(), "use generate_openers on the empty board");
    let mut out = Vec::new();
    let lines = p.row.iter().chain(p.col.iter());
    for line in lines {
        let empties = line_empties(line, occ);
        if empties.len() < p.k {
            continue;
        }
        for w in empties.windows(p.k) {
            let new = mask_of(w);
            // gaplessness holds by the consecutive-empties construction;
            // connection is the only remaining filter.
            if !new.dilate().and(*occ).is_zero() {
                out.push(new);
            }
        }
    }
    out
}

/// All legal *clean-crossing-tree* plays onto a non-empty board.
///
/// A clean play is `p.k` new cells that, together with exactly ONE already-
/// occupied "overlap" cell, form a contiguous word of `p.k + 1` cells in a
/// single line, such that the overlap is the play's ONLY contact with the
/// existing structure. Equivalently, in bitboard terms, over every window of
/// `p.k + 1` consecutive in-line cells (the candidate word span):
///   * exactly one span cell is occupied (the overlap / crossing point), and
///   * no new cell touches occupancy outside the span —
///     `(new.dilate() \ span) ∩ occ = ∅`.
///
/// That second condition does double duty: the two in-line cells flanking the
/// span must be empty (so the word is exactly `p.k + 1` long, not longer), and
/// no new cell may have an occupied perpendicular neighbour (so the play forms
/// exactly one word, crossing exactly one earlier — perpendicular — word). The
/// resulting supports are the realizable, dictionary-scoreable family: 1 opener
/// of `p.k` tiles plus `m-1` single-overlap words forming a crossing *tree*.
pub fn generate_clean_moves(p: &Params, occ: &Bb) -> Vec<Bb> {
    debug_assert!(!occ.is_zero(), "use generate_openers on the empty board");
    let word_len = p.k + 1; // p.k new tiles + 1 reused overlap
    let mut out = Vec::new();
    for line in p.row.iter().chain(p.col.iter()) {
        // bits() is sorted ascending with a constant in-line step (1 for a row,
        // STRIDE for a column), so a length-`word_len` window is contiguous.
        let cells = line.bits();
        if cells.len() < word_len {
            continue;
        }
        for w in cells.windows(word_len) {
            let span = mask_of(w);
            if span.and(*occ).popcount() != 1 {
                continue; // need exactly one crossing cell in the span
            }
            // The two in-line cells flanking the span must be empty, else the
            // word runs longer than word_len — a collinear *extension* of an
            // existing word, not a crossing. (When the overlap sits at a word
            // end this is the only thing ruling out a same-line continuation:
            // the far flank touches the overlap, not a new cell, so the
            // perpendicular check below would miss it.)
            let step = w[1] - w[0]; // 1 along a row, STRIDE down a column
            let mut flanks = Bb::from_bit(w[word_len - 1] + step);
            if w[0] >= step {
                flanks = flanks.or(Bb::from_bit(w[0] - step));
            }
            if !flanks.and(*occ).is_zero() {
                continue;
            }
            let new = span.and_not(*occ); // the p.k empty cells
            // No new cell may touch occupancy outside the span (a perpendicular
            // brush would form an incidental second word).
            if !new.dilate().and_not(span).and(*occ).is_zero() {
                continue;
            }
            out.push(new);
        }
    }
    out
}

/// All legal *clean crossing* plays onto a non-empty board — the wider family
/// that generalises [`generate_clean_moves`] along two axes: a play may cross
/// **several** earlier perpendicular words (multiple overlaps), and the word may
/// be **any length** `>= K+1` (not fixed at `K+1`).
///
/// A move is `p.k` new cells that are `p.k` consecutive entries in a line's empty
/// list — so the cells between consecutive new cells are already occupied
/// (reused), gapless by construction. The word is that run extended outward
/// through any contiguous occupied cells (so an overlap may sit at a word end).
/// A move is kept iff:
///   * it reuses at least one earlier cell (the crossing/connection), and
///   * no two reused cells are in-line adjacent — a run of `>= 2` would be a
///     *swallowed collinear word*, which this family excludes (and which the
///     converter's contiguity invariant forbids), so every reused cell is an
///     isolated perpendicular crossing, and
///   * no new cell touches occupancy outside the word's span — a perpendicular
///     brush would form an incidental second word (parallel adjacency, deferred).
///
/// `generate_clean_moves` is the special case of exactly one overlap and length
/// `K+1`; its outputs are a subset of these.
pub fn generate_crossing_moves(p: &Params, occ: &Bb) -> Vec<Bb> {
    debug_assert!(!occ.is_zero(), "use generate_openers on the empty board");
    let mut out = Vec::new();
    for line in p.row.iter().chain(p.col.iter()) {
        let line_cells = line.bits(); // sorted ascending, constant in-line step
        if line_cells.len() < 2 {
            continue;
        }
        let step = line_cells[1] - line_cells[0]; // 1 for a row, STRIDE for a col
        let empties = line_empties(line, occ);
        if empties.len() < p.k {
            continue;
        }
        for w in empties.windows(p.k) {
            let new = mask_of(w);
            // The word: the new cells extended outward through contiguous
            // occupied cells (an overlap may flank the new run at either end).
            let mut a = w[0];
            while a >= step && line.get_bit(a - step) && occ.get_bit(a - step) {
                a -= step;
            }
            let mut b = w[p.k - 1];
            while line.get_bit(b + step) && occ.get_bit(b + step) {
                b += step;
            }
            let span = p.line_interval(line, a, b);
            let reused = span.and(*occ);
            if reused.is_zero() {
                continue; // a crossing move reuses (and so connects via) >= 1 cell
            }
            // No two reused cells in-line adjacent (no swallowed collinear word).
            let rbits = reused.bits(); // sorted ascending
            if rbits.windows(2).any(|q| q[1] - q[0] == step) {
                continue;
            }
            // No new cell may touch occupancy outside the span (perpendicular
            // brush ⇒ incidental cross-word).
            if !new.dilate().and_not(span).and(*occ).is_zero() {
                continue;
            }
            out.push(new);
        }
    }
    out
}

/// All contiguous K-run openers through the centre, both orientations. The
/// engine canonicalises and dedups these down to the inequivalent few.
pub fn generate_openers(p: &Params) -> Vec<Bb> {
    let mut out = Vec::new();
    let centre = p.n / 2;
    // horizontal: row = centre, cols [c0, c0+k-1] covering `centre`
    for c0 in 0..=(p.n.saturating_sub(p.k)) {
        if centre >= c0 && centre <= c0 + p.k - 1 {
            let mut b = Bb::ZERO;
            for c in c0..c0 + p.k {
                b.set(centre, c);
            }
            out.push(b);
        }
    }
    // vertical
    for r0 in 0..=(p.n.saturating_sub(p.k)) {
        if centre >= r0 && centre <= r0 + p.k - 1 {
            let mut b = Bb::ZERO;
            for r in r0..r0 + p.k {
                b.set(r, centre);
            }
            out.push(b);
        }
    }
    // sanity: each is a legal opener onto the empty board
    out.retain(|b| is_legal_play(p, &Bb::ZERO, b));
    out
}
