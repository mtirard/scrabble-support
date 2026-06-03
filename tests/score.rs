//! Topology-aware support features and the analytic score ceiling (ADR-0005).
//! Hand-built topologies with known geometry/premium positions pin the catalogue
//! features and the upper bound down to exact integers.

use scrabble_support::premium::Premiums;
use scrabble_support::score::{features, upper_bound};
use scrabble_support::topology::{Overlap, Topology, Turn, Word};

fn turn(id: usize, direction: char, row: usize, col: usize, length: usize, overlaps: Vec<Overlap>) -> Turn {
    Turn { id, word: Word { direction, row, col, length, overlaps } }
}

fn ov(index: usize, cross_turn: usize, cross_index: usize) -> Overlap {
    Overlap { index, cross_turn, cross_index }
}

/// The weave of `tests/topology.rs`, hand-built (no converter): opener BCD-style
/// H run (5,4)-(5,6); two verticals dropping to row 8 from its ends; a horizontal
/// weave on row 8 reusing both verticals' (8,*) cells. K=3 so K+1=4.
/// Lengths 3,4,4,5; crossings 0,1,1,2 → 4 edges over 4 nodes (one cycle).
fn weave() -> Topology {
    Topology {
        n: 11,
        k: 3,
        m: 4,
        turns: vec![
            turn(1, 'H', 5, 4, 3, vec![]),
            turn(2, 'V', 5, 4, 4, vec![ov(1, 1, 1)]), // reuses (5,4)
            turn(3, 'V', 5, 6, 4, vec![ov(1, 1, 3)]), // reuses (5,6)
            turn(4, 'H', 8, 3, 5, vec![ov(2, 2, 4), ov(4, 3, 4)]), // reuses (8,4),(8,6)
        ],
    }
}

#[test]
fn word_geometry_counts_lengths_over_the_turns() {
    let prem = Premiums::for_board(11); // empty: isolates geometry
    let f = features(&prem, &weave());
    assert_eq!(f.word_count, 4);
    assert_eq!(f.word_len_sum, 3 + 4 + 4 + 5);
    assert_eq!(f.longest_word, 5);
    assert_eq!(f.words_over_kp1, 1, "only the length-5 weave exceeds K+1=4");
}

/// A length-8 word along row 0 from col 0 to col 7 covers TW at (0,0) and (0,7)
/// — a ×9 stack — and a DL at (0,3) (a letter premium *under* the word multiplier,
/// a double-dip). Geometry-only topology (centre/legality irrelevant to scoring).
fn row0_stacker() -> Topology {
    Topology { n: 15, k: 7, m: 1, turns: vec![turn(1, 'H', 0, 0, 8, vec![])] }
}

#[test]
fn premium_counts_new_tiles_and_word_multipliers_stack() {
    let f = features(&Premiums::standard(), &row0_stacker());
    assert_eq!((f.tw, f.dw, f.tl, f.dl), (2, 0, 0, 1), "two TW ends, one DL");
    assert_eq!(f.max_word_mult, 9, "TW × TW = ×9");
    assert_eq!(f.word_mult_sum, 9);
    assert_eq!(f.stacked_words, 1, "the word stacks ≥2 word premiums");
    assert_eq!(f.double_dip, 1, "the DL tile sits under the ×9 word multiplier");
}

/// Opener AB across the centre DW (7,7)-(7,8); a vertical through (7,7) reusing it.
fn centre_cross() -> Topology {
    Topology {
        n: 15,
        k: 2,
        m: 2,
        turns: vec![
            turn(1, 'H', 7, 7, 2, vec![]),
            turn(2, 'V', 6, 7, 3, vec![ov(2, 1, 1)]), // reuses centre (7,7)
        ],
    }
}

#[test]
fn reuse_and_crossing_graph_track_the_overlaps() {
    let prem = Premiums::standard();

    let f = features(&prem, &centre_cross());
    assert_eq!(f.total_reuse, 1);
    assert_eq!(f.max_overlaps_per_word, 1);
    assert_eq!(f.reuse_on_premium, 1, "the reused cell is the centre DW");
    assert_eq!(f.cyclomatic, 0, "a 2-node tree has no cycle");
    assert_eq!(f.max_degree, 1);

    // The weave has one cycle (4 edges, 4 nodes) and a doubly-crossed weave word.
    let g = features(&Premiums::for_board(11), &weave());
    assert_eq!(g.total_reuse, 4);
    assert_eq!(g.cyclomatic, 1, "4 edges − (4−1) = 1");
    assert_eq!(g.max_overlaps_per_word, 2, "the weave word crosses two verticals");
    assert_eq!(g.max_degree, 2);
}

/// A plus centred on (7,7): a 3-cell horizontal opener and a 3-cell vertical
/// through the centre. Five occupied cells in a 3×3 box, fully D4-symmetric.
fn plus() -> Topology {
    Topology {
        n: 15,
        k: 3,
        m: 2,
        turns: vec![
            turn(1, 'H', 7, 6, 3, vec![]),
            turn(2, 'V', 6, 7, 3, vec![ov(2, 1, 2)]), // reuses (7,7)
        ],
    }
}

#[test]
fn board_spatial_reflects_shape_and_symmetry() {
    let f = features(&Premiums::standard(), &plus());
    assert!(f.centroid_offset.abs() < 1e-9, "the plus is centred");
    assert_eq!(f.symmetry_residual, 0, "a plus is invariant under all of D4");
    assert!((f.bbox_fill - 5.0 / 9.0).abs() < 1e-9, "5 cells in a 3×3 box");
}

#[test]
fn upper_bound_pairs_best_tiles_with_best_leverage() {
    // centre_cross: leverages {(7,7): 1·2 + 1 = 3, (7,8): 2, (6,7): 1, (8,7): 1};
    // best 4 tile values 10,10,8,8 → 3·10+2·10+1·8+1·8 = 66; + 50·2 = 166.
    assert_eq!(upper_bound(&Premiums::standard(), &centre_cross()), 166);

    // row0_stacker: leverages [18,9,9,9,9,9,9,9] (DL doubles one, ×9 throughout);
    // best 8 tile values 10,10,8,8,5,4,4,4 → 567; + 50·1 = 617.
    assert_eq!(upper_bound(&Premiums::standard(), &row0_stacker()), 617);
}
