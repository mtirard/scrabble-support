//! Order-independent structural features of a support — the deferred, tunable
//! proxy for "good" (see CONTEXT.md). These are properties of the final cell-set
//! only; the order-dependent reuse re-scoring effect is deliberately excluded.

use crate::bitboard::Bb;
use crate::params::Params;
use crate::premium::Premiums;

#[derive(Clone, Debug, Default)]
pub struct Features {
    pub tw: u32,
    pub dw: u32,
    pub tl: u32,
    pub dl: u32,
    /// Maximal runs of length >= 2 in rows and columns (the "words").
    pub word_count: u32,
    /// Sum of those run lengths (rewards long words / dense crossing).
    pub word_len_sum: u32,
    /// Longest single run.
    pub longest_word: u32,
}

/// Maximal-run lengths (>= 2) across all rows and columns.
fn word_lengths(p: &Params, s: &Bb) -> Vec<u32> {
    let mut lens = Vec::new();
    let mut scan = |occupied: &dyn Fn(usize) -> bool| {
        let mut run = 0u32;
        for i in 0..p.n {
            if occupied(i) {
                run += 1;
            } else {
                if run >= 2 {
                    lens.push(run);
                }
                run = 0;
            }
        }
        if run >= 2 {
            lens.push(run);
        }
    };
    for r in 0..p.n {
        scan(&|c| s.get(r, c));
    }
    for c in 0..p.n {
        scan(&|r| s.get(r, c));
    }
    lens
}

pub fn features(p: &Params, prem: &Premiums, s: &Bb) -> Features {
    let lens = word_lengths(p, s);
    Features {
        tw: s.and(prem.tw).popcount(),
        dw: s.and(prem.dw).popcount(),
        tl: s.and(prem.tl).popcount(),
        dl: s.and(prem.dl).popcount(),
        word_count: lens.len() as u32,
        word_len_sum: lens.iter().sum(),
        longest_word: lens.iter().copied().max().unwrap_or(0),
    }
}

impl Features {
    /// A single tunable scalar score. Weights are a naive first guess — the
    /// point is a knob, not a calibrated model (letters are out of scope).
    pub fn weighted(&self) -> f64 {
        3.0 * self.tw as f64
            + 2.0 * self.dw as f64
            + 2.0 * self.tl as f64
            + 1.0 * self.dl as f64
            + 0.25 * self.word_len_sum as f64
    }
}
