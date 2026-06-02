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
