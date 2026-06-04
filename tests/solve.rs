//! The Clingo dictionary filler: realise a clean crossing-tree topology into
//! actual CSW21 words with a real score. Tests build tiny hand-made topologies
//! with in-memory word pools so the solver's choice is pinned down exactly.

use scrabble_support::premium::Premiums;
use scrabble_support::solve::{
    realise, realise_greedy, realise_greedy_restart, realise_hybrid, solve, HybridCfg, Outcome,
    RestartCfg,
};
use scrabble_support::topology::{Overlap, Topology, Turn, Word};

fn opener(direction: char, row: usize, col: usize, len: usize) -> Turn {
    Turn { id: 1, word: Word { direction, row, col, length: len, overlaps: vec![] } }
}

/// A crossing turn whose word reuses `index` (1-based, in this word) at the cell
/// laid by turn `cross_turn` at its position `cross_index`.
fn crossing(
    id: usize,
    direction: char,
    row: usize,
    col: usize,
    len: usize,
    index: usize,
    cross_turn: usize,
    cross_index: usize,
) -> Turn {
    Turn {
        id,
        word: Word {
            direction,
            row,
            col,
            length: len,
            overlaps: vec![Overlap { index, cross_turn, cross_index }],
        },
    }
}

fn pool(words: &[&str]) -> Vec<String> {
    words.iter().map(|w| w.to_string()).collect()
}

/// The filler must pin a word against *every* cell it reuses. A weave whose word
/// crosses two earlier perpendicular words is pinned at both crossing positions,
/// so only the candidate agreeing with both survives.
///
/// Geometry (k=1, one new tile per weave cell):
///   T1 opener BCD horizontally on (7,4)-(7,6);
///   T2 vertical through B at (7,4): B,A,R down to (9,4);
///   T3 vertical through D at (7,6): D,O,E down to (9,6);
///   T4 horizontal on row 9 reusing (9,4)=R and (9,6)=E, new tile between.
/// T4's pool offers RYA (fails the E pin), QYE (fails the R pin) and RYE (both).
#[test]
fn filler_pins_a_word_against_every_overlap() {
    let prem = Premiums::standard();
    let topo = Topology {
        n: 15,
        k: 1,
        m: 4,
        turns: vec![
            opener('H', 7, 4, 3),
            crossing(2, 'V', 7, 4, 3, 1, 1, 1), // reuses T1's (7,4) index 1
            crossing(3, 'V', 7, 6, 3, 1, 1, 3), // reuses T1's (7,6) index 3
            Turn {
                id: 4,
                word: Word {
                    direction: 'H',
                    row: 9,
                    col: 4,
                    length: 3,
                    overlaps: vec![
                        Overlap { index: 1, cross_turn: 2, cross_index: 3 }, // (9,4)=R
                        Overlap { index: 3, cross_turn: 3, cross_index: 3 }, // (9,6)=E
                    ],
                },
            },
        ],
    };
    let pools = vec![
        pool(&["BCD"]),
        pool(&["BAR"]),
        pool(&["DOE"]),
        pool(&["RYA", "QYE", "RYE"]),
    ];

    let fill = realise_greedy(&topo, &prem, &pools, 100).into_fill().expect("a valid fill exists");
    assert_eq!(
        fill.words,
        vec!["BCD", "BAR", "DOE", "RYE"]
            .into_iter()
            .map(String::from)
            .collect::<Vec<_>>(),
        "only RYE agrees with both the R and E crossings"
    );
}

