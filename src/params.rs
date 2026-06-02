//! Board parameters (N, K, m) plus the derived masks and centre.

use crate::bitboard::{bit_index, Bb, STRIDE};

#[derive(Clone, Debug)]
pub struct Params {
    /// Board side length.
    pub n: usize,
    /// New tiles per play (rack size).
    pub k: usize,
    /// Number of plays in a perfect support.
    pub m: usize,
    /// Flat bit index of the centre cell.
    pub centre_bit: usize,
    /// All cells inside the N x N board (pad excluded).
    pub board_mask: Bb,
    /// Per-row masks, `row[r]` = the N cells of row r.
    pub row: Vec<Bb>,
    /// Per-column masks, `col[c]` = the N cells of column c.
    pub col: Vec<Bb>,
}

impl Params {
    pub fn new(n: usize, k: usize, m: usize) -> Params {
        assert!(n <= 15, "stride-16 layout supports N <= 15");
        let centre = n / 2;
        let centre_bit = bit_index(centre, centre);

        let mut board_mask = Bb::ZERO;
        let mut row = vec![Bb::ZERO; n];
        let mut col = vec![Bb::ZERO; n];
        for r in 0..n {
            for c in 0..n {
                board_mask.set(r, c);
                row[r].set(r, c);
                col[c].set(r, c);
            }
        }

        Params {
            n,
            k,
            m,
            centre_bit,
            board_mask,
            row,
            col,
        }
    }

    #[inline]
    pub fn centre(&self) -> Bb {
        Bb::from_bit(self.centre_bit)
    }

    /// Standard Scrabble toy instance.
    pub fn toy(m: usize) -> Params {
        Params::new(7, 3, m)
    }

    /// Standard Scrabble target instance.
    pub fn standard() -> Params {
        Params::new(15, 7, 14)
    }

    /// Connected (via centre flood-fill) and contains the centre.
    pub fn is_connected_centred(&self, b: &Bb) -> bool {
        if b.is_zero() || !b.get_bit(self.centre_bit) {
            return false;
        }
        let mut region = self.centre();
        loop {
            let grown = region.or(b.and(region.dilate()));
            if grown == region {
                break;
            }
            region = grown;
        }
        region == *b
    }

    /// Bits of `line` lying in the closed interval [lo, hi] (flat indices).
    pub fn line_interval(&self, line: &Bb, lo: usize, hi: usize) -> Bb {
        let mut out = Bb::ZERO;
        for idx in line.bits() {
            if idx >= lo && idx <= hi {
                out = out.or(Bb::from_bit(idx));
            }
        }
        out
    }

    #[allow(dead_code)]
    pub fn stride(&self) -> usize {
        STRIDE
    }
}
