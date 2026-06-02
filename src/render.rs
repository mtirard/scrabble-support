//! ASCII rendering of a support, with premium squares shown on empty cells.

use crate::bitboard::Bb;
use crate::params::Params;
use crate::premium::Premiums;

/// Play-order map: each occupied cell shows the capital letter of the play that
/// placed it (block 0 = `A`, ... block 13 = `N`); empty cells are `.`. Reused
/// tiles keep the letter of the play that first laid them. This encodes one
/// valid order in which the board can be built.
pub fn render_order(p: &Params, blocks: &[Bb]) -> String {
    let mut grid = vec![vec!['.'; p.n]; p.n];
    for (i, block) in blocks.iter().enumerate() {
        let letter = (b'A' + i as u8) as char;
        for (r, c) in block.cells() {
            grid[r][c] = letter;
        }
    }
    let mut out = String::new();
    for row in &grid {
        for &ch in row {
            out.push(ch);
            out.push(' ');
        }
        out.push('\n');
    }
    out
}

/// `#` = occupied; on empties, premium type (T/d/t/l for TW/DW/TL/DL) or `.`.
pub fn render(p: &Params, prem: &Premiums, s: &Bb) -> String {
    let mut out = String::new();
    for r in 0..p.n {
        for c in 0..p.n {
            let ch = if s.get(r, c) {
                '#'
            } else if prem.tw.get(r, c) {
                'W'
            } else if prem.dw.get(r, c) {
                'w'
            } else if prem.tl.get(r, c) {
                'L'
            } else if prem.dl.get(r, c) {
                'l'
            } else {
                '.'
            };
            out.push(ch);
            out.push(' ');
        }
        out.push('\n');
    }
    out
}
