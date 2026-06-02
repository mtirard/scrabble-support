//! ASCII rendering of a support, with premium squares shown on empty cells.

use crate::bitboard::Bb;
use crate::params::Params;
use crate::premium::Premiums;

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
