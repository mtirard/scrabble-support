//! Boundary tests for `profile::Profile` (ADR-0006). The single-traversal record
//! must reproduce the legacy `score::features` / `score::upper_bound` aggregates
//! exactly (characterization), keep the per-play breakdown summing to the
//! aggregate (the can't-disagree invariant), and never fork the realised scoring
//! rule (`realised_total == Fill.score`).

use scrabble_support::params::Params;
use scrabble_support::premium::Premiums;
use scrabble_support::profile::{Profile, COLUMNS};
use scrabble_support::sample::{sample, Bias, Family};
use scrabble_support::score::{features, upper_bound};
use scrabble_support::solve::Fill;
use scrabble_support::topology::{Overlap, Topology, Turn, Word};

fn turn(id: usize, direction: char, row: usize, col: usize, length: usize, overlaps: Vec<Overlap>) -> Turn {
    Turn { id, word: Word { direction, row, col, length, overlaps } }
}

fn ov(index: usize, cross_turn: usize, cross_index: usize) -> Overlap {
    Overlap { index, cross_turn, cross_index }
}

/// The `tests/score.rs` weave: opener H run, two verticals, a doubly-crossed weave.
fn weave() -> Topology {
    Topology {
        n: 11,
        k: 3,
        m: 4,
        turns: vec![
            turn(1, 'H', 5, 4, 3, vec![]),
            turn(2, 'V', 5, 4, 4, vec![ov(1, 1, 1)]),
            turn(3, 'V', 5, 6, 4, vec![ov(1, 1, 3)]),
            turn(4, 'H', 8, 3, 5, vec![ov(2, 2, 4), ov(4, 3, 4)]),
        ],
    }
}

/// Length-8 row-0 word: TW at (0,0)/(0,7) (×9) and a DL at (0,3) under the stack.
fn row0_stacker() -> Topology {
    Topology { n: 15, k: 7, m: 1, turns: vec![turn(1, 'H', 0, 0, 8, vec![])] }
}

/// Opener AB on the centre DW; a vertical reusing the centre cell.
fn centre_cross() -> Topology {
    Topology {
        n: 15,
        k: 2,
        m: 2,
        turns: vec![
            turn(1, 'H', 7, 7, 2, vec![]),
            turn(2, 'V', 6, 7, 3, vec![ov(2, 1, 1)]),
        ],
    }
}

/// A corpus of real sampled supports across boards with and without premiums.
fn corpus() -> Vec<Topology> {
    let configs = [
        (Params::new(15, 7, 6), 40, Family::Tree),
        (Params::new(15, 7, 4), 30, Family::Tree),
        (Params::new(11, 3, 5), 30, Family::Tree),
        (Params::new(11, 3, 4), 20, Family::Tree),
    ];
    let mut topos = vec![weave(), row0_stacker(), centre_cross()];
    for (p, n, fam) in configs {
        let rep = sample(&p, n, 7, 200_000, Bias::Uniform, fam);
        for played in &rep.supports {
            topos.push(Topology::from_played(&p, played));
        }
    }
    topos
}

/// Characterization: `Profile::of` reproduces the legacy aggregate and ceiling on
/// every support in the corpus (asserted while both walks are independent).
#[test]
fn profile_of_matches_legacy_features_and_upper_bound() {
    let prem = Premiums::standard(); // 15-boards get real premiums; others empty
    let topos = corpus();
    assert!(topos.len() > 50, "corpus too thin: {}", topos.len());
    for topo in &topos {
        let prof = Profile::of(&prem, topo);
        let legacy = features(&prem, topo);
        let lub = upper_bound(&prem, topo);

        assert_eq!(prof.features.tw, legacy.tw);
        assert_eq!(prof.features.dw, legacy.dw);
        assert_eq!(prof.features.tl, legacy.tl);
        assert_eq!(prof.features.dl, legacy.dl);
        assert_eq!(prof.features.word_mult_sum, legacy.word_mult_sum);
        assert_eq!(prof.features.max_word_mult, legacy.max_word_mult);
        assert_eq!(prof.features.stacked_words, legacy.stacked_words);
        assert_eq!(prof.features.double_dip, legacy.double_dip);
        assert_eq!(prof.features.total_reuse, legacy.total_reuse);
        assert_eq!(prof.features.max_overlaps_per_word, legacy.max_overlaps_per_word);
        assert_eq!(prof.features.reuse_on_premium, legacy.reuse_on_premium);
        assert_eq!(prof.features.word_count, legacy.word_count);
        assert_eq!(prof.features.word_len_sum, legacy.word_len_sum);
        assert_eq!(prof.features.longest_word, legacy.longest_word);
        assert_eq!(prof.features.words_over_kp1, legacy.words_over_kp1);
        assert_eq!(prof.features.cyclomatic, legacy.cyclomatic);
        assert_eq!(prof.features.max_degree, legacy.max_degree);
        assert!((prof.features.bbox_fill - legacy.bbox_fill).abs() < 1e-12);
        assert!((prof.features.centroid_offset - legacy.centroid_offset).abs() < 1e-12);
        assert_eq!(prof.features.symmetry_residual, legacy.symmetry_residual);
        assert_eq!(prof.upper_bound, lub);
    }
}