/// Tracer: a 2-turn topology. Opener AB across the centre (H, (7,7)-(7,8));
/// turn 2 a vertical 3-letter word through (7,7), reusing it at its middle
/// position. The crossing forces the V word's 2nd letter to equal the opener's
/// 1st. With pools {AB,XY} × {CAT,DAB}, only opener AB agrees (both CAT and DAB
/// have 'A' at position 2), and the maximiser prefers DAB (56) over CAT (55).
#[test]
fn single_shot_picks_the_max_cross_agreeing_fill() {
    let prem = Premiums::standard();
    let topo = Topology {
        n: 15,
        k: 2,
        m: 2,
        turns: vec![
            opener('H', 7, 7, 2),
            // V word cells (6,7),(7,7),(8,7); overlap (7,7) is index 2 here and
            // crosses turn 1 (opener) at its index 1.
            crossing(2, 'V', 6, 7, 3, 2, 1, 1),
        ],
    };
    let pools = vec![pool(&["AB", "XY"]), pool(&["CAT", "DAB"])];

    let fill = solve(&topo, &prem, &pools).expect("a valid fill exists");

    assert_eq!(fill.words, vec!["AB".to_string(), "DAB".to_string()]);
    // Opener AB on centre DW: (1+3)*2 + 50 = 58. DAB: A reused (face 1), new D,B
    // = 2+3, base 6, +50 = 56. No premiums on the V word's new tiles.
    assert_eq!(fill.score, 114);
    assert!(fill.blanks.iter().all(|b| b.is_empty()), "no blanks needed");
}

/// The crossing constraint is real: if the only opener carries 'X' at the
/// crossing cell but the only crossing word carries 'A' there, no fill exists.
#[test]
fn crossing_disagreement_is_unsatisfiable() {
    let prem = Premiums::standard();
    let topo = Topology {
        n: 15,
        k: 2,
        m: 2,
        turns: vec![
            opener('H', 7, 7, 2),
            crossing(2, 'V', 6, 7, 3, 2, 1, 1),
        ],
    };
    // Opener pos 1 = 'X'; V word pos 2 = 'A'. They must agree at the overlap.
    let pools = vec![pool(&["XY"]), pool(&["CAT"])];

    assert!(solve(&topo, &prem, &pools).is_none(), "X != A at the crossing");
}

/// The bag has one Q. A fill demanding two new Q tiles is feasible only by
/// spending a blank, and the realised score must charge that blanked Q as 0.
#[test]
fn bag_overflow_forces_a_blank_charged_at_zero() {
    let prem = Premiums::standard();
    let topo = Topology {
        n: 15,
        k: 2,
        m: 2,
        turns: vec![
            // Opener QI across the centre: Q on (7,7) DW, I on (7,8).
            opener('H', 7, 7, 2),
            // V word QIS through (7,8): reuses the I (index 2, crosses opener's
            // index 2), placing a new Q on (6,8) DL and S on (8,8) DL.
            crossing(2, 'V', 6, 8, 3, 2, 1, 2),
        ],
    };
    let pools = vec![pool(&["QI"]), pool(&["QIS"])];

    let fill = solve(&topo, &prem, &pools).expect("feasible by spending one blank");

    let n_blanks: usize = fill.blanks.iter().map(Vec::len).sum();
    assert_eq!(n_blanks, 1, "exactly one Q must be blanked");
    // Both Q tiles cost 20 (Q=10 × DW opener, or × DL crossing), so whichever is
    // blanked the total is the same: 125. Without the blank charge it would be
    // 72 + 73 = 145.
    assert_eq!(fill.score, 125);
}

