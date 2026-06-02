//! Converter behaviour on the wider (multi-overlap, variable-length) family.
//! A single play may cross several earlier perpendicular words, so its word
//! reuses several cells; `from_played` must record every one. These checks
//! build supports by hand (no generator) to pin the conversion down exactly.

use scrabble_support::bitboard::Bb;
use scrabble_support::params::Params;
use scrabble_support::sample::{sample, Bias, Family, Played};
use scrabble_support::topology::{Topology, Turn};

/// Board cells of a turn's word, from (direction, origin, length) alone.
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

fn block(cells: &[(usize, usize)]) -> Bb {
    let mut b = Bb::ZERO;
    for &(r, c) in cells {
        b.set(r, c);
    }
    b
}

fn played(blocks: Vec<Bb>) -> Played {
    let support = blocks.iter().fold(Bb::ZERO, |a, b| a.or(*b));
    Played { support, blocks }
}

#[test]
fn converter_records_every_overlap_of_a_weaving_word() {
    let p = Params::new(11, 3, 4);
    // Opener H (5,4)-(5,6); two verticals dropping from (5,4) and (5,6) to row 8;
    // then a horizontal word on row 8 weaving cols 3..=7 — new tiles at cols
    // 3,5,7, reusing (8,4) and (8,6) where the two verticals cross row 8.
    let played = played(vec![
        block(&[(5, 4), (5, 5), (5, 6)]), // turn 1 opener
        block(&[(6, 4), (7, 4), (8, 4)]), // turn 2 vertical, col 4
        block(&[(6, 6), (7, 6), (8, 6)]), // turn 3 vertical, col 6
        block(&[(8, 3), (8, 5), (8, 7)]), // turn 4 weave, reuses (8,4),(8,6)
    ]);

    let topo = Topology::from_played(&p, &played);
    let w = &topo.turns[3].word;
    assert_eq!(w.direction, 'H');
    assert_eq!((w.row, w.col), (8, 3));
    assert_eq!(w.length, 5, "word spans cols 3..=7 (3 new + 2 reused)");
    // Two reused cells: col4 at word-index 2 (crosses turn 2 at its index 4),
    // col6 at word-index 4 (crosses turn 3 at its index 4).
    let mut got: Vec<_> = w
        .overlaps
        .iter()
        .map(|o| (o.index, o.cross_turn, o.cross_index))
        .collect();
    got.sort();
    assert_eq!(got, vec![(2, 2, 4), (4, 3, 4)]);
}

#[test]
fn crossing_sampler_reaches_a_full_support_that_converts() {
    let p = Params::standard();
    // The crossing family is a superset of the clean tree, so a full 98-cell
    // support is at least as reachable. Seed/attempts mirror the clean test.
    let report = sample(&p, 1, 7, 2000, Bias::Sparse, Family::Crossing);
    assert!(
        !report.supports.is_empty(),
        "crossing sampler reaches a full support (deepest {}/{})",
        report.deepest,
        p.m
    );

    for played in &report.supports {
        assert_eq!(played.support.popcount(), 98, "perfect 98-cell support");
        assert!(p.is_connected_centred(&played.support));

        // Conversion must not trip the contiguity / crossing invariants.
        let topo = Topology::from_played(&p, played);
        assert_eq!(topo.turns.len(), p.m);

        let mut edges = 0usize;
        for t in &topo.turns {
            if t.id == 1 {
                assert!(t.word.overlaps.is_empty(), "opener reuses nothing");
            } else {
                assert!(!t.word.overlaps.is_empty(), "a later play crosses earlier");
                let cells = word_cells(t);
                for o in &t.word.overlaps {
                    assert!(o.cross_turn < t.id, "crossing a strictly earlier play");
                    // The reused cell named on both sides must be the same board
                    // cell, and the crossing must be perpendicular.
                    let parent = &topo.turns[o.cross_turn - 1];
                    assert_ne!(parent.word.direction, t.word.direction, "perpendicular");
                    assert_eq!(
                        cells[o.index - 1],
                        word_cells(parent)[o.cross_index - 1],
                        "overlap cell agrees across the two crossing words"
                    );
                }
            }
            edges += t.word.overlaps.len();
        }
        // A spanning structure over m plays needs >= m-1 crossings; the wider
        // family may add more (cycles / multi-overlap).
        assert!(edges >= p.m - 1, "at least a spanning tree's worth of crossings");
    }
}
