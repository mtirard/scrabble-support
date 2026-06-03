//! Calibrate the greedy oracle's bias (ADR-0005 Decision 3): measure greedy's
//! false-UNSAT rate (it declares a support unrealizable that a complete exact
//! search can fill) and its score gap-to-optimal. The exact oracle is clingo —
//! uncapped *feasibility* for the false-UNSAT check (the only honest "does a fill
//! exist" answer over the full dictionary) and a *capped* `#maximize` for the
//! optimum (uncapped maximize does not ground over full CSW21 pools).
//!
//! These tests pin the classification arithmetic on hand-built comparisons and
//! run the clingo-backed `calibrate_one` on tiny topologies whose answer is known.

use scrabble_support::calibrate::{
    best_achievable, calibrate_one, CalOpts, Comparison, Exact, Greedy, Report,
};
use scrabble_support::premium::Premiums;
use scrabble_support::topology::{Overlap, Topology, Turn, Word};

fn opener(direction: char, row: usize, col: usize, len: usize) -> Turn {
    Turn { id: 1, word: Word { direction, row, col, length: len, overlaps: vec![] } }
}

fn pool(words: &[&str]) -> Vec<String> {
    words.iter().map(|w| w.to_string()).collect()
}

// --- pure classification arithmetic (no solver) ---

#[test]
fn score_gap_is_optimum_minus_achieved() {
    let c = Comparison { greedy: Greedy::Realized(100), exact: Exact::Feasible { optimum: Some(140) } };
    assert_eq!(c.score_gap(), Some(40));
    // No optimum recorded (feasibility-only check) → no gap.
    let c = Comparison { greedy: Greedy::Realized(100), exact: Exact::Feasible { optimum: None } };
    assert_eq!(c.score_gap(), None);
    // The arithmetic is signed and never clamps. Construction guarantees the
    // ceiling bounds greedy (so a real run is ≥0); a negative here only proves the
    // method itself does a plain signed subtraction.
    let c = Comparison { greedy: Greedy::Realized(420), exact: Exact::Feasible { optimum: Some(391) } };
    assert_eq!(c.score_gap(), Some(-29));
}

#[test]
fn false_unsat_is_exhausted_yet_feasible() {
    let yes = Comparison { greedy: Greedy::Exhausted, exact: Exact::Feasible { optimum: None } };
    assert!(yes.false_unsat());
    let no_true_neg = Comparison { greedy: Greedy::Exhausted, exact: Exact::Infeasible };
    assert!(!no_true_neg.false_unsat());
    // A budget-hit is censored, never a false-UNSAT however the exact oracle lands.
    let censored = Comparison { greedy: Greedy::BudgetHit, exact: Exact::Feasible { optimum: None } };
    assert!(!censored.false_unsat());
}

#[test]
fn report_rates_use_the_right_denominators() {
    let report = Report {
        comparisons: vec![
            // greedy wrong: exhausted but feasible
            Comparison { greedy: Greedy::Exhausted, exact: Exact::Feasible { optimum: None } },
            // greedy right: exhausted and infeasible (true negative)
            Comparison { greedy: Greedy::Exhausted, exact: Exact::Infeasible },
            // exhausted but exact not run → excluded from the rate
            Comparison { greedy: Greedy::Exhausted, exact: Exact::Skipped },
            // realised with a gap → counts for score gap, not for false-UNSAT
            Comparison { greedy: Greedy::Realized(100), exact: Exact::Feasible { optimum: Some(120) } },
        ],
    };
    // 1 false-UNSAT out of 2 *resolved* exhausted cases (the Skipped one drops out).
    assert_eq!(report.false_unsat_rate(), Some(0.5));
    // Only the realised+optimum case contributes a gap.
    assert_eq!(report.score_gaps(), vec![20]);
    assert_eq!(report.mean_gap(), Some(20.0));
    assert_eq!(report.max_gap(), Some(20));
}

#[test]
fn empty_report_has_no_rates() {
    let report = Report { comparisons: vec![] };
    assert_eq!(report.false_unsat_rate(), None);
    assert_eq!(report.mean_gap(), None);
}

// --- clingo-backed calibration on tiny known topologies ---

