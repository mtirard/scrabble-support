//! Convert a sampled clean-crossing-tree support (a `Played`: support + play
//! order) into a *game topology* — the geometric skeleton a dictionary filler
//! solves over. Letters and words are still unknown here; what we pin down is
//! per turn: its line, origin, length, and the single overlap that crosses it
//! into exactly one earlier word.
//!
//! Only supports produced by `movegen::generate_clean_moves` convert correctly:
//! the opener is `p.k` cells and every later play is `p.k` new cells sharing
//! exactly one in-line cell with the existing structure (see ADR-0002). For
//! such a support each non-opener turn contributes exactly one intersection, so
//! the `m` turns and `m-1` intersections form a tree rooted at the opener.

use crate::bitboard::{Bb, STRIDE};
use crate::legality::{line_of, Line};
use crate::params::Params;
use crate::sample::Played;

/// Where a turn crosses an earlier turn: `index` is the 1-based position of the
/// overlap cell within *this* turn's word; `cross_turn` / `cross_index` name the
/// earlier turn whose word laid that cell and the 1-based position within it.
/// The two characters at those positions must agree — the filler's crossing
/// constraint.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub struct Overlap {
    pub index: usize,
    pub cross_turn: usize,
    pub cross_index: usize,
}

/// One play, geometrically. `id` is 1-based in play order (opener = 1).
/// `direction` is `'H'` (along a row) or `'V'` (down a column); `(row, col)` is
/// the word's origin (its minimal cell); `length` is `p.k` for the opener and
/// `p.k + 1` otherwise. `overlap` is `None` only for the opener.
#[derive(Clone, Debug)]
pub struct Turn {
    pub id: usize,
    pub direction: char,
    pub row: usize,
    pub col: usize,
    pub length: usize,
    pub overlap: Option<Overlap>,
}

#[derive(Clone, Debug)]
pub struct Topology {
    pub n: usize,
    pub k: usize,
    pub m: usize,
    pub turns: Vec<Turn>,
}

/// The full cell span of a word given its line and its new cells plus the
/// occupancy that preceded it. The span is the new cells together with the one
/// occupied in-line neighbour (the overlap); for the opener (`occ_before`
/// empty) the span is just the new cells.
struct Span {
    direction: char,
    origin: (usize, usize),
    /// span cells in word order (ascending r for 'V', ascending c for 'H').
    cells: Vec<(usize, usize)>,
}

fn line_mask<'a>(p: &'a Params, new: &Bb) -> (&'a Bb, char) {
    match line_of(new).expect("a play occupies a single line") {
        Line::Row(r) => (&p.row[r], 'H'),
        Line::Col(c) => (&p.col[c], 'V'),
    }
}

fn span_of(p: &Params, new: &Bb, occ_before: &Bb) -> Span {
    let (line, direction) = line_mask(p, new);
    // The overlap is the unique occupied in-line neighbour of the new cells.
    let overlap = new.dilate().and(*occ_before).and(*line);
    debug_assert!(
        occ_before.is_zero() || overlap.popcount() == 1,
        "a clean play has exactly one overlap cell"
    );
    let span = new.or(overlap);
    let mut cells = span.cells(); // sorted by flat index = word order
    // `cells()` sorts by 16*r + c, which is word order for both orientations.
    cells.sort_by_key(|&(r, c)| STRIDE * r + c);
    let origin = cells[0];
    Span {
        direction,
        origin,
        cells,
    }
}

/// 1-based position of `cell` within `span.cells`.
fn index_in(span: &Span, cell: (usize, usize)) -> usize {
    span.cells.iter().position(|&c| c == cell).expect("cell in span") + 1
}

impl Topology {
    /// Reconstruct the topology by replaying the support's blocks in order.
    /// Panics in debug if `played` is not a clean-crossing-tree support.
    pub fn from_played(p: &Params, played: &Played) -> Topology {
        // First pass: each turn's full span and the cell each turn lays anew
        // (its block), so a later overlap can be traced back to its origin turn.
        let mut spans: Vec<Span> = Vec::with_capacity(played.blocks.len());
        let mut occ = Bb::ZERO;
        for block in &played.blocks {
            spans.push(span_of(p, block, &occ));
            occ = occ.or(*block);
        }

        let mut turns = Vec::with_capacity(played.blocks.len());
        let mut occ = Bb::ZERO;
        for (i, block) in played.blocks.iter().enumerate() {
            let span = &spans[i];
            let overlap = if occ.is_zero() {
                None // opener
            } else {
                let cell = block.dilate().and(occ).and({
                    let (line, _) = line_mask(p, block);
                    *line
                });
                let ocell = cell.cells()[0];
                // The earlier turn that laid `ocell` as a new cell.
                let cross_turn = played
                    .blocks
                    .iter()
                    .position(|b| b.get(ocell.0, ocell.1))
                    .expect("overlap cell was laid by some earlier play");
                Some(Overlap {
                    index: index_in(span, ocell),
                    cross_turn: cross_turn + 1,
                    cross_index: index_in(&spans[cross_turn], ocell),
                })
            };
            turns.push(Turn {
                id: i + 1,
                direction: span.direction,
                row: span.origin.0,
                col: span.origin.1,
                length: span.cells.len(),
                overlap,
            });
            occ = occ.or(*block);
        }

        Topology {
            n: p.n,
            k: p.k,
            m: p.m,
            turns,
        }
    }

    /// Serialise to filler-ready JSON (hand-rolled; the project is dep-free).
    pub fn to_json(&self) -> String {
        let mut s = String::new();
        s.push_str("{\n");
        s.push_str(&format!(
            "  \"params\": {{ \"n\": {}, \"k\": {}, \"m\": {} }},\n",
            self.n, self.k, self.m
        ));
        s.push_str("  \"turns\": [\n");
        for (i, t) in self.turns.iter().enumerate() {
            let overlap = match &t.overlap {
                None => "null".to_string(),
                Some(o) => format!(
                    "{{ \"index\": {}, \"cross\": {{ \"turn\": {}, \"index\": {} }} }}",
                    o.index, o.cross_turn, o.cross_index
                ),
            };
            s.push_str(&format!(
                "    {{ \"id\": {}, \"direction\": \"{}\", \"row\": {}, \"col\": {}, \"length\": {}, \"overlap\": {} }}{}\n",
                t.id,
                t.direction,
                t.row,
                t.col,
                t.length,
                overlap,
                if i + 1 < self.turns.len() { "," } else { "" }
            ));
        }
        s.push_str("  ]\n}\n");
        s
    }
}