/// The incremental loop must backtrack across batches. A 3-turn chain solved in
/// batches [{T1,T2},{T3}]. Batch 1's *score-maximal* T2 (JAY, 63) pins a 'Y' at
/// the cell T3 must reuse, but T3's only word (ODD) needs a 'D' there — batch 2
/// is then UNSAT. The loop must re-solve batch 1 for its next-best (BAD, 56),
/// which lets T3 succeed.
#[test]
fn incremental_loop_backtracks_when_a_commit_dead_ends_the_next_batch() {
    let prem = Premiums::standard();
    let topo = Topology {
        n: 15,
        k: 2,
        m: 3,
        turns: vec![
            // T1 opener AB: A on (7,7) DW, B on (7,8).
            opener('H', 7, 7, 2),
            // T2 vertical through (7,7): cells (6,7),(7,7),(8,7); reuses the A
            // (index 2) crossing T1's index 1. Its index-3 cell is (8,7).
            crossing(2, 'V', 6, 7, 3, 2, 1, 1),
            // T3 horizontal through (8,7): cells (8,6),(8,7),(8,8); reuses (8,7)
            // (index 2) crossing T2's index 3.
            crossing(3, 'H', 8, 6, 3, 2, 2, 3),
        ],
    };
    let pools = vec![
        pool(&["AB"]),
        // JAY scores higher (J=8,Y=4) than BAD, so the maximiser prefers it; but
        // its index-3 letter 'Y' dead-ends T3.
        pool(&["JAY", "BAD"]),
        pool(&["ODD"]),
    ];

    let fill =
        realise(&topo, &prem, &pools, 2, 0, 8, true).expect("a fill exists after backtracking");

    assert_eq!(fill.words, vec!["AB".to_string(), "BAD".to_string(), "ODD".to_string()]);
    // AB: (1+3)*2+50 = 58. BAD: new B(3)+D(2), reused A(1) = 6, +50 = 56.
    // ODD: reused D(2) at (8,7); new O on (8,6) DL = 2, D on (8,8) DL = 4; +50 = 58.
    assert_eq!(fill.score, 172);
}

/// The greedy realiser spends hard letters first. Given two equally-completable
/// openers, it must pick the one with the higher-value (harder-to-place) tiles —
/// JZ (8+10) over AE (1+1) — keeping the awkward letters out of the tail.
#[test]
fn greedy_realiser_spends_hard_letters_first() {
    let prem = Premiums::standard();
    let topo = Topology {
        n: 15,
        k: 2,
        m: 2,
        turns: vec![
            opener('H', 7, 7, 2),
            crossing(2, 'V', 6, 7, 3, 2, 1, 1),
        ],
    };
    // Each opener leaves a completable turn 2: AJA needs 'J' at pos 2 (so it
    // crosses JZ), BAB needs 'A' (so it crosses AE). Both bag-feasible.
    let pools = vec![pool(&["AE", "JZ"]), pool(&["AJA", "BAB"])];

    let fill = realise_greedy(&topo, &prem, &pools, 100).into_fill().expect("a fill exists");
    assert_eq!(fill.words, vec!["JZ".to_string(), "AJA".to_string()], "hardest opener first");
}

/// The greedy realiser backtracks when the hardest-first choice dead-ends. If the
/// only turn-2 word needs 'A' at the crossing, the hard opener JZ leaves turn 2
/// with no candidate, so it must fall back to AE.
#[test]
fn greedy_realiser_backtracks_off_a_dead_end() {
    let prem = Premiums::standard();
    let topo = Topology {
        n: 15,
        k: 2,
        m: 2,
        turns: vec![
            opener('H', 7, 7, 2),
            crossing(2, 'V', 6, 7, 3, 2, 1, 1),
        ],
    };
    // Only BAB available for turn 2 → needs the opener to carry 'A' at (7,7).
    let pools = vec![pool(&["AE", "JZ"]), pool(&["BAB"])];

    let fill = realise_greedy(&topo, &prem, &pools, 100).into_fill().expect("a fill exists after backtrack");
    assert_eq!(fill.words, vec!["AE".to_string(), "BAB".to_string()]);
}

