//! Clean-crossing-tree generation + topology conversion.
//!
//! The clean family is the realizable, dictionary-scoreable subclass: an opener
//! of K tiles plus single-overlap (K+1)-letter words, each crossing exactly one
//! earlier word with no incidental adjacency. These checks pin that geometry
//! down independently of the generator's own bookkeeping.

use std::collections::HashSet;

use scrabble_support::bitboard::Bb;
use scrabble_support::movegen::{generate_clean_moves, generate_crossing_moves, generate_openers};
use scrabble_support::params::Params;
use scrabble_support::sample::{sample, Bias, Family};
use scrabble_support::topology::{Topology, Turn};

/// Every clean move touches the existing structure at *exactly one* cell, and
/// that contact cell is in-line with the move (the crossing point), never a
/// perpendicular brush.
#[test]
fn clean_moves_have_a_single_in_line_contact() {
    let p = Params::standard();
    // The centred horizontal opener.
    let opener = generate_openers(&p)
        .into_iter()
        .find(|b| b.cells().iter().all(|&(r, _)| r == p.n / 2))
        .expect("a horizontal opener exists");

    let moves = generate_clean_moves(&p, &opener);
    assert!(!moves.is_empty(), "the opener admits clean crossings");

    for m in &moves {
        assert_eq!(m.popcount() as usize, p.k, "K new tiles");
        // Exactly one occupied contact, by the clean characterisation.
        let contact = m.dilate().and(opener);
        assert_eq!(contact.popcount(), 1, "single overlap cell");
        // The 7 new cells + the overlap form a contiguous (K+1)-run in a line.
        let span = m.or(contact);
        assert_eq!(span.popcount() as usize, p.k + 1);
        let cells = span.cells();
        let same_row = cells.iter().all(|&(r, _)| r == cells[0].0);
        let same_col = cells.iter().all(|&(_, c)| c == cells[0].1);
        assert!(same_row ^ same_col, "span lies in exactly one line");
    }
}

/// A move that would brush an occupied cell perpendicularly (forming an
/// incidental second word) must be rejected.
#[test]
fn clean_moves_reject_incidental_adjacency() {
    let p = Params::standard();
    let c = p.n / 2;
    // Horizontal opener on the centre row, columns [c-3, c+3].
    let mut opener = Bb::ZERO;
    for col in (c - 3)..=(c + 3) {
        opener.set(c, col);
    }
    let moves = generate_clean_moves(&p, &opener);

    // No produced move may place a new cell orthogonally adjacent to an opener
    // cell other than through its single overlap.
    for m in &moves {
        let contact = m.dilate().and(opener);
        assert_eq!(contact.popcount(), 1, "no incidental adjacency survives");
    }
    // Concretely: a horizontal play on the row directly above the opener would
    // run parallel and brush many opener cells — it must never appear.
    let parallel_brush = moves.iter().any(|m| {
        m.cells().iter().all(|&(r, _)| r == c - 1)
    });
    assert!(!parallel_brush, "a parallel brushing play is not clean");
}

/// The crossing generator admits a word that crosses *several* earlier
/// perpendicular words at once — something `generate_clean_moves` (capped at one
/// overlap) rejects. Two verticals drop from a horizontal opener; a weave on the
/// row below threads between them, reusing one cell of each.
#[test]
fn crossing_moves_admit_a_multi_overlap_weave() {
    let p = Params::new(11, 3, 4);
    let mut occ = Bb::ZERO;
    for &(r, c) in &[
        (5, 4), (5, 5), (5, 6), // opener
        (6, 4), (7, 4), (8, 4), // vertical col 4
        (6, 6), (7, 6), (8, 6), // vertical col 6
    ] {
        occ.set(r, c);
    }
    // The weave: new tiles at (8,3),(8,5),(8,7), reusing (8,4) and (8,6).
    let mut weave = Bb::ZERO;
    for &(r, c) in &[(8, 3), (8, 5), (8, 7)] {
        weave.set(r, c);
    }

    let crossing = generate_crossing_moves(&p, &occ);
    assert!(
        crossing.iter().any(|m| *m == weave),
        "the crossing generator finds the two-overlap weave"
    );
    assert!(
        !generate_clean_moves(&p, &occ).iter().any(|m| *m == weave),
        "the single-overlap clean generator cannot"
    );
    // Every crossing move places exactly K new cells and touches the structure.
    for m in &crossing {
        assert_eq!(m.popcount() as usize, p.k, "K new tiles");
        assert!(!m.dilate().and(occ).is_zero(), "connected to the structure");
    }
}

/// Word cells of a turn, recomputed from (direction, origin, length) alone —
/// independent of the converter's internals.
fn word_cells(t: &Turn) -> Vec<(usize, usize)> {
    let w = &t.word;
    (0..w.length)
        .map(|i| match w.direction {
            'H' => (w.row, w.col + i),
            'V' => (w.row + i, w.col),
            d => panic!("bad direction {d}"),
        })
        .collect()
}

#[test]
fn clean_support_converts_to_a_crossing_tree() {
    let p = Params::standard();
    // Clean sampler should reach a full 14-bingo support. (Seed/cap kept small:
    // clean-tree playouts are far harder to complete than dense ones, so this
    // uses a seed known to converge quickly.)
    let report = sample(&p, 1, 7, 1000, Bias::Sparse, Family::Tree);
    assert!(
        !report.supports.is_empty(),
        "clean sampler reaches full supports (deepest {}/{})",
        report.deepest,
        p.m
    );

    for played in &report.supports {
        assert_eq!(played.support.popcount(), 98, "perfect 98-cell support");
        assert!(p.is_connected_centred(&played.support));

        let topo = Topology::from_played(&p, played);
        assert_eq!(topo.turns.len(), p.m, "m turns");

        // Opener: K cells, no overlap. Others: K+1 cells, one overlap, parent
        // strictly earlier — so the m-1 edges form a tree rooted at turn 1.
        let mut all_cells: HashSet<(usize, usize)> = HashSet::new();
        let mut edges = 0;
        for t in &topo.turns {
            let cells = word_cells(t);
            // every cell on-board
            assert!(cells.iter().all(|&(r, c)| r < p.n && c < p.n));
            match t.word.overlaps.as_slice() {
                [] => {
                    assert_eq!(t.id, 1, "only the opener has no overlap");
                    assert_eq!(t.word.length, p.k);
                }
                [o] => {
                    assert_eq!(t.word.length, p.k + 1);
                    assert!(o.cross_turn < t.id, "parent precedes child");
                    edges += 1;

                    // Independent crossing check: the two words meet at exactly
                    // one cell, perpendicularly, at the recorded positions.
                    let parent = &topo.turns[o.cross_turn - 1];
                    assert_ne!(parent.word.direction, t.word.direction, "crossing is perpendicular");
                    let pc = word_cells(parent);
                    let here = cells[o.index - 1];
                    assert_eq!(here, pc[o.cross_index - 1], "overlap cell agrees");
                    let shared: Vec<_> = cells.iter().filter(|x| pc.contains(x)).collect();
                    assert_eq!(shared.len(), 1, "exactly one shared cell");
                    assert_eq!(*shared[0], here);
                }
                _ => panic!("a clean-tree turn has at most one overlap"),
            }
            all_cells.extend(cells);
        }
        assert_eq!(edges, p.m - 1, "tree has m-1 edges");
        // Union of all word cells is exactly the 98-cell support.
        assert_eq!(all_cells.len(), 98, "words tile the whole support");
        for &(r, c) in &all_cells {
            assert!(played.support.get(r, c));
        }
    }
}