/// The can't-disagree invariant: the per-play premium counts sum to the aggregate,
/// and the per-play double-dip / new-tile totals fold up exactly.
#[test]
fn per_play_counts_sum_to_the_support_aggregate() {
    let prem = Premiums::standard();
    for topo in &corpus() {
        let prof = Profile::of(&prem, topo);
        let f = &prof.features;
        let (mut tw, mut dw, mut tl, mut dl, mut dd, mut wms, mut nt) = (0, 0, 0, 0, 0, 0, 0u32);
        for p in &prof.plays {
            tw += p.premiums.tw;
            dw += p.premiums.dw;
            tl += p.premiums.tl;
            dl += p.premiums.dl;
            dd += p.double_dip;
            wms += p.word_mult;
            nt += p.new_tiles as u32;
        }
        assert_eq!((tw, dw, tl, dl), (f.tw, f.dw, f.tl, f.dl));
        assert_eq!(dd, f.double_dip);
        assert_eq!(wms, f.word_mult_sum);
        assert_eq!(prof.plays.len() as u32, f.word_count);
        // premium_coverage denominator is Σ new_tiles.
        if nt > 0 {
            let cov = (f.tw + f.dw + f.tl + f.dl) as f64 / nt as f64;
            assert!((prof.premium_coverage - cov).abs() < 1e-12);
            let wcov = (f.tw + f.dw) as f64 / nt as f64;
            assert!((prof.word_premium_coverage - wcov).abs() < 1e-12);
        }
    }
}

/// Premium attribution on the row-0 stacker: the per-play row carries the two TW
/// ends and the one DL, a ×9 word multiplier, and one double-dip.
#[test]
fn premium_attribution_is_first_class_per_play() {
    let prof = Profile::of(&Premiums::standard(), &row0_stacker());
    assert_eq!(prof.plays.len(), 1);
    let p = &prof.plays[0];
    assert_eq!((p.premiums.tw, p.premiums.dw, p.premiums.tl, p.premiums.dl), (2, 0, 0, 1));
    assert_eq!(p.word_mult, 9);
    assert_eq!(p.double_dip, 1);
    assert_eq!(p.new_tiles, 8);
    assert!(p.overlaps.is_empty());
}

/// A reused overlap that lands on a premium cell scores face value with no
/// multiplier: the centre-DW reuse contributes nothing to the second play's
/// premium counts or word multiplier.
#[test]
fn reused_premium_cell_earns_no_multiplier() {
    let prof = Profile::of(&Premiums::standard(), &centre_cross());
    let p2 = &prof.plays[1]; // the vertical reusing the centre DW
    assert_eq!(p2.overlaps, vec![(2, 1)], "reuses index 2 of turn 1");
    assert_eq!((p2.premiums.tw, p2.premiums.dw), (0, 0), "reused DW credits no word premium");
    assert_eq!(p2.word_mult, 1, "no NEW tile sits on a word premium");
    assert_eq!(p2.new_tiles, 2);
}

/// The realised overlay defers to `fill::word_score`: `realised_total` equals the
/// `Fill.score` by construction, and each play's score is stamped.
#[test]
fn realised_total_equals_fill_score() {
    let prem = Premiums::standard();
    // centre_cross with concrete letters. Turn 1 "AT" across centre DW(7,7),
    // turn 2 "CAT" reusing the centre 'A'. Score via fill::word_score + 50 each.
    let topo = centre_cross();
    let fill = Fill {
        words: vec!["AT".to_string(), "CAT".to_string()],
        blanks: vec![vec![], vec![]],
        // score is recomputed/checked below; seed it from word_score so the fixture
        // is self-consistent (the debug_assert in with_fill would catch a mismatch).
        score: {
            use scrabble_support::fill::word_score;
            (word_score(&prem, &topo.turns[0].word, "AT", &[]) + 50)
                + (word_score(&prem, &topo.turns[1].word, "CAT", &[]) + 50)
        },
    };
    let prof = Profile::realised(&prem, &topo, &fill);
    assert_eq!(prof.realised_total, Some(fill.score));
    let summed: u32 = prof.plays.iter().map(|p| p.score.unwrap()).sum();
    assert_eq!(summed, fill.score, "per-play scores sum to the fill total");
    assert!(prof.plays.iter().all(|p| p.score.is_some()));
}

/// `Profile::of` leaves the realised tier null; `to_json` is rectangular and
/// honours the `COLUMNS` contract, with `realised_total` null until `with_fill`.
#[test]
fn to_json_honours_the_columns_contract() {
    let prof = Profile::of(&Premiums::standard(), &centre_cross());
    assert_eq!(prof.realised_total, None);
    assert!(prof.plays.iter().all(|p| p.score.is_none()));

    let row = prof.support_row_json();
    for col in COLUMNS {
        assert!(row.contains(&format!("\"{col}\":")), "support row missing column {col}");
    }
    assert!(row.contains("\"realised_total\":null"), "absent realised tier is null");

    let json = prof.to_json();
    assert!(json.contains("\"plays\":["), "to_json nests the per-play rows");
    assert!(json.contains("\"score\":null"), "absent per-play score is null");
}