/// Centre cross (the solve-test reference): opener at (7,7)-(7,8), a vertical
/// through (7,7). With pools {AB,XY}×{CAT,DAB} the only feasible opener is AB and
/// the maximiser prefers DAB (114). Greedy realises the same fill, so the gap is 0.
fn centre_cross() -> Topology {
    Topology {
        n: 15,
        k: 2,
        m: 2,
        turns: vec![opener('H', 7, 7, 2), Turn {
            id: 2,
            word: Word {
                direction: 'V',
                row: 6,
                col: 7,
                length: 3,
                overlaps: vec![Overlap { index: 2, cross_turn: 1, cross_index: 1 }],
            },
        }],
    }
}

#[test]
fn solvable_tiny_has_zero_gap_and_no_false_unsat() {
    let prem = Premiums::standard();
    let topo = centre_cross();
    let pools = vec![pool(&["AB", "XY"]), pool(&["CAT", "DAB"])];
    let c = calibrate_one(&topo, &prem, &pools, &CalOpts::default());
    assert_eq!(c.greedy, Greedy::Realized(114));
    // Capped optimum (cap 0 → full pools, which already include greedy's words).
    assert_eq!(c.exact, Exact::Feasible { optimum: Some(114) });
    assert_eq!(c.score_gap(), Some(0));
    assert!(!c.false_unsat());
}

#[test]
fn unsatisfiable_tiny_is_a_true_negative_not_false_unsat() {
    let prem = Premiums::standard();
    let topo = centre_cross();
    // Opener pos 1 = 'X'; the crossing word needs 'A' there. No fill exists.
    let pools = vec![pool(&["XY"]), pool(&["CAT"])];
    let c = calibrate_one(&topo, &prem, &pools, &CalOpts::default());
    assert_eq!(c.greedy, Greedy::Exhausted);
    assert_eq!(c.exact, Exact::Infeasible, "complete clingo search agrees: no fill");
    assert!(!c.false_unsat());
}

/// The achievable target is the best *true* (post-blank) score among greedy and a
/// capped-clingo fill, and is clamped from below by greedy: clingo maximises the
/// *blank-free* score, so its winner can rescore below greedy after blanks — the
/// max must absorb that. Here greedy scores 114 (DAB); the target must be ≥ 114.
#[test]
fn best_achievable_never_undercuts_greedy() {
    let prem = Premiums::standard();
    let topo = centre_cross();
    let full = vec![pool(&["AB", "XY"]), pool(&["CAT", "DAB"])];
    // Greedy's words for the centre cross (AB opener, DAB crossing) at score 114.
    let greedy_words = pool(&["AB", "DAB"]);
    let best = best_achievable(&topo, &prem, &full, &greedy_words, 114, 300);
    assert!(best >= 114, "achievable {best} must not undercut greedy 114");
}

/// A tiny cap that would drop greedy's own opener is harmless: greedy's words are
/// unioned into the capped pool, so the achievable target stays ≥ greedy.
#[test]
fn best_achievable_unions_greedy_words_under_a_tiny_cap() {
    let prem = Premiums::standard();
    let topo = centre_cross();
    let full = vec![pool(&["AB", "XY"]), pool(&["CAT", "DAB"])];
    let greedy_words = pool(&["AB", "DAB"]);
    let best = best_achievable(&topo, &prem, &full, &greedy_words, 114, 1);
    assert!(best >= 114, "union of greedy's words must keep the target ≥ 114 (was {best})");
}

/// The optimum the exact oracle reports must never fall below greedy's own fill:
/// greedy's chosen words are unioned into the capped pool. Here a tiny cap would
/// drop the opener greedy needs, but the union restores it.
#[test]
fn capped_optimum_never_undercuts_greedy() {
    let prem = Premiums::standard();
    let topo = centre_cross();
    let pools = vec![pool(&["AB", "XY"]), pool(&["CAT", "DAB"])];
    let opts = CalOpts { cap: 1, ..CalOpts::default() };
    let c = calibrate_one(&topo, &prem, &pools, &opts);
    let gap = c.score_gap().expect("both realised");
    assert!(gap >= 0, "cap must not make the optimum undercut greedy (gap was {gap})");
}