/// The honest label (ADR-0005): the oracle must tell a *completed* search that
/// found no fill (a true negative) apart from a search that merely ran out of
/// step budget (censored). Same unsatisfiable topology as the solve test above.
#[test]
fn greedy_distinguishes_exhausted_from_budget_hit() {
    let prem = Premiums::standard();
    let topo = Topology {
        n: 15,
        k: 2,
        m: 2,
        turns: vec![opener('H', 7, 7, 2), crossing(2, 'V', 6, 7, 3, 2, 1, 1)],
    };
    // X != A at the crossing: no fill exists. With ample steps the search runs to
    // completion and reports a true negative.
    let unsat = vec![pool(&["XY"]), pool(&["CAT"])];
    let r = realise_greedy(&topo, &prem, &unsat, 1000);
    assert!(matches!(r.outcome, Outcome::Exhausted), "complete search, true negative");
    assert!(r.fill().is_none());
    assert!(r.effort.steps > 0 && r.effort.backtracks > 0, "it tried and backtracked");

    // A solvable topology, but with no step budget: censored, not a negative.
    let sat = vec![pool(&["AB"]), pool(&["CAT"])]; // opener A at (7,7) crosses CAT's A
    let hit = realise_greedy(&topo, &prem, &sat, 0);
    assert!(matches!(hit.outcome, Outcome::BudgetHit), "cut off, unknown");

    // Same solvable topology with budget: realised, and effort is logged.
    let ok = realise_greedy(&topo, &prem, &sat, 1000);
    assert!(matches!(ok.outcome, Outcome::Realized(_)));
    assert!(ok.fill().is_some());
    assert!(ok.effort.wall_ns > 0, "wall-time is a logged covariate");
}

/// Two diversely-fillable openers/crossings (the hardest-first test's geometry, but
/// either opener completes): the restart realiser must still find *some* valid fill.
fn two_way_topology() -> Topology {
    Topology {
        n: 15,
        k: 2,
        m: 2,
        turns: vec![opener('H', 7, 7, 2), crossing(2, 'V', 6, 7, 3, 2, 1, 1)],
    }
}

/// The restart realiser (research/0009) realises a satisfiable topology. With a hot
/// temperature both `AE→BAB` and `JZ→AJA` are valid leaves; whichever it lands on
/// must be a real fill, and it must not need any restart (solved on the first DFS).
#[test]
fn restart_realises_a_solvable_topology() {
    let prem = Premiums::standard();
    let topo = two_way_topology();
    let pools = vec![pool(&["AE", "JZ"]), pool(&["AJA", "BAB"])];
    let cfg = RestartCfg { seed: 12345, temp: 8.0, cap: 1000 };

    let r = realise_greedy_restart(&topo, &prem, &pools, 100_000, &cfg);
    let fill = r.fill().expect("a valid fill exists");
    let valid = fill.words == ["JZ", "AJA"] || fill.words == ["AE", "BAB"];
    assert!(valid, "must land on a real crossing-agreeing fill, got {:?}", fill.words);
    assert_eq!(r.effort.restarts, 0, "the first DFS already realises it");
}

/// On an unsatisfiable topology, each restart's DFS is a *complete* search (value
/// ordering does not lose solutions), so it exhausts within the cap on the first
/// attempt and reports the true negative — never spuriously restarting.
#[test]
fn restart_reports_exhausted_on_unsat() {
    let prem = Premiums::standard();
    let topo = two_way_topology();
    // Opener pos-1 ∈ {X}, V word pos-2 = 'A': no opener carries 'A' at the crossing.
    let pools = vec![pool(&["XY"]), pool(&["CAT"])];
    let cfg = RestartCfg { seed: 7, temp: 8.0, cap: 1000 };

    let r = realise_greedy_restart(&topo, &prem, &pools, 100_000, &cfg);
    assert!(matches!(r.outcome, Outcome::Exhausted), "complete per-restart search");
    assert_eq!(r.effort.restarts, 0, "exhausted on the first attempt, no re-seed");
}

