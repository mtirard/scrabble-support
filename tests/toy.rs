//! Correctness oracle on the toy board (N=7, K=3). The engine count is
//! cross-checked three independent ways:
//!   1. hand count of canonical openers (depth 1),
//!   2. every emitted support is connected, centred, right-sized, and witnessed
//!      by the independent reachability oracle,
//!   3. a from-scratch brute-force polyomino enumeration filtered by the oracle
//!      must reproduce the engine's depth-2 count exactly.

use std::collections::HashSet;

use scrabble_support::bitboard::Bb;
use scrabble_support::canon::canonical;
use scrabble_support::engine_a::enumerate;
use scrabble_support::params::Params;
use scrabble_support::witness::is_reachable;

#[test]
fn opener_count_up_to_symmetry() {
    let p = Params::toy(6);
    let e = enumerate(&p, 1);
    // Centred opener and offset opener; H/V merged by transpose, the two
    // offsets merged by reflection. Hand count = 2.
    assert_eq!(e.frontier[0], 2, "canonical openers");
}

#[test]
fn every_support_is_valid_and_witnessed() {
    let p = Params::toy(5);
    for depth in 1..=5 {
        let e = enumerate(&p, depth);
        for s in &e.final_layer {
            assert_eq!(s.popcount() as usize, depth * p.k, "size = depth*K");
            assert!(p.is_connected_centred(s), "connected & centred");
            assert!(is_reachable(&p, s), "independently witnessed reachable");
            // canonical form is a fixed point of canonicalisation
            assert_eq!(canonical(&p, s), *s, "stored in canonical form");
        }
    }
}

/// All connected polyominoes of `size` containing the centre, as canonical forms.
fn brute_centred_polyominoes(p: &Params, size: usize) -> HashSet<Bb> {
    let mut sets: HashSet<Bb> = HashSet::new();
    sets.insert(p.centre());
    for _ in 1..size {
        let mut next: HashSet<Bb> = HashSet::new();
        for s in &sets {
            let frontier = s.dilate().and(p.board_mask).and_not(*s);
            for idx in frontier.bits() {
                next.insert(s.or(Bb::from_bit(idx)));
            }
        }
        sets = next;
    }
    sets.iter().map(|s| canonical(p, s)).collect()
}

#[test]
fn brute_force_cross_check_depth_2() {
    let p = Params::toy(6);
    let e = enumerate(&p, 2);
    let engine: HashSet<Bb> = e.final_layer.iter().copied().collect();

    // Independent path: every centred connected 6-polyomino that the oracle
    // says is reachable. Must equal the engine's set exactly.
    let brute_reachable: HashSet<Bb> = brute_centred_polyominoes(&p, 2 * p.k)
        .into_iter()
        .filter(|s| is_reachable(&p, s))
        .collect();

    assert_eq!(
        engine, brute_reachable,
        "engine depth-2 set must equal brute-force-then-witness set"
    );
}
