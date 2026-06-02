//! The legality predicate (spec Appendix A). Depends ONLY on the current
//! occupancy `occ` and the proposed `new` cells — never on play history. That
//! memorylessness is what licenses canonical dedup of partial states.

use crate::bitboard::Bb;
use crate::params::Params;

/// Which single line `new` occupies, if any.
pub enum Line {
    Row(usize),
    Col(usize),
}

/// Returns the line of `new` iff all its cells share one row or one column.
pub fn line_of(new: &Bb) -> Option<Line> {
    let cells = new.cells();
    if cells.is_empty() {
        return None;
    }
    let (r0, c0) = cells[0];
    if cells.iter().all(|&(r, _)| r == r0) {
        Some(Line::Row(r0))
    } else if cells.iter().all(|&(_, c)| c == c0) {
        Some(Line::Col(c0))
    } else {
        None
    }
}

/// Is `new` a contiguous run within its line? (used only for the opener)
fn contiguous(new: &Bb) -> bool {
    let bits = new.bits();
    // bits come out sorted ascending; for a row the step is 1, for a column
    // the step is STRIDE. A single contiguous run has constant step.
    if bits.len() <= 1 {
        return true;
    }
    let step = bits[1] - bits[0];
    bits.windows(2).all(|w| w[1] - w[0] == step)
}

/// The full legality check for placing `new` onto `occ`.
pub fn is_legal_play(p: &Params, occ: &Bb, new: &Bb) -> bool {
    if new.popcount() as usize != p.k {
        return false;
    }
    if !new.and(*occ).is_zero() {
        return false; // not empty
    }
    let line_mask = match line_of(new) {
        None => return false,
        Some(Line::Row(r)) => p.row[r],
        Some(Line::Col(c)) => p.col[c],
    };

    // gapless: the interval spanned by `new` within its line must be fully
    // occupied after placement (reused tiles already on board).
    let bits = new.bits();
    let (lo, hi) = (bits[0], bits[bits.len() - 1]);
    let span = p.line_interval(&line_mask, lo, hi);
    let placed = occ.or(*new);
    if !span.and_not(placed).is_zero() {
        return false;
    }

    if occ.is_zero() {
        // opener: K contiguous cells covering the centre
        return contiguous(new) && new.get_bit(p.centre_bit);
    }
    // connection: at least one new cell orthogonally touches an occupied cell
    !new.dilate().and(*occ).is_zero()
}