/// The restart schedule is fully reproducible from its seed: two runs with the same
/// `RestartCfg` yield byte-identical fills. (Underwrites index-aligned A/B, exactly
/// as the deterministic sampler does for the other modes — research/0007.)
#[test]
fn restart_is_seed_deterministic() {
    let prem = Premiums::standard();
    let topo = two_way_topology();
    let pools = vec![pool(&["AE", "JZ"]), pool(&["AJA", "BAB"])];
    let cfg = RestartCfg { seed: 999, temp: 12.0, cap: 1000 };

    let a = realise_greedy_restart(&topo, &prem, &pools, 100_000, &cfg)
        .into_fill()
        .expect("fill");
    let b = realise_greedy_restart(&topo, &prem, &pools, 100_000, &cfg)
        .into_fill()
        .expect("fill");
    assert_eq!(a.words, b.words, "same seed → same fill");
    assert_eq!(a.blanks, b.blanks);
    assert_eq!(a.score, b.score);
}

/// A starved total budget that is smaller than even one restart still returns the
/// honest censored label, never a false negative.
#[test]
fn restart_with_zero_budget_is_censored_not_exhausted() {
    let prem = Premiums::standard();
    let topo = two_way_topology();
    let pools = vec![pool(&["AE", "JZ"]), pool(&["AJA", "BAB"])];
    let cfg = RestartCfg { seed: 1, temp: 8.0, cap: 50_000 };

    let r = realise_greedy_restart(&topo, &prem, &pools, 0, &cfg);
    assert!(matches!(r.outcome, Outcome::BudgetHit), "no budget → censored, not a negative");
}

/// The doubly-pinned weave of `filler_pins_a_word_against_every_overlap`: T4 reuses
/// (9,4)=R and (9,6)=E. The hybrid commits the prefix (T1–T3) greedily and hands the
/// last fail-first turn (T4) to Clingo, which must pin RYE against both crossings.
fn double_pin_topology() -> Topology {
    Topology {
        n: 15,
        k: 1,
        m: 4,
        turns: vec![
            opener('H', 7, 4, 3),
            crossing(2, 'V', 7, 4, 3, 1, 1, 1),
            crossing(3, 'V', 7, 6, 3, 1, 1, 3),
            Turn {
                id: 4,
                word: Word {
                    direction: 'H',
                    row: 9,
                    col: 4,
                    length: 3,
                    overlaps: vec![
                        Overlap { index: 1, cross_turn: 2, cross_index: 3 }, // (9,4)=R
                        Overlap { index: 3, cross_turn: 3, cross_index: 3 }, // (9,6)=E
                    ],
                },
            },
        ],
    }
}

#[test]
fn hybrid_solves_the_tail_with_clingo() {
    let prem = Premiums::standard();
    let topo = double_pin_topology();
    let pools = vec![pool(&["BCD"]), pool(&["BAR"]), pool(&["DOE"]), pool(&["RYA", "QYE", "RYE"])];
    let cfg = HybridCfg { restart: RestartCfg { seed: 1, temp: 6.0, cap: 1000 }, tail_size: 1, pool_cap: 0, prefix_hardest_first: false, ground_once: false, tail_prop: false };

    let fill = realise_hybrid(&topo, &prem, &pools, 100_000, &cfg).into_fill().expect("a valid fill");
    assert_eq!(
        fill.words,
        vec!["BCD", "BAR", "DOE", "RYE"].into_iter().map(String::from).collect::<Vec<_>>(),
        "Clingo's tail solve must pin RYE against both the R and E crossings"
    );
}

/// An empty prefix (`tail_size >= n`) is the degenerate pure-Clingo case: a single
/// complete solve decides it. On an unsatisfiable topology (X != A at the crossing)
/// that is a *real* support `Exhausted` — the one true negative the hybrid can emit.
#[test]
fn hybrid_empty_prefix_exhausts_on_unsat() {
    let prem = Premiums::standard();
    let topo = two_way_topology();
    let pools = vec![pool(&["XY"]), pool(&["CAT"])];
    let cfg = HybridCfg { restart: RestartCfg { seed: 1, temp: 6.0, cap: 1000 }, tail_size: 2, pool_cap: 0, prefix_hardest_first: false, ground_once: false, tail_prop: false };

    let r = realise_hybrid(&topo, &prem, &pools, 100_000, &cfg);
    assert!(matches!(r.outcome, Outcome::Exhausted), "empty prefix + UNSAT tail = a support negative");
}

