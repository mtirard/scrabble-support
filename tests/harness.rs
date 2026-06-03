//! The data harness (ADR-0005 task 3): a logged record carries the features, the
//! solver-independent upper bound, the honest label + score + lexical tax, the
//! effort covariates, and the raw substrate (bitmap, edges, words, pool sizes).

use scrabble_support::bitboard::Bb;
use scrabble_support::harness::{dataset_json, record_for, Record};
use scrabble_support::params::Params;
use scrabble_support::premium::Premiums;
use scrabble_support::sample::Played;
use scrabble_support::score::{features, upper_bound};
use scrabble_support::solve::Effort;
use scrabble_support::topology::{Overlap, Topology, Turn, Word};
use scrabble_support::words::WordList;

/// Opener AB across the centre DW (7,7)-(7,8); a vertical through (7,7) reusing
/// it. Same geometry as the solve tests; its upper bound is 166 (see tests/score).
fn centre_cross() -> Topology {
    Topology {
        n: 15,
        k: 2,
        m: 2,
        turns: vec![
            Turn { id: 1, word: Word { direction: 'H', row: 7, col: 7, length: 2, overlaps: vec![] } },
            Turn {
                id: 2,
                word: Word {
                    direction: 'V',
                    row: 6,
                    col: 7,
                    length: 3,
                    overlaps: vec![Overlap { index: 2, cross_turn: 1, cross_index: 1 }],
                },
            },
        ],
    }
}

fn record(label: &'static str, score: Option<u32>, best_score: Option<u32>) -> Record {
    let topo = centre_cross();
    let prem = Premiums::standard();
    Record {
        seed: 7,
        index: 0,
        features: features(&prem, &topo),
        upper_bound: upper_bound(&prem, &topo),
        topo,
        label,
        score,
        best_score,
        effort: Effort { steps: 2, backtracks: 0, deepest_dead_end: 0, restarts: 0, wall_ns: 5 },
        raw_pool_sizes: vec![100, 50],
    }
}

#[test]
fn to_json_carries_targets_and_substrate() {
    // Greedy score 114, clingo-maxed achievable 130 — distinct fields.
    let json = record("Realized", Some(114), Some(130)).to_json();
    // Targets: ceiling, label, greedy score, achievable target, and the lexical tax.
    assert!(json.contains("\"upper_bound\": 166"), "{json}");
    assert!(json.contains("\"label\": \"Realized\""));
    assert!(json.contains("\"score\": 114"));
    assert!(json.contains("\"best_score\": 130"), "{json}");
    assert!(json.contains("\"lexical_tax\": 52"));
    // Covariates and the static dictionary-aware pool sizes.
    assert!(json.contains("\"steps\": 2"));
    assert!(json.contains("\"raw_pool_sizes\": [100, 50]"));
    // Raw substrate: the single crossing edge and the per-word geometry.
    assert!(json.contains("\"edges\": [[2, 2, 1, 1]]"), "{json}");
    assert!(json.contains("\"direction\": \"V\""));
    // The 15×15 bitmap is a full matrix (15 rows of 15 columns).
    assert!(json.contains("\"bitmap\": [["));
}

#[test]
fn unrealized_record_emits_null_score_and_tax() {
    let json = record("Exhausted", None, None).to_json();
    assert!(json.contains("\"label\": \"Exhausted\""));
    assert!(json.contains("\"score\": null"));
    assert!(json.contains("\"best_score\": null"), "{json}");
    assert!(json.contains("\"lexical_tax\": null"));
}

fn bb(cells: &[(usize, usize)]) -> Bb {
    let mut b = Bb::ZERO;
    for &(r, c) in cells {
        b.set(r, c);
    }
    b
}

#[test]
fn record_for_runs_the_full_pipeline() {
    let p = Params::new(15, 2, 2);
    let prem = Premiums::standard();
    // Played for the centre cross: opener (7,7),(7,8); then the two *new* cells of
    // the vertical (the centre (7,7) is reused, not new).
    let blocks = vec![bb(&[(7, 7), (7, 8)]), bb(&[(6, 7), (8, 7)])];
    let support = blocks.iter().fold(Bb::ZERO, |a, b| a.or(*b));
    let played = Played { support, blocks };

    // Tiny dictionary: only AB realises the opener so the vertical can cross 'A'.
    let words = WordList::from_lines(["AB", "XY", "CAT", "DAB"], &[2, 3]);
    let rec = record_for(7, 0, &p, &prem, &played, &words, 1000, 300, true);

    assert_eq!(rec.label, "Realized");
    assert_eq!(rec.score, Some(114), "AB + DAB, same as the solve reference");
    assert_eq!(rec.lexical_tax(), Some(rec.upper_bound - 114));
    assert_eq!(rec.raw_pool_sizes, vec![2, 2], "two words of each length");
    // The achievable target is the clingo-maxed fill, never below greedy.
    let best = rec.best_score.expect("realized → achievable target");
    assert!(best >= 114, "achievable {best} must not undercut greedy 114");
}

#[test]
fn opt_out_skips_the_clingo_best_score() {
    let p = Params::new(15, 2, 2);
    let prem = Premiums::standard();
    let blocks = vec![bb(&[(7, 7), (7, 8)]), bb(&[(6, 7), (8, 7)])];
    let support = blocks.iter().fold(Bb::ZERO, |a, b| a.or(*b));
    let played = Played { support, blocks };
    let words = WordList::from_lines(["AB", "XY", "CAT", "DAB"], &[2, 3]);
    // optimise=false: greedy still realises, but no clingo #maximize is run.
    let rec = record_for(7, 0, &p, &prem, &played, &words, 1000, 300, false);
    assert_eq!(rec.score, Some(114));
    assert_eq!(rec.best_score, None, "best_score is opt-in");
}

#[test]
fn dataset_json_wraps_records_in_an_array() {
    let recs = vec![record("Realized", Some(114), Some(130)), record("Exhausted", None, None)];
    let json = dataset_json(&recs);
    assert!(json.starts_with("[\n"));
    assert!(json.trim_end().ends_with("]"));
    assert_eq!(json.matches("\"seed\":").count(), 2, "one record header each");
}
