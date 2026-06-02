//! Standard 15x15 Scrabble premium-square masks. Only meaningful for N=15;
//! other board sizes get empty masks (premiums are a target-board concept).
//!
//! Built from the rows 0..=7 layout and mirrored top<->bottom (r -> 14-r); each
//! row's column list is already left-right symmetric, so the result has the full
//! D4 symmetry (asserted in tests).

use crate::bitboard::Bb;

#[derive(Clone, Default)]
pub struct Premiums {
    pub tw: Bb, // triple word
    pub dw: Bb, // double word (centre is a DW star)
    pub tl: Bb, // triple letter
    pub dl: Bb, // double letter
}

// (row, [cols]) for rows 0..=7 only; mirrored to 8..=14.
const TW_TOP: &[(usize, &[usize])] = &[(0, &[0, 7, 14]), (3, &[]), (7, &[0, 14])];
const DW_TOP: &[(usize, &[usize])] = &[
    (1, &[1, 13]),
    (2, &[2, 12]),
    (3, &[3, 11]),
    (4, &[4, 10]),
    (7, &[7]), // centre star
];
const TL_TOP: &[(usize, &[usize])] = &[(1, &[5, 9]), (5, &[1, 5, 9, 13])];
const DL_TOP: &[(usize, &[usize])] = &[
    (0, &[3, 11]),
    (2, &[6, 8]),
    (3, &[0, 7, 14]),
    (6, &[2, 6, 8, 12]),
    (7, &[3, 11]),
];

fn build(top: &[(usize, &[usize])]) -> Bb {
    let mut b = Bb::ZERO;
    for &(r, cols) in top {
        for &c in cols {
            b.set(r, c);
            if r != 7 {
                b.set(14 - r, c); // top<->bottom mirror
            }
        }
    }
    b
}

impl Premiums {
    pub fn standard() -> Premiums {
        Premiums {
            tw: build(TW_TOP),
            dw: build(DW_TOP),
            tl: build(TL_TOP),
            dl: build(DL_TOP),
        }
    }

    /// Masks for a board of side `n`; non-standard sizes get all-empty masks.
    pub fn for_board(n: usize) -> Premiums {
        if n == 15 {
            Premiums::standard()
        } else {
            Premiums::default()
        }
    }
}