/// With a *non-empty* prefix, a UNSAT tail certifies only *this prefix* (B
/// semantics) — never the support. The realiser re-seeds and, finding no fix (the
/// lone opener can't agree with the crossing), spends its budget and returns the
/// censored `BudgetHit`, *not* a false `Exhausted`.
#[test]
fn hybrid_tail_unsat_under_a_prefix_is_censored() {
    let prem = Premiums::standard();
    let topo = two_way_topology();
    let pools = vec![pool(&["XY"]), pool(&["CAT"])];
    let cfg = HybridCfg { restart: RestartCfg { seed: 1, temp: 6.0, cap: 1000 }, tail_size: 1, pool_cap: 0, prefix_hardest_first: false, ground_once: false, tail_prop: false };

    let r = realise_hybrid(&topo, &prem, &pools, 20, &cfg);
    assert!(matches!(r.outcome, Outcome::BudgetHit), "per-prefix UNSAT must never escalate to a support negative");
    assert!(r.effort.restarts > 0, "it re-seeded the prefix on each tail-UNSAT");
}

/// The hybrid is fully reproducible from its seed: same `HybridCfg` → identical fill.
/// The randomised prefix draw (AE vs JZ) decides which crossing word the Clingo tail
/// then completes (BAB vs AJA), so determinism must hold end-to-end.
#[test]
fn hybrid_is_seed_deterministic() {
    let prem = Premiums::standard();
    let topo = two_way_topology();
    let pools = vec![pool(&["AE", "JZ"]), pool(&["AJA", "BAB"])];
    let cfg = HybridCfg { restart: RestartCfg { seed: 999, temp: 12.0, cap: 1000 }, tail_size: 1, pool_cap: 0, prefix_hardest_first: false, ground_once: false, tail_prop: false };

    let a = realise_hybrid(&topo, &prem, &pools, 100_000, &cfg).into_fill().expect("fill");
    let b = realise_hybrid(&topo, &prem, &pools, 100_000, &cfg).into_fill().expect("fill");
    assert_eq!(a.words, b.words, "same seed → same prefix draw → same fill");
    assert_eq!(a.blanks, b.blanks);
    assert_eq!(a.score, b.score);
    let valid = a.words == ["JZ", "AJA"] || a.words == ["AE", "BAB"];
    assert!(valid, "must land on a real crossing-agreeing fill, got {:?}", a.words);
}

/// The Clingo tail inherits the prefix's *depleted* bag and remaining blank budget.
/// The opener QI spends the bag's only Q; the tail word QIS then needs another Q it
/// cannot draw, so the joint solve must spend a blank on it — and the score charges
/// that blanked Q at zero (125, identical to the single-shot `solve` of the same
/// instance).
#[test]
fn hybrid_tail_inherits_depleted_bag_and_blanks() {
    let prem = Premiums::standard();
    let topo = Topology {
        n: 15,
        k: 2,
        m: 2,
        turns: vec![opener('H', 7, 7, 2), crossing(2, 'V', 6, 8, 3, 2, 1, 2)],
    };
    let pools = vec![pool(&["QI"]), pool(&["QIS"])];
    let cfg = HybridCfg { restart: RestartCfg { seed: 1, temp: 6.0, cap: 1000 }, tail_size: 1, pool_cap: 0, prefix_hardest_first: false, ground_once: false, tail_prop: false };

    let fill = realise_hybrid(&topo, &prem, &pools, 100_000, &cfg)
        .into_fill()
        .expect("feasible by spending one blank in the tail");
    let n_blanks: usize = fill.blanks.iter().map(Vec::len).sum();
    assert_eq!(n_blanks, 1, "the prefix used the one Q; the tail must blank its Q");
    assert_eq!(fill.score, 125);
}

/// The ground-once tail solver (research/0011, `ground_once: true`) is verdict-
/// identical to the per-call `solve_tail`: it grounds the tail's structure once and
/// re-solves under assumptions (pins as `pin` externals, the prefix's bag draw as
/// `consumed` cover-units, the residual blank budget as `usable` tokens). This A/B
/// re-runs every hybrid scenario above through the cached path and asserts the same
/// outcome — exercising pins, the degenerate empty-prefix solve, per-prefix UNSAT
/// censoring, and the depleted-bag/blank cover.
#[test]
fn ground_once_matches_solve_tail() {
    tail_solver_equivalence(false);
}

/// The cover-as-propagator solver (research/0013, `tail_prop: true`) drops the `#sum`
/// cover and `contrib` facts from the grounding and enforces the per-letter tile
/// cover in a Rust [`CoverProp`] propagator instead. It must reach the **same**
/// verdict as the `#sum` ground-once path on every scenario, including the depleted-
/// bag/blank case where the propagator's deficit form (blanks floating to any letter)
/// replaces the `#sum`/`blanktok` encoding.
#[test]
fn tail_prop_matches_ground_once() {
    tail_solver_equivalence(true);
}

/// Shared body: run the four hybrid scenarios under either the `#sum` ground-once
/// path (`prop=false`) or the propagator path (`prop=true`) and assert identical
/// outcomes — pins, the degenerate empty-prefix solve, per-prefix UNSAT censoring,
/// and the depleted-bag/blank cover.
fn tail_solver_equivalence(prop: bool) {
    let prem = Premiums::standard();
    let cfg = |seed, temp, tail_size| HybridCfg {
        restart: RestartCfg { seed, temp, cap: 1000 },
        tail_size,
        pool_cap: 0,
        prefix_hardest_first: false,
        ground_once: true,
        tail_prop: prop,
    };

    // (1) SAT with two prefix-facing pins: RYE must agree with both R and E.
    let topo = double_pin_topology();
    let pools = vec![pool(&["BCD"]), pool(&["BAR"]), pool(&["DOE"]), pool(&["RYA", "QYE", "RYE"])];
    let fill = realise_hybrid(&topo, &prem, &pools, 100_000, &cfg(1, 6.0, 1)).into_fill().expect("fill");
    assert_eq!(fill.words, vec!["BCD", "BAR", "DOE", "RYE"].into_iter().map(String::from).collect::<Vec<_>>());

    // (2) Degenerate empty prefix over an UNSAT topology: a real support Exhausted.
    let topo = two_way_topology();
    let pools = vec![pool(&["XY"]), pool(&["CAT"])];
    let r = realise_hybrid(&topo, &prem, &pools, 100_000, &cfg(1, 6.0, 2));
    assert!(matches!(r.outcome, Outcome::Exhausted), "empty prefix + UNSAT tail = Exhausted");

    // (3) Non-empty prefix, UNSAT tail: censored BudgetHit, never a false Exhausted.
    let r = realise_hybrid(&topo, &prem, &pools, 20, &cfg(1, 6.0, 1));
    assert!(matches!(r.outcome, Outcome::BudgetHit), "per-prefix UNSAT stays censored");

    // (4) Depleted bag + blanks: the cover must reproduce the forced blank and the
    // exact 125 score (the per-call path's result).
    let topo = Topology {
        n: 15,
        k: 2,
        m: 2,
        turns: vec![opener('H', 7, 7, 2), crossing(2, 'V', 6, 8, 3, 2, 1, 2)],
    };
    let pools = vec![pool(&["QI"]), pool(&["QIS"])];
    let fill = realise_hybrid(&topo, &prem, &pools, 100_000, &cfg(1, 6.0, 1)).into_fill().expect("fill");
    assert_eq!(fill.blanks.iter().map(Vec::len).sum::<usize>(), 1, "tail must blank its Q");
    assert_eq!(fill.score, 125);
}
