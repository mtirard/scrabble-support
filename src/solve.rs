//! Realise a clean crossing-tree topology into CSW21 words via an Answer-Set-
//! Programming (Clingo) fill. See ADR-0002.
//!
//! Two entry points share one ASP encoding:
//!   - [`solve`] grounds the whole topology at once (correct, but a 14-turn solve
//!     over full CSW21 pools does not ground in reasonable time — see the V2
//!     finding in ADR-0002);
//!   - [`realise`] is the practical path: turns in tree order, solved a small
//!     batch at a time, committing each batch and prefiltering later batches by
//!     committed parents' pinned letters, with bounded cross-batch backtracking.
//!
//! Encoding (per solve, fresh `Control`):
//!   - one word per turn: `1 { play(T,C) : cand(T,C) } 1 :- turn(T).`
//!   - crossing agreement, projected through the *chosen* play so it grounds over
//!     edges×26×26 rather than V2's candidate×candidate cross-product:
//!       `crosschar(T,P,L) :- play(T,C), char(T,C,P,L).`
//!       `:- cross(T1,P1,T2,P2), crosschar(T1,P1,L1), crosschar(T2,P2,L2), L1!=L2.`
//!   - tile bag with a ≤`budget` blank budget the solver spends per letter:
//!       `{ blanktok(I,L) : letter(L) } 1 :- blankid(I).`
//!       `:- letter(L), bag(L,B), blanks_on(L,BC), #sum{...} > B + BC.`
//!   - `#maximize{ S,T : play(T,C), score(T,C,S) }.` (blank-free score)
//!
//! Blanks affect *feasibility* in the solver; their *score* penalty is applied
//! in a post-step: per-letter overflow over the (remaining) bag is bounded to the
//! blank budget by the solver, and those forced blanks are placed on the lowest-
//! loss tiles, then the true score is recomputed with `fill::turn_score`.

use std::collections::HashMap;

use clingo::{
    control, control_with_context, defaults, ClauseType, Control, ControlCtx, GenericControl,
    Part, PropagateControl, PropagateInit, Propagator, ShowType, Signature, SolveMode,
    SolverLiteral, TruthValue,
};
use std::cell::RefCell;
use std::rc::Rc;

use crate::fill::{filter_candidates, turn_cells, turn_score};
use crate::premium::Premiums;
use crate::sample::Rng;
use crate::topology::{Topology, Turn};
use crate::words::{li, BAG, BLANKS, VALUES};

use std::io::Write as _;
use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::{Mutex, OnceLock};

/// Free per-tail-call harvest (research/0014, the data-driven-heuristic pivot).
/// `REALISE_TAILLOG=<path>` turns the hybrid restart churn into a labelled dataset:
/// one JSONL line per [`solve_one`] call carrying the residual-bag state handed to
/// the tail and the SAT/UNSAT verdict. Pure side-effect, gated on the env var, so
/// the realiser's verdicts are untouched (verdict-identity holds). The kill-switch
/// signal check (does tail feasibility vary with residual-bag features *within* a
/// support?) reads these lines before any predictor is fit.
static TAILLOG: OnceLock<Option<Mutex<std::fs::File>>> = OnceLock::new();
/// Stable per-support id: one [`realise_hybrid`] call = one support, so all of its
/// tail-call lines share this id (joins the within-support rows for the signal check).
static SUPPORT_SEQ: AtomicUsize = AtomicUsize::new(0);

fn taillog_file() -> Option<&'static Mutex<std::fs::File>> {
    TAILLOG
        .get_or_init(|| {
            std::env::var("REALISE_TAILLOG").ok().map(|p| {
                let f = std::fs::OpenOptions::new()
                    .create(true)
                    .append(true)
                    .open(&p)
                    .expect("REALISE_TAILLOG: cannot open");
                Mutex::new(f)
            })
        })
        .as_ref()
}

/// Per-support tail-DOF features (constant across a support's restarts): the slot
/// shape clingo must fill. `lens` = tail word lengths; `pins` = overlaps crossing
/// into an already-committed prefix turn (fixed letters); `internal` = overlaps
/// among tail turns (the coupled crossings clingo co-solves); `cyclo` = internal −
/// (|tail| − 1), the tail subgraph's distance from a tree. Computed once and
/// stamped onto every line so WL can join without a sidecar.
fn tail_features_json(topo: &Topology, tail: &[usize]) -> String {
    let tail_ids: std::collections::HashSet<usize> =
        tail.iter().map(|&i| topo.turns[i].id).collect();
    let mut lens = Vec::with_capacity(tail.len());
    let mut pins = 0u32;
    let mut internal = 0u32;
    for &i in tail {
        let w = &topo.turns[i].word;
        lens.push(w.length);
        for o in &w.overlaps {
            if tail_ids.contains(&o.cross_turn) {
                internal += 1;
            } else {
                pins += 1;
            }
        }
    }
    let cyclo = internal.saturating_sub((tail.len() as u32).saturating_sub(1));
    let lens_s: Vec<String> = lens.iter().map(|l| l.to_string()).collect();
    format!(
        "\"tail_lens\":[{}],\"tail_pins\":{},\"tail_internal\":{},\"tail_cyclo\":{}",
        lens_s.join(","),
        pins,
        internal,
        cyclo
    )
}

/// Append one harvest line for a tail call: which support, the call index within it
/// (= restart number), the residual bag handed to the tail, the blank budget, the
/// SAT verdict, and the clingo wall. `tail_feat` is the precomputed per-support
/// fragment. No-op unless `REALISE_TAILLOG` is set.
#[allow(clippy::too_many_arguments)]
fn taillog_line(
    support: usize,
    call: usize,
    rem: &[u32; 26],
    blanks: u32,
    sat: bool,
    clingo_ns: u128,
    tail_feat: &str,
) {
    let Some(file) = taillog_file() else { return };
    let rem_s: Vec<String> = rem.iter().map(|c| c.to_string()).collect();
    let line = format!(
        "{{\"support\":{support},\"call\":{call},\"sat\":{sat},\"clingo_ns\":{clingo_ns},\
         \"blanks\":{blanks},\"rem\":[{}],{tail_feat}}}\n",
        rem_s.join(",")
    );
    if let Ok(mut f) = file.lock() {
        let _ = f.write_all(line.as_bytes());
    }
}

/// One realisation: the chosen word per turn (in turn order), the 0-based blank
/// positions per turn, and the true total score (blanked tiles scored 0).
#[derive(Clone, Debug)]
pub struct Fill {
    pub words: Vec<String>,
    pub blanks: Vec<Vec<usize>>,
    pub score: u32,
}

/// The honest realizability label (ADR-0005). `Exhausted` is a *complete* search
/// that found no fill — a true negative for these pools; `BudgetHit` is censored
/// (the `max_steps` cutoff bit before the search finished), and must never be read
/// as "unrealizable".
#[derive(Clone, Debug)]
pub enum Outcome {
    Realized(Fill),
    Exhausted,
    BudgetHit,
}

/// Solver-effort covariates (ADR-0005 Appendix A.H): logged for calibration and
/// difficulty disentangling, never fed back as structural predictors. `restarts`
/// is always 0 for the greedy DFS (it has none); the field is kept so the logged
/// schema is uniform with restart-based oracles.
#[derive(Clone, Copy, Debug, Default)]
pub struct Effort {
    pub steps: usize,
    pub backtracks: usize,
    pub deepest_dead_end: usize,
    pub restarts: usize,
    pub wall_ns: u128,
}

/// The oracle's verdict plus the effort it took to reach it.
#[derive(Clone, Debug)]
pub struct Realization {
    pub outcome: Outcome,
    pub effort: Effort,
}

impl Realization {
    pub fn realized(&self) -> bool {
        matches!(self.outcome, Outcome::Realized(_))
    }
    pub fn fill(&self) -> Option<&Fill> {
        match &self.outcome {
            Outcome::Realized(f) => Some(f),
            _ => None,
        }
    }
    pub fn into_fill(self) -> Option<Fill> {
        match self.outcome {
            Outcome::Realized(f) => Some(f),
            _ => None,
        }
    }
}

/// A crossing edge `(turn1, pos1, turn2, pos2)` in ASP terms (ids and 1-based
/// positions). Both turns' words must agree at their respective positions.
type Edge = (usize, usize, usize, usize);

/// Lowercase ASP letter constant for a letter index 0..26.
fn lc(i: usize) -> char {
    (b'a' + i as u8) as char
}

/// New-tile letter counts of `word` on `turn`: the full word counts minus every
/// reused overlap letter (the opener has none, so full counts).
fn contrib_counts(turn: &Turn, word: &str) -> [u8; 26] {
    let mut c = [0u8; 26];
    for b in word.bytes() {
        c[li(b)] += 1;
    }
    for o in &turn.word.overlaps {
        c[li(word.as_bytes()[o.index - 1])] -= 1;
    }
    c
}

/// Per-turn-id set of 1-based positions that appear in some `edge`.
fn crossing_positions(edges: &[Edge]) -> HashMap<usize, Vec<usize>> {
    let mut pos: HashMap<usize, Vec<usize>> = HashMap::new();
    for &(t1, p1, t2, p2) in edges {
        pos.entry(t1).or_default().push(p1);
        pos.entry(t2).or_default().push(p2);
    }
    for v in pos.values_mut() {
        v.sort_unstable();
        v.dedup();
    }
    pos
}

/// Build the ASP program for solving `turns` (a subset; real ids) against their
/// aligned `pools`, under remaining bag `caps`, a `budget` of blanks, the
/// crossing `edges` among the subset, and `excl` forbidden assignments (each a
/// full `(turn_id, candidate)` tuple to rule out — used by backtracking).
fn build_program(
    turns: &[&Turn],
    pools: &[Vec<String>],
    prem: &Premiums,
    caps: &[u32; 26],
    budget: u32,
    edges: &[Edge],
    excl: &[Vec<(usize, usize)>],
    maximize: bool,
) -> String {
    let crosspos = crossing_positions(edges);
    let mut s = String::new();

    for i in 0..26 {
        s.push_str(&format!("bag({},{}).\n", lc(i), caps[i]));
    }
    if budget > 0 {
        s.push_str(&format!("blankid(1..{budget}).\n"));
    }

    for (turn, pool) in turns.iter().zip(pools) {
        let id = turn.id;
        s.push_str(&format!("turn({id}).\n"));
        let empty = Vec::new();
        let cp = crosspos.get(&id).unwrap_or(&empty);
        for (c, word) in pool.iter().enumerate() {
            debug_assert_eq!(word.len(), turn.word.length, "pool word wrong length");
            s.push_str(&format!("cand({id},{c}).\n"));
            // `score` facts are only read by the `#maximize` directive; in
            // feasibility mode (the hybrid tail, [`solve_tail`]) they are dead
            // weight that gringo still grounds — and grounding, not search, is the
            // tail's wall (research/0011). Emit them only when maximizing.
            if maximize {
                let sc = turn_score(prem, turn, word, &[]);
                s.push_str(&format!("score({id},{c},{sc}).\n"));
            }
            let cc = contrib_counts(turn, word);
            for i in 0..26 {
                if cc[i] > 0 {
                    s.push_str(&format!("contrib({id},{c},{},{}).\n", lc(i), cc[i]));
                }
            }
            for &p in cp {
                let l = li(word.as_bytes()[p - 1]);
                s.push_str(&format!("char({id},{c},{p},{}).\n", lc(l)));
            }
        }
    }

    for &(t1, p1, t2, p2) in edges {
        s.push_str(&format!("cross({t1},{p1},{t2},{p2}).\n"));
    }

    for assignment in excl {
        let body: Vec<String> = assignment
            .iter()
            .map(|&(t, c)| format!("play({t},{c})"))
            .collect();
        s.push_str(&format!(":- {}.\n", body.join(", ")));
    }

    s.push_str(
        "\
letter(L) :- bag(L,_).
1 { play(T,C) : cand(T,C) } 1 :- turn(T).
crosschar(T,P,L) :- play(T,C), char(T,C,P,L).
:- cross(T1,P1,T2,P2), crosschar(T1,P1,L1), crosschar(T2,P2,L2), L1 != L2.
{ blanktok(I,L) : letter(L) } 1 :- blankid(I).
blanks_on(L,BC) :- letter(L), BC = #count{ I : blanktok(I,L) }.
:- letter(L), bag(L,B), blanks_on(L,BC), #sum{ Cnt,T : play(T,C), contrib(T,C,L,Cnt) } > B + BC.
#show play/2.
",
    );
    // #maximize is correct but its branch-and-bound is super-linear in the pool
    // size; the incremental path runs in feasibility mode and steers quality via
    // the candidate ordering instead (see ADR-0002).
    if maximize {
        s.push_str("#maximize{ S,T : play(T,C), score(T,C,S) }.\n");
    }
    s
}

/// Read the `play(T,C)` atoms of a model into a `turn_id -> candidate` map.
fn read_choice(model: &clingo::Model) -> HashMap<usize, usize> {
    let mut choice = HashMap::new();
    for atom in model.symbols(ShowType::SHOWN).expect("symbols") {
        if atom.name().ok() != Some("play") {
            continue;
        }
        let args = atom.arguments().expect("play args");
        let t = args[0].number().expect("turn") as usize;
        let c = args[1].number().expect("cand") as usize;
        choice.insert(t, c);
    }
    choice
}

/// Run Clingo on `program`, returning a model's `play(T,C)` choices as a map
/// `turn_id -> candidate_index`, or `None` if unsatisfiable. With `optimal`, the
/// program carries a `#maximize` and we enumerate improving models, keeping the
/// last (optimal) one; otherwise we take the first feasible model and stop.
fn solve_choices(program: &str, optimal: bool) -> Option<HashMap<usize, usize>> {
    let mut ctl = control(vec![]).expect("clingo control");
    ctl.add("base", &[], program).expect("add program");
    let part = Part::new("base", vec![]).expect("part");
    ctl.ground(&[part]).expect("ground");
    let mut handle = ctl.solve(SolveMode::YIELD, &[]).expect("solve");

    let mut best: Option<HashMap<usize, usize>> = None;
    loop {
        handle.resume().expect("resume");
        match handle.model() {
            Ok(Some(model)) => {
                best = Some(read_choice(model));
                if !optimal {
                    break; // first feasible model suffices
                }
            }
            Ok(None) => break,
            Err(e) => panic!("clingo model error: {e}"),
        }
    }
    let _ctl = handle.close().expect("close");
    best
}

/// Word-multiplier of a turn from premium squares its *new* tiles hit (the
/// reused overlap tile contributes none). Blanks never change this — a blank on
/// a word-premium square still multiplies; it merely scores 0 itself.
fn word_mult(prem: &Premiums, turn: &Turn) -> u32 {
    let mut m = 1u32;
    for (i, &(r, c)) in turn_cells(turn).iter().enumerate() {
        if turn.word.overlaps.iter().any(|o| o.index - 1 == i) {
            continue;
        }
        if prem.tw.get(r, c) {
            m *= 3;
        } else if prem.dw.get(r, c) {
            m *= 2;
        }
    }
    m
}

fn letter_mult(prem: &Premiums, r: usize, c: usize) -> u32 {
    if prem.tl.get(r, c) {
        3
    } else if prem.dl.get(r, c) {
        2
    } else {
        1
    }
}

/// Place the forced blanks for `turns`/`words` against remaining bag `caps`: for
/// each letter whose new-tile demand exceeds its cap, blank the cheapest
/// (lowest score-loss) occurrences. The caller (solver) has already guaranteed
/// total overflow ≤ remaining budget. Returns 0-based blank positions per turn.
fn place_blanks(
    turns: &[&Turn],
    prem: &Premiums,
    words: &[String],
    caps: &[u32; 26],
) -> Vec<Vec<usize>> {
    let mut by_letter: Vec<Vec<(usize, usize, u32)>> = vec![Vec::new(); 26];
    let mut demand = [0u32; 26];
    for (t, turn) in turns.iter().enumerate() {
        let wmult = word_mult(prem, turn);
        let bytes = words[t].as_bytes();
        for (i, &(r, c)) in turn_cells(turn).iter().enumerate() {
            if turn.word.overlaps.iter().any(|o| o.index - 1 == i) {
                continue; // reused tile: not drawn from the bag
            }
            let l = li(bytes[i]);
            demand[l] += 1;
            let loss = VALUES[l] * letter_mult(prem, r, c) * wmult;
            by_letter[l].push((t, i, loss));
        }
    }

    let mut blanks: Vec<Vec<usize>> = vec![Vec::new(); turns.len()];
    for l in 0..26 {
        let overflow = demand[l].saturating_sub(caps[l]) as usize;
        if overflow == 0 {
            continue;
        }
        by_letter[l].sort_by_key(|&(_, _, loss)| loss);
        for &(t, i, _) in by_letter[l].iter().take(overflow) {
            blanks[t].push(i);
        }
    }
    for b in &mut blanks {
        b.sort_unstable();
    }
    blanks
}

/// New-tile letter demand of `turns`/`words` (excludes reused overlap tiles).
fn demand_of(turns: &[&Turn], words: &[String]) -> [u32; 26] {
    let mut d = [0u32; 26];
    for (turn, word) in turns.iter().zip(words) {
        let cc = contrib_counts(turn, word);
        for i in 0..26 {
            d[i] += cc[i] as u32;
        }
    }
    d
}

/// All crossing edges of a topology (one per reused cell across all turns).
fn all_edges(topo: &Topology) -> Vec<Edge> {
    topo.turns
        .iter()
        .flat_map(|t| {
            t.word
                .overlaps
                .iter()
                .map(move |o| (t.id, o.index, o.cross_turn, o.cross_index))
        })
        .collect()
}

/// Build the whole-topology ASP program (single-shot). Mostly useful for small
/// instances and tests; see [`realise`] for the practical incremental path.
pub fn program_for(topo: &Topology, prem: &Premiums, pools: &[Vec<String>]) -> String {
    let turns: Vec<&Turn> = topo.turns.iter().collect();
    build_program(&turns, pools, prem, &bag_caps(), BLANKS, &all_edges(topo), &[], true)
}

/// `BAG` as a `u32` capacity array.
fn bag_caps() -> [u32; 26] {
    let mut c = [0u32; 26];
    for i in 0..26 {
        c[i] = BAG[i] as u32;
    }
    c
}

/// Assemble a [`Fill`] from chosen words/blanks (in turn order) by scoring each
/// turn with its blanked positions.
fn assemble(topo: &Topology, prem: &Premiums, words: Vec<String>, blanks: Vec<Vec<usize>>) -> Fill {
    let score = topo
        .turns
        .iter()
        .enumerate()
        .map(|(t, turn)| turn_score(prem, turn, &words[t], &blanks[t]))
        .sum();
    Fill { words, blanks, score }
}

/// Solve the whole topology in one shot against per-turn candidate `pools`.
/// Returns the score-maximising valid fill, or `None` if unsatisfiable.
pub fn solve(topo: &Topology, prem: &Premiums, pools: &[Vec<String>]) -> Option<Fill> {
    let turns: Vec<&Turn> = topo.turns.iter().collect();
    let program = build_program(&turns, pools, prem, &bag_caps(), BLANKS, &all_edges(topo), &[], true);
    let choice = solve_choices(&program, true)?;

    let words: Vec<String> = topo
        .turns
        .iter()
        .map(|t| pools[t.id - 1][choice[&t.id]].clone())
        .collect();
    let blanks = place_blanks(&turns, prem, &words, &bag_caps());
    Some(assemble(topo, prem, words, blanks))
}

/// A committed batch on the backtracking stack.
struct Frame {
    batch: usize,
    choice: HashMap<usize, usize>,
    remcap_before: [u32; 26],
    budget_before: u32,
}

/// Cap `pool` to its `cap` highest-scoring words on `turn` (0 = no cap). Clingo's
/// `#maximize` is super-linear in the candidate count (grounding/feasibility are
/// not), so we hand the optimiser only the best words — exactly the ones it would
/// pick. Returns whether any candidates were dropped (for honest logging).
fn cap_pool(turn: &Turn, prem: &Premiums, pool: &mut Vec<String>, cap: usize) -> bool {
    if cap == 0 || pool.len() <= cap {
        return false;
    }
    pool.sort_by_key(|w| std::cmp::Reverse(turn_score(prem, turn, w, &[])));
    pool.truncate(cap);
    true
}

/// Realise a topology incrementally: turns in tree order, solved `batch_size` at
/// a time, committing each batch and prefiltering later batches by committed
/// parents. Each turn's pool is pin-filtered then capped to its `pool_cap`
/// highest-scoring words (0 = no cap; keeps Clingo's `#maximize` tractable). On a
/// batch UNSAT, backtrack to the previous batch for its next-best model (up to
/// `max_retries` total re-solves). Returns the realised fill or `None` if no
/// valid fill is found within the retry budget.
pub fn realise(
    topo: &Topology,
    prem: &Premiums,
    pools: &[Vec<String>],
    batch_size: usize,
    pool_cap: usize,
    max_retries: usize,
    optimize: bool,
) -> Option<Fill> {
    let n = topo.turns.len();
    let batch_size = batch_size.max(1);
    // Contiguous index ranges in tree order; a turn's parent (cross_turn < id) is
    // therefore always in an earlier or the same batch.
    let batches: Vec<(usize, usize)> = (0..n)
        .step_by(batch_size)
        .map(|s| (s, (s + batch_size).min(n)))
        .collect();

    let mut excls: Vec<Vec<Vec<(usize, usize)>>> = vec![Vec::new(); batches.len()];
    // Per-turn committed word/blanks (indexed by turn idx).
    let mut words: Vec<String> = vec![String::new(); n];
    let mut blanks: Vec<Vec<usize>> = vec![Vec::new(); n];
    let mut stack: Vec<Frame> = Vec::new();

    let mut remcap = bag_caps();
    let mut budget = BLANKS;
    let mut bi = 0usize;
    let mut retries = 0usize;

    loop {
        if bi == batches.len() {
            return Some(assemble(topo, prem, words, blanks));
        }
        let (start, end) = batches[bi];
        let turns: Vec<&Turn> = (start..end).map(|i| &topo.turns[i]).collect();

        // Prefilter each batch turn by its committed parent (if any) and collect
        // within-batch crossing edges.
        let mut pools_b: Vec<Vec<String>> = Vec::with_capacity(turns.len());
        let mut edges: Vec<Edge> = Vec::new();
        for turn in &turns {
            let raw = &pools[turn.id - 1];
            // Each overlap whose parent is already committed pins a letter; each
            // overlap whose parent is in this same batch becomes an in-solve edge.
            let mut pins: Vec<(usize, u8)> = Vec::new();
            for o in &turn.word.overlaps {
                if o.cross_turn - 1 < start {
                    let parent_word = &words[o.cross_turn - 1];
                    pins.push((o.index - 1, parent_word.as_bytes()[o.cross_index - 1]));
                } else {
                    edges.push((turn.id, o.index, o.cross_turn, o.cross_index));
                }
            }
            let mut pool: Vec<String> = if pins.is_empty() {
                raw.clone()
            } else {
                filter_candidates(raw, &pins)
                    .iter()
                    .map(|w| w.to_string())
                    .collect()
            };
            let n_before = pool.len();
            if cap_pool(turn, prem, &mut pool, pool_cap) && std::env::var("REALISE_TRACE").is_ok() {
                eprintln!("  turn {} pool capped {} -> {}", turn.id, n_before, pool.len());
            }
            pools_b.push(pool);
        }

        let program =
            build_program(&turns, &pools_b, prem, &remcap, budget, &edges, &excls[bi], optimize);
        let t0 = std::time::Instant::now();
        let result = solve_choices(&program, optimize);
        if std::env::var("REALISE_TRACE").is_ok() {
            let psz: usize = pools_b.iter().map(Vec::len).sum();
            eprintln!(
                "batch {bi} ids {:?} pool {} excl {} budget {} retries {} -> {} ({:.2?})",
                turns.iter().map(|t| t.id).collect::<Vec<_>>(),
                psz,
                excls[bi].len(),
                budget,
                retries,
                if result.is_some() { "SAT" } else { "UNSAT" },
                t0.elapsed()
            );
        }
        match result {
            Some(choice) => {
                let batch_words: Vec<String> = turns
                    .iter()
                    .map(|t| pools_b[t.id - start - 1][choice[&t.id]].clone())
                    .collect();
                let batch_blanks = place_blanks(&turns, prem, &batch_words, &remcap);

                // Fold this batch's real-tile usage into the remaining caps and
                // its blanks into the remaining budget.
                let demand = demand_of(&turns, &batch_words);
                let n_blanks: u32 = batch_blanks.iter().map(|b| b.len() as u32).sum();
                let mut blanks_on = [0u32; 26];
                for (t, bs) in batch_blanks.iter().enumerate() {
                    for &p in bs {
                        blanks_on[li(batch_words[t].as_bytes()[p])] += 1;
                    }
                }

                let frame = Frame {
                    batch: bi,
                    choice,
                    remcap_before: remcap,
                    budget_before: budget,
                };
                for l in 0..26 {
                    remcap[l] = remcap[l].saturating_sub(demand[l] - blanks_on[l]);
                }
                budget -= n_blanks;

                for (t, turn) in turns.iter().enumerate() {
                    words[turn.id - 1] = batch_words[t].clone();
                    blanks[turn.id - 1] = batch_blanks[t].clone();
                }
                stack.push(frame);
                bi += 1;
            }
            None => {
                // UNSAT at batch `bi`: backtrack to the previous committed batch,
                // forbid its current assignment, and re-solve it. Exclusions for
                // the failed level and above are stale once a parent changes.
                if stack.is_empty() || retries >= max_retries {
                    return None;
                }
                retries += 1;
                let frame = stack.pop().unwrap();
                for e in excls.iter_mut().skip(frame.batch + 1) {
                    e.clear();
                }
                let assignment: Vec<(usize, usize)> =
                    frame.choice.iter().map(|(&t, &c)| (t, c)).collect();
                excls[frame.batch].push(assignment);
                remcap = frame.remcap_before;
                budget = frame.budget_before;
                bi = frame.batch;
            }
        }
    }
}

/// New-tile letter demand of one word on `turn` (excludes the reused overlap).
fn demand1(turn: &Turn, word: &str) -> [u32; 26] {
    let c = contrib_counts(turn, word);
    let mut d = [0u32; 26];
    for i in 0..26 {
        d[i] = c[i] as u32;
    }
    d
}

/// How many blanks a word forces against remaining `caps`: the per-letter bag
/// overflow it cannot cover with real tiles.
fn overflow_of(demand: &[u32; 26], caps: &[u32; 26]) -> u32 {
    (0..26).map(|l| demand[l].saturating_sub(caps[l])).sum()
}

/// "Hardness" of a word = sum of its new tiles' point values. Tile value is a
/// good proxy for how hard a letter is to place later (J/Q/X/Z/K are both
/// high-value and scarce in the dictionary), so preferring high-hardness words
/// *spends the awkward letters early* — the heuristic a human uses to keep the
/// remaining bag balanced and avoid stranding bad letters at the unforgiving
/// tail of a near-exact tile cover. See ADR-0002.
fn hardness(turn: &Turn, word: &str) -> u32 {
    let d = demand1(turn, word);
    (0..26).map(|l| d[l] * VALUES[l]).sum()
}

/// Shannon entropy (nats) of a residual bag's letter distribution — the step-3
/// (research/0014) feasibility model's dominant predictor: a balanced residual is
/// likelier to admit a tail completion. `hardness` already spends high-*value*
/// tiles early (it subsumes the model's `power` term), but it is blind to bag
/// *balance*; this is the signal it misses, used as the value-ordering bonus below.
fn bag_entropy(rem: &[u32; 26]) -> f64 {
    let total: u32 = rem.iter().sum();
    if total == 0 {
        return 0.0;
    }
    let t = total as f64;
    rem.iter()
        .filter(|&&c| c > 0)
        .map(|&c| {
            let p = c as f64 / t;
            -p * p.ln()
        })
        .sum()
}

/// Value-ordering weight on the bag-balance bonus (`REALISE_BALANCE_W`, default 0).
/// 0 recovers pure hardest-first bit-for-bit (the entropy term is never computed and
/// no extra randomness is drawn), so it is a backward-compatible A/B knob. Units are
/// tile-value points per nat of residual-bag entropy (the `hardness` scale).
fn balance_w() -> f64 {
    static BALANCE_W: OnceLock<f64> = OnceLock::new();
    *BALANCE_W.get_or_init(|| {
        std::env::var("REALISE_BALANCE_W").ok().and_then(|s| s.parse().ok()).unwrap_or(0.0)
    })
}

/// A committed turn on the greedy DFS stack.
struct GFrame {
    t: usize,
    pinned: Vec<String>,
    /// Bag-feasible candidate indices (into `pinned`), ordered hardest-first.
    ordered: Vec<usize>,
    cursor: usize,
    remcap_before: [u32; 26],
    budget_before: u32,
}

/// Pin a turn's pool by its already-committed parents (the opener keeps the full
/// pool), returning owned candidate words. In tree order every parent precedes
/// its child, so all of a turn's overlaps are pinnable here.
fn pin_pool(turn: &Turn, words: &[String], pools: &[Vec<String>]) -> Vec<String> {
    let raw = &pools[turn.id - 1];
    if turn.word.overlaps.is_empty() {
        return raw.clone();
    }
    let pins: Vec<(usize, u8)> = turn
        .word
        .overlaps
        .iter()
        .map(|o| (o.index - 1, words[o.cross_turn - 1].as_bytes()[o.cross_index - 1]))
        .collect();
    filter_candidates(raw, &pins)
        .iter()
        .map(|w| w.to_string())
        .collect()
}

/// A static, dependency-respecting *fail-first* visitation order (turn indices).
/// Every turn appears after all of its overlap parents (so `pin_pool` always sees
/// committed parents); among the turns whose parents are all already placed, the
/// most constrained one — longest word, then most overlaps, then lowest index —
/// is taken first. This is most-constrained-variable / fail-first variable
/// ordering: research/0006 found the binding constraints are *long words* and
/// *crossing hubs*, so committing those early surfaces dead ends before the easy,
/// high-freedom turns are spent — the opposite of tree/id order, which commits
/// the unconstrained opener first and only reaches the hard turns deep in the DFS.
fn fail_first_order(topo: &Topology) -> Vec<usize> {
    constrained_order(topo, true)
}

/// The *least*-constrained-first dependency-respecting order — fail-first's mirror.
/// It commits the high-freedom turns (short words, few overlaps) first and lets the
/// long/hub turns pile up at the end, where the bag is most depleted. The hybrid
/// realiser ([`realise_hybrid`]) uses it as the *prefix* order so the genuinely-hard
/// turns land in the Clingo *tail* — the opposite of what fail-first wants, because
/// a complete joint solver, not greedy's chronological backtracking, is what should
/// own the constrained near-exact-anagram tail.
fn easy_first_order(topo: &Topology) -> Vec<usize> {
    constrained_order(topo, false)
}

/// A static, dependency-respecting visitation order (turn indices), every turn after
/// all its overlap parents. Among the ready turns it takes the most constrained
/// (`hardest_first`, fail-first — longest word, then most overlaps) or the least
/// constrained (`!hardest_first`, the hybrid prefix order); ties break on lowest
/// index for determinism either way.
fn constrained_order(topo: &Topology, hardest_first: bool) -> Vec<usize> {
    let n = topo.turns.len();
    // Unplaced-parent count per turn and the children each turn unlocks. Overlaps
    // point to earlier turns by id, but this tracks the dependency explicitly and
    // does not rely on that.
    let mut remaining = vec![0usize; n];
    let mut children: Vec<Vec<usize>> = vec![Vec::new(); n];
    for (i, turn) in topo.turns.iter().enumerate() {
        let mut parents: Vec<usize> =
            turn.word.overlaps.iter().map(|o| o.cross_turn - 1).collect();
        parents.sort_unstable();
        parents.dedup();
        remaining[i] = parents.len();
        for p in parents {
            children[p].push(i);
        }
    }

    // Constrainedness key: longer word + more overlaps = smaller surviving domain.
    let key = |i: usize| {
        let w = &topo.turns[i].word;
        (w.length, w.overlaps.len())
    };

    let mut order = Vec::with_capacity(n);
    let mut ready: Vec<usize> = (0..n).filter(|&i| remaining[i] == 0).collect();
    while order.len() < n {
        // Pick the ready turn at the constrainedness extreme; tie-break lowest index.
        let pos = ready
            .iter()
            .enumerate()
            .max_by(|&(_, &a), &(_, &b)| {
                let ord = key(a).cmp(&key(b));
                let ord = if hardest_first { ord } else { ord.reverse() };
                ord.then(b.cmp(&a))
            })
            .map(|(pos, _)| pos)
            .expect("a connected topology has a ready turn until all are placed");
        let i = ready.swap_remove(pos);
        order.push(i);
        for &c in &children[i] {
            remaining[c] -= 1;
            if remaining[c] == 0 {
                ready.push(c);
            }
        }
    }
    order
}

/// Bag-feasible candidate indices of `pinned` (unsorted): the words whose new-tile
/// demand fits the remaining bag within the blank `budget`. This is a turn's live
/// *domain* under the current commitments — `len()` is the most-constrained-
/// variable signal the dynamic realiser branches on.
fn feasible_filter(turn: &Turn, pinned: &[String], remcap: &[u32; 26], budget: u32) -> Vec<usize> {
    (0..pinned.len())
        .filter(|&i| overflow_of(&demand1(turn, &pinned[i]), remcap) <= budget)
        .collect()
}

/// Order candidate indices of `pinned` hardest-first (then by score, a quality
/// tie-break among equally-balancing words) — the bag-balance value ordering.
fn sort_hardest_first(turn: &Turn, prem: &Premiums, pinned: &[String], idx: &mut [usize]) {
    idx.sort_by_key(|&i| {
        let w = &pinned[i];
        (
            std::cmp::Reverse(hardness(turn, w)),
            std::cmp::Reverse(turn_score(prem, turn, w, &[])),
        )
    });
}

/// A standard Gumbel sample `-ln(-ln(u))`, `u ~ Uniform(0,1)`. Adding `temp * g`
/// to an integer key and sorting descending samples a *Plackett-Luce ordering*
/// with weights `exp(key/temp)` — the principled "soft hardest-first" used by the
/// restart realiser. `temp → 0` recovers the deterministic order; large `temp`
/// approaches a uniform random permutation.
fn gumbel(rng: &mut Rng) -> f64 {
    -(-rng.unit().ln()).ln()
}

/// Order candidate indices of `pinned` by *Gumbel-perturbed* hardness: a randomised
/// hardest-first that still biases toward spending awkward letters early, but
/// explores a different commit sequence each draw. Deterministic given the `rng`
/// state, so a seeded restart schedule is fully reproducible. `temp` is in
/// tile-value units (the hardness scale): the per-restart diversity knob.
fn sort_rand_hardest_first(
    turn: &Turn,
    pinned: &[String],
    idx: &mut [usize],
    rng: &mut Rng,
    temp: f64,
    remcap: &[u32; 26],
) {
    // `bw == 0` is the original path exactly: the balance term is skipped, so the
    // key is `hardness + temp*gumbel` and the rng draw sequence is unchanged
    // (verdict-identical to pre-research/0014). `bw > 0` adds the research/0014
    // feasibility prior: prefer words that leave a higher-entropy residual bag.
    let bw = balance_w();
    let mut keyed: Vec<(usize, f64)> = idx
        .iter()
        .map(|&i| {
            let w = &pinned[i];
            let mut key = hardness(turn, w) as f64 + temp * gumbel(rng);
            if bw != 0.0 {
                let d = demand1(turn, w);
                let mut nrem = *remcap;
                for l in 0..26 {
                    nrem[l] = nrem[l].saturating_sub(d[l]);
                }
                key += bw * bag_entropy(&nrem);
            }
            (i, key)
        })
        .collect();
    keyed.sort_by(|a, b| b.1.partial_cmp(&a.1).expect("finite keys"));
    for (slot, (i, _)) in keyed.into_iter().enumerate() {
        idx[slot] = i;
    }
}

/// Bag-feasible candidate indices of `pinned`, ordered hardest-first when `rng` is
/// `None`; with `Some` it is the Gumbel-perturbed value ordering at temperature
/// `temp` (the restart realiser). The deterministic path is allocation-identical.
fn feasible_ordered_v(
    turn: &Turn,
    prem: &Premiums,
    pinned: &[String],
    remcap: &[u32; 26],
    budget: u32,
    rng: Option<&mut Rng>,
    temp: f64,
) -> Vec<usize> {
    let mut idx = feasible_filter(turn, pinned, remcap, budget);
    match rng {
        Some(r) => sort_rand_hardest_first(turn, pinned, &mut idx, r, temp, remcap),
        None => sort_hardest_first(turn, prem, pinned, &mut idx),
    }
    idx
}

/// Commit `word` on `turn`: compute its blanks against `remcap`, and return the
/// blanks plus the updated `(remcap, budget)`.
fn commit_word(
    turn: &Turn,
    prem: &Premiums,
    word: &str,
    remcap: &[u32; 26],
    budget: u32,
) -> (Vec<usize>, [u32; 26], u32) {
    let blanks = place_blanks(&[turn], prem, &[word.to_string()], remcap)
        .pop()
        .unwrap();
    let demand = demand1(turn, word);
    let mut blanks_on = [0u32; 26];
    for &p in &blanks {
        blanks_on[li(word.as_bytes()[p])] += 1;
    }
    let mut nrem = *remcap;
    for l in 0..26 {
        nrem[l] = nrem[l].saturating_sub(demand[l] - blanks_on[l]);
    }
    let nbudget = budget - blanks.len() as u32;
    (blanks, nrem, nbudget)
}

/// Realise a topology with a bag-tracking greedy DFS: turns in a
/// most-constrained-first visitation order (see [`fail_first_order`]; the
/// `REALISE_ORDER` knob below), each pinned by its committed parents; at every
/// turn try bag-feasible words *hardest-first* (spending awkward letters early to
/// keep the remaining bag balanced), backtracking to the next-best on a dead end.
/// `max_steps` bounds the total commits+backtracks.
///
/// Returns a [`Realization`]: the honest label ([`Outcome`]) — distinguishing a
/// completed search that found no fill (`Exhausted`, a true negative) from the
/// `max_steps` cutoff (`BudgetHit`, censored) — plus the [`Effort`] covariates.
///
/// Unlike [`realise`] this does the per-turn choice in Rust (no Clingo): for a
/// single pinned turn the only constraints are the pin and the global bag, both
/// trivially checkable, and Clingo's `#maximize` neither scales nor expresses the
/// balance heuristic. Clingo remains the joint within-batch solver in [`realise`].
pub fn realise_greedy(
    topo: &Topology,
    prem: &Premiums,
    pools: &[Vec<String>],
    max_steps: usize,
) -> Realization {
    // Variable (turn) visitation order, by `REALISE_ORDER`:
    //   `tree`     — tree/id order (the `0006` baseline; for A/B reproduction);
    //   `dynamic`  — forward-checking DFS, branch on the live minimum-domain turn
    //                (research/0008: a net loss — min-domain is a worse heuristic
    //                than the static proxy, kept as a reproducible probe);
    //   `fc`       — forward-checking on the static fail-first order (same order,
    //                early dead-end pruning; research/0008);
    //   `restart`  — fail-first variable order + *randomised value* ordering
    //                (Gumbel-perturbed hardest-first), run to a per-restart step cap
    //                and re-seeded until the total `max_steps` budget is spent. The
    //                first axis (value ordering) we randomise; aimed at the heavy-
    //                tailed m≥12 censoring (research/0009). Knobs: `REALISE_SEED`,
    //                `REALISE_RESTART_T` (temperature), `REALISE_RESTART_CAP`.
    //   `hybrid`   — greedy-prefix → Clingo-tail (handoff B; witness-only): greedy
    //                commits the first `n−REALISE_TAIL` fail-first turns under the
    //                restart engine's randomised value ordering, then Clingo solves
    //                the bag-depleted tail jointly. Tail-UNSAT re-seeds the prefix.
    //                Knobs: the `restart` set plus `REALISE_TAIL` (tail turns),
    //                `REALISE_TAIL_CAP` (per-tail-turn pool cap, 0 = uncapped), and
    //                `REALISE_HYBRID_PREFIX` (default `failfirst`; `easyfirst` defers
    //                the hard turns into the Clingo tail — a worse variant, 0010).
    //                A *negative result* at m=14 (research/0010); kept as a probe.
    //   default    — static fail-first (most-constrained by length/overlaps; the
    //                `0007` win, score-invariant at m≤8 so the predictor is safe).
    match std::env::var("REALISE_ORDER").as_deref() {
        Ok("tree") => {
            let order: Vec<usize> = (0..topo.turns.len()).collect();
            realise_greedy_ordered(topo, prem, pools, max_steps, &order)
        }
        Ok("dynamic") => realise_greedy_fc(topo, prem, pools, max_steps, true),
        Ok("fc") => realise_greedy_fc(topo, prem, pools, max_steps, false),
        Ok("restart") => realise_greedy_restart(topo, prem, pools, max_steps, &restart_cfg()),
        Ok("hybrid") => realise_hybrid(topo, prem, pools, max_steps, &hybrid_cfg()),
        _ => realise_greedy_ordered(topo, prem, pools, max_steps, &fail_first_order(topo)),
    }
}

/// Tunable knobs for the restart realiser. The `REALISE_ORDER=restart` dispatch
/// fills these from the environment ([`restart_cfg`]); tests construct one directly
/// so the engine is exercised without process-global env (and without env races
/// under parallel test threads).
#[derive(Clone, Copy, Debug)]
pub struct RestartCfg {
    /// Base seed for the carried `Rng` — the whole restart schedule is reproducible.
    pub seed: u64,
    /// Value-ordering temperature, in tile-value (hardness) units. `0.0` is
    /// deterministic hardest-first; larger mixes toward a uniform random order.
    pub temp: f64,
    /// Per-restart step cap; on hitting it we re-seed and try again.
    pub cap: usize,
}

/// The restart config from the environment, with the production defaults.
fn restart_cfg() -> RestartCfg {
    fn parse<T: std::str::FromStr>(k: &str, default: T) -> T {
        std::env::var(k).ok().and_then(|v| v.parse().ok()).unwrap_or(default)
    }
    RestartCfg {
        seed: parse("REALISE_SEED", 0x5EED_5EED_5EED_5EED),
        temp: parse("REALISE_RESTART_T", 6.0),
        cap: parse("REALISE_RESTART_CAP", 50_000),
    }
}

/// The hybrid config from the environment: the restart knobs plus `REALISE_TAIL`
/// (tail turns, default 3) and `REALISE_TAIL_CAP` (per-tail-turn pool cap, default
/// 0 = uncapped).
fn hybrid_cfg() -> HybridCfg {
    fn parse<T: std::str::FromStr>(k: &str, default: T) -> T {
        std::env::var(k).ok().and_then(|v| v.parse().ok()).unwrap_or(default)
    }
    HybridCfg {
        restart: restart_cfg(),
        tail_size: parse("REALISE_TAIL", 3),
        pool_cap: parse("REALISE_TAIL_CAP", 0),
        // Default fail-first (the better variant — research/0010: easy-first strands
        // the long words at a depleted bag); `REALISE_HYBRID_PREFIX=easyfirst` opts in.
        prefix_hardest_first: std::env::var("REALISE_HYBRID_PREFIX").as_deref() != Ok("easyfirst"),
        // Ground the tail ONCE per support and re-solve under assumptions (research/0011):
        // verdict-identical to the per-call `solve_tail`, but it stops re-grounding the
        // invariant candidate structure on every prefix re-draw. Opt-in until validated.
        ground_once: std::env::var("REALISE_TAIL_GROUND").is_ok(),
        // Cover-as-propagator variant of ground-once (research/0013): no `#sum`/`contrib`
        // in the grounding. Opt-in; measured against TailGround for verdict-identity.
        tail_prop: std::env::var("REALISE_TAIL_PROP").is_ok(),
    }
}

/// Realise with **randomized restarts** on the *value* ordering (research/0009).
/// The variable order is fixed at fail-first (`0007`, the winner); within it each
/// turn tries its candidates in a Gumbel-perturbed hardest-first order. One restart
/// runs the greedy DFS to a per-restart step cap; on `BudgetHit` we re-seed (the
/// carried `Rng` advances, so each restart draws a fresh commit sequence) and try
/// again until the total `max_steps` budget is spent.
///
/// Rationale: the m≥12 backtrack distribution is heavy-tailed — if *some* value
/// ordering admits a short solution path, restarts find it where the single
/// deterministic order is stuck deep in the tree. A per-restart `Exhausted` is still
/// a true negative (the DFS is complete for any value ordering), returned as-is;
/// otherwise the verdict is the censored `BudgetHit`. Effort is summed across
/// restarts, with `restarts` = number of re-seeds performed.
pub fn realise_greedy_restart(
    topo: &Topology,
    prem: &Premiums,
    pools: &[Vec<String>],
    max_steps: usize,
    cfg: &RestartCfg,
) -> Realization {
    let order = fail_first_order(topo);
    let mut rng = Rng::new(cfg.seed);
    let t0 = std::time::Instant::now();

    let mut total_steps = 0usize;
    let mut total_backtracks = 0usize;
    let mut deepest_dead_end = 0usize;
    let mut restarts = 0usize;
    let trace = std::env::var("REALISE_TRACE").is_ok();

    loop {
        let remaining = max_steps.saturating_sub(total_steps);
        // Effort summed across restarts (the per-restart Effort only counts its own
        // attempt); `restarts` is the public re-seed count.
        let effort = Effort {
            steps: total_steps,
            backtracks: total_backtracks,
            deepest_dead_end,
            restarts,
            wall_ns: t0.elapsed().as_nanos(),
        };
        if remaining == 0 {
            return Realization { outcome: Outcome::BudgetHit, effort };
        }
        let this_cap = cfg.cap.min(remaining).max(1);
        let r = realise_greedy_ordered_v(
            topo, prem, pools, this_cap, &order, Some(&mut rng), cfg.temp,
        );
        total_steps += r.effort.steps;
        total_backtracks += r.effort.backtracks;
        deepest_dead_end = deepest_dead_end.max(r.effort.deepest_dead_end);
        if trace {
            eprintln!("restart {restarts}: {} steps (cap {this_cap})", r.effort.steps);
        }
        match r.outcome {
            // A fill, or a complete search proving none exists (Exhausted is
            // value-ordering independent): either way, done. Re-wrap with the
            // running totals (which now include this attempt).
            Outcome::Realized(_) | Outcome::Exhausted => {
                return Realization {
                    outcome: r.outcome,
                    effort: Effort {
                        steps: total_steps,
                        backtracks: total_backtracks,
                        deepest_dead_end,
                        restarts,
                        wall_ns: t0.elapsed().as_nanos(),
                    },
                };
            }
            Outcome::BudgetHit => restarts += 1,
        }
    }
}

/// Tunable knobs for the hybrid realiser ([`realise_hybrid`]). `restart` drives the
/// greedy prefix's randomised value ordering and the re-seed schedule
/// (research/0009); `tail_size` is how many trailing fail-first turns Clingo solves
/// jointly; `pool_cap` caps each tail turn's candidate pool (0 = uncapped) as a
/// grounding guard. `pub` so tests construct it directly (no process-global env).
#[derive(Clone, Copy, Debug)]
pub struct HybridCfg {
    pub restart: RestartCfg,
    pub tail_size: usize,
    pub pool_cap: usize,
    /// Prefix visitation order: `true` = fail-first (hard turns committed greedily,
    /// easy turns to Clingo — the naive cut), `false` = easy-first (the hybrid's
    /// natural order: hard turns deferred *into* the Clingo tail).
    pub prefix_hardest_first: bool,
    /// Ground the tail once per support and re-solve under assumptions
    /// ([`TailGround`], research/0011) instead of re-grounding per prefix
    /// ([`solve_tail`]). Verdict-identical; far cheaper on churn supports.
    pub ground_once: bool,
    /// Like `ground_once`, but enforce the tile cover in a [`CoverProp`] propagator
    /// rather than a ground `#sum` ([`TailGroundProp`], research/0013). Removes the
    /// cover from the grounding (51% of the one-time cost). Requires `pool_cap == 0`;
    /// takes precedence over `ground_once` when both are set.
    pub tail_prop: bool,
}

/// Solve the hybrid *tail* — the `tail` turns (real turn indices, the suffix of the
/// fail-first order) — jointly with Clingo, given the greedy prefix's committed
/// `words` (indexed by turn idx), the remaining bag `remcap`, and blank `budget`.
/// Each tail turn is pinned by every overlap whose parent is in the prefix (a
/// committed letter) and shares an in-solve crossing edge with every overlap whose
/// parent is also in the tail. Feasibility-only — no `#maximize` (ADR-0003's wall;
/// we want a witness, not the optimum) — with the per-turn pool capped to `pool_cap`
/// (0 = no cap) as a grounding guard. The depleted bag collapses the feasible pools,
/// so the joint per-letter `#sum ≤ bag+blanks` cover is the binding constraint —
/// exactly where Clingo's joint propagation beats greedy's chronological tail
/// thrashing. Returns the chosen word and blank positions per tail turn (in `tail`
/// order), or `None` if the tail is UNSAT under this prefix.
#[allow(clippy::too_many_arguments)]
fn solve_tail(
    topo: &Topology,
    prem: &Premiums,
    pools: &[Vec<String>],
    tail: &[usize],
    words: &[String],
    remcap: &[u32; 26],
    budget: u32,
    pool_cap: usize,
) -> Option<(Vec<String>, Vec<Vec<usize>>)> {
    let tail_ids: std::collections::HashSet<usize> =
        tail.iter().map(|&i| topo.turns[i].id).collect();
    let turns: Vec<&Turn> = tail.iter().map(|&i| &topo.turns[i]).collect();

    let mut pools_b: Vec<Vec<String>> = Vec::with_capacity(turns.len());
    let mut edges: Vec<Edge> = Vec::new();
    for turn in &turns {
        let raw = &pools[turn.id - 1];
        let mut pins: Vec<(usize, u8)> = Vec::new();
        for o in &turn.word.overlaps {
            if tail_ids.contains(&o.cross_turn) {
                // Parent also in the tail: an in-solve letter-agreement edge.
                edges.push((turn.id, o.index, o.cross_turn, o.cross_index));
            } else {
                // Parent committed in the prefix: pin its crossing letter.
                let parent = &words[o.cross_turn - 1];
                pins.push((o.index - 1, parent.as_bytes()[o.cross_index - 1]));
            }
        }
        let pinned: Vec<String> = if pins.is_empty() {
            raw.clone()
        } else {
            filter_candidates(raw, &pins).iter().map(|w| w.to_string()).collect()
        };
        // Drop words whose new-tile demand alone overflows the residual bag beyond
        // the blank budget: provably in no solution (sound, unlike a score cap —
        // ADR-0003 — which would discard the low-scoring leftover-tile words the
        // tail needs). The depleted bag makes this collapse the pool hard, keeping
        // Clingo's grounding small (ADR-0002).
        let mut pool: Vec<String> =
            feasible_filter(turn, &pinned, remcap, budget).into_iter().map(|i| pinned[i].clone()).collect();
        let n_before = pool.len();
        if cap_pool(turn, prem, &mut pool, pool_cap) && std::env::var("REALISE_TRACE").is_ok() {
            eprintln!("  tail turn {} pool capped {} -> {}", turn.id, n_before, pool.len());
        }
        pools_b.push(pool);
    }

    let program = build_program(&turns, &pools_b, prem, remcap, budget, &edges, &[], false);
    // Harvest hot tail programs for offline clingo-config benchmarking (research/0010
    // handoff C). REALISE_DUMP_TAIL=<dir> writes each generated tail program to
    // <dir>/tail_<n>.lp; label SAT/UNSAT offline via the clingo CLI. Off by default.
    if let Ok(dir) = std::env::var("REALISE_DUMP_TAIL") {
        use std::sync::atomic::{AtomicUsize, Ordering};
        static N: AtomicUsize = AtomicUsize::new(0);
        let n = N.fetch_add(1, Ordering::Relaxed);
        let _ = std::fs::write(format!("{dir}/tail_{n:05}.lp"), &program);
    }
    let choice = solve_choices(&program, false)?;

    let tail_words: Vec<String> =
        turns.iter().enumerate().map(|(k, t)| pools_b[k][choice[&t.id]].clone()).collect();
    let tail_blanks = place_blanks(&turns, prem, &tail_words, remcap);
    Some((tail_words, tail_blanks))
}

/// Ground-once tail solver (research/0011). The tail's candidate structure
/// (`cand`/`contrib`/`char` + crossing) is invariant across a support's hundreds–
/// thousands of prefix re-draws; only the **pins** (committed parent letters) and
/// the **bag residual** change. So ground it ONCE with the full bag — declaring the
/// pins and the prefix's per-letter consumption as `#external` atoms — then re-solve
/// under assumptions. This turns the per-call gringo grounding (the measured wall,
/// research/0011) into one grounding plus near-free re-solves.
///
/// Verdict-identical to [`solve_tail`]: a word infeasible under the residual bag is
/// kept in the pool but rejected by the cover (now `tail_demand + consumed ≤
/// fullbag + blanks`, the `consumed` units carrying the prefix's draw); pins are
/// enforced by constraint rather than by pre-filtering the pool. Requires
/// `pool_cap == 0` (it grounds the full feasible pool by design).
struct TailGround {
    // `Option` only so we can move it through `Control::solve` (which consumes the
    // control and hands it back via `SolveHandle::close`) and restore it.
    ctl: Option<Control>,
    tail: Vec<usize>,                            // turn indices, tail order
    turn_ids: Vec<usize>,                        // tail[k] -> turn id
    pool: Vec<Vec<String>>,                      // per tail position: full-bag-feasible pool
    pins: Vec<Vec<(usize, usize, usize)>>,       // per pos: (word pos p, parent id, parent index)
    pin_lit: HashMap<(usize, usize, usize), SolverLiteral>, // (turn id, p, letter) -> lit
    consumed_lit: HashMap<(usize, u32), SolverLiteral>,     // (letter, k) -> lit
    usable_lit: HashMap<usize, SolverLiteral>,              // blank id I -> lit
}

impl TailGround {
    fn new(topo: &Topology, tail: &[usize], pools: &[Vec<String>]) -> TailGround {
        let tail_ids: std::collections::HashSet<usize> =
            tail.iter().map(|&i| topo.turns[i].id).collect();
        let full = bag_caps();
        let mut s = String::new();
        for i in 0..26 {
            s.push_str(&format!("fullbag({},{}).\n", lc(i), BAG[i]));
        }
        s.push_str(&format!("blankid(1..{BLANKS}).\n"));
        s.push_str(&format!("#external usable(1..{BLANKS}).\n"));
        for i in 0..26 {
            if BAG[i] > 0 {
                s.push_str(&format!("#external consumed({},1..{}).\n", lc(i), BAG[i]));
            }
        }

        // Positions per turn that need a `char` fact: every crossing cell touches BOTH
        // endpoints, but each overlap is recorded only on the child — so a turn needs
        // char at its own overlap indices AND at every `cross_index` where a tail child
        // reuses it (the parent side, e.g. an opener with no overlap object of its own).
        let mut char_pos: HashMap<usize, Vec<usize>> = HashMap::new();
        for &ti in tail {
            let turn = &topo.turns[ti];
            for o in &turn.word.overlaps {
                char_pos.entry(turn.id).or_default().push(o.index);
                if tail_ids.contains(&o.cross_turn) {
                    char_pos.entry(o.cross_turn).or_default().push(o.cross_index);
                }
            }
        }
        for v in char_pos.values_mut() {
            v.sort_unstable();
            v.dedup();
        }

        let mut pool: Vec<Vec<String>> = Vec::with_capacity(tail.len());
        let mut pins: Vec<Vec<(usize, usize, usize)>> = Vec::with_capacity(tail.len());
        let mut turn_ids: Vec<usize> = Vec::with_capacity(tail.len());
        for &ti in tail {
            let turn = &topo.turns[ti];
            let id = turn.id;
            turn_ids.push(id);
            // Sound, call-invariant pool: feasible against the FULL bag (the residual
            // tightening is enforced at solve time by the `consumed` cover units).
            let raw = &pools[id - 1];
            let words: Vec<String> =
                feasible_filter(turn, raw, &full, BLANKS).into_iter().map(|k| raw[k].clone()).collect();
            let positions = char_pos.get(&id).cloned().unwrap_or_default();
            s.push_str(&format!("turn({id}).\n"));
            for (c, word) in words.iter().enumerate() {
                s.push_str(&format!("cand({id},{c}).\n"));
                let cc = contrib_counts(turn, word);
                for i in 0..26 {
                    if cc[i] > 0 {
                        s.push_str(&format!("contrib({id},{c},{},{}).\n", lc(i), cc[i]));
                    }
                }
                for &p in &positions {
                    let l = li(word.as_bytes()[p - 1]);
                    s.push_str(&format!("char({id},{c},{p},{}).\n", lc(l)));
                }
            }
            let mut my_pins = Vec::new();
            for o in &turn.word.overlaps {
                if tail_ids.contains(&o.cross_turn) {
                    // Tail-internal edge: agreement enforced in-solve. Each overlap is
                    // stored once (on the child), so emit unconditionally — no dupes.
                    s.push_str(&format!(
                        "cross({id},{},{},{}).\n",
                        o.index, o.cross_turn, o.cross_index
                    ));
                } else {
                    // Prefix-facing pin: the committed parent letter varies per call.
                    my_pins.push((o.index, o.cross_turn, o.cross_index));
                    for i in 0..26 {
                        s.push_str(&format!("#external pin({id},{},{}).\n", o.index, lc(i)));
                    }
                }
            }
            pool.push(words);
            pins.push(my_pins);
        }

        s.push_str(
            "\
letter(L) :- fullbag(L,_).
1 { play(T,C) : cand(T,C) } 1 :- turn(T).
crosschar(T,P,L) :- play(T,C), char(T,C,P,L).
:- cross(T1,P1,T2,P2), crosschar(T1,P1,L1), crosschar(T2,P2,L2), L1 != L2.
% Pin via the derived crosschar, NOT play(T,C),char(T,C,P,L2): the latter grounds
% one constraint per (pin-letter x candidate) ~ 25*|pool| per pin position (5.3M
% instances, 30% of the whole grounding on a t=5 tail). crosschar already projects
% the played char onto (T,P), so this grounds ~26*26 per position (research/0013).
:- pin(T,P,L), crosschar(T,P,L2), L2 != L.
{ blanktok(I,L) : letter(L) } 1 :- blankid(I), usable(I).
blanks_on(L,BC) :- letter(L), BC = #count{ I : blanktok(I,L) }.
:- letter(L), fullbag(L,FB), blanks_on(L,BC), #sum{ Cnt,p,T : play(T,C), contrib(T,C,L,Cnt) ; 1,q,K : consumed(L,K) } > FB + BC.
#show play/2.
",
        );

        // Harvest the once-ground full-bag program for offline grounding analysis
        // (research/0012 Lever 1 — the contrib-dedup re-measurement must run on THIS
        // full-pool program, not the pin/remcap-filtered per-call one). Off by default.
        if let Ok(dir) = std::env::var("REALISE_DUMP_GROUND") {
            use std::sync::atomic::{AtomicUsize, Ordering};
            static N: AtomicUsize = AtomicUsize::new(0);
            let n = N.fetch_add(1, Ordering::Relaxed);
            let _ = std::fs::write(format!("{dir}/ground_{n:05}.lp"), &s);
        }

        let mut ctl = control(vec![]).expect("clingo control");
        ctl.add("base", &[], &s).expect("add tail-ground program");
        let part = Part::new("base", vec![]).expect("part");
        ctl.ground(&[part]).expect("ground tail");

        let mut pin_lit = HashMap::new();
        let mut consumed_lit = HashMap::new();
        let mut usable_lit = HashMap::new();
        {
            let atoms = ctl.symbolic_atoms().expect("symbolic atoms");
            for atom in atoms.iter().expect("atoms iter") {
                let sym = atom.symbol().expect("symbol");
                let name = match sym.name() {
                    Ok(n) => n,
                    Err(_) => continue,
                };
                let lit = atom.literal().expect("literal");
                let letter = |sy: &clingo::Symbol| (sy.name().expect("ln").as_bytes()[0] - b'a') as usize;
                match name {
                    "pin" => {
                        let a = sym.arguments().expect("pin args");
                        pin_lit.insert(
                            (a[0].number().expect("t") as usize, a[1].number().expect("p") as usize, letter(&a[2])),
                            lit,
                        );
                    }
                    "consumed" => {
                        let a = sym.arguments().expect("consumed args");
                        consumed_lit.insert((letter(&a[0]), a[1].number().expect("k") as u32), lit);
                    }
                    "usable" => {
                        let a = sym.arguments().expect("usable args");
                        usable_lit.insert(a[0].number().expect("i") as usize, lit);
                    }
                    _ => {}
                }
            }
        }

        TailGround { ctl: Some(ctl), tail: tail.to_vec(), turn_ids, pool, pins, pin_lit, consumed_lit, usable_lit }
    }

    /// Re-solve the ground tail for one prefix commit: pins from `words`, bag residual
    /// `remcap`, blank `budget`. Returns chosen words + blank positions per tail turn
    /// (tail order), or `None` if UNSAT under this prefix. Verdict matches [`solve_tail`].
    fn solve(
        &mut self,
        topo: &Topology,
        prem: &Premiums,
        words: &[String],
        remcap: &[u32; 26],
        budget: u32,
    ) -> Option<(Vec<String>, Vec<Vec<usize>>)> {
        // Collect the externals to make true for this prefix. Everything else stays at
        // its default-false (externals are false unless assigned), so we toggle only
        // this set true before the solve and back to false after — keeping the
        // invariant "all externals false between calls". Assumptions are NOT usable
        // here: an external defaults to false, so a true *assumption* conflicts with it.
        let mut active: Vec<SolverLiteral> = Vec::new();
        // Pins: the committed parent letter at each prefix-facing crossing.
        for (k, ps) in self.pins.iter().enumerate() {
            let id = self.turn_ids[k];
            for &(p, parent, parent_idx) in ps {
                let l = li(words[parent - 1].as_bytes()[parent_idx - 1]);
                match self.pin_lit.get(&(id, p, l)) {
                    Some(&lit) => active.push(lit),
                    None => return None, // committed letter never appears at p: tail UNSAT
                }
            }
        }
        // Prefix consumption per letter, folded into the cover bound via unit externals.
        for i in 0..26 {
            let consumed = (BAG[i] as u32).saturating_sub(remcap[i]);
            for k in 1..=consumed {
                active.push(self.consumed_lit[&(i, k)]);
            }
        }
        // Residual blank budget: enable exactly that many blank tokens.
        for id in 1..=budget {
            active.push(self.usable_lit[&(id as usize)]);
        }

        {
            let ctl = self.ctl.as_mut().expect("tail control");
            for &lit in &active {
                ctl.assign_external(lit, TruthValue::True).expect("assign true");
            }
        }
        let ctl = self.ctl.take().expect("tail control");
        let mut handle = ctl.solve(SolveMode::YIELD, &[]).expect("solve tail");
        handle.resume().expect("resume");
        let choice = match handle.model() {
            Ok(Some(model)) => Some(read_choice(model)),
            Ok(None) => None,
            Err(e) => panic!("clingo model error: {e}"),
        };
        // `close` hands the (still-ground) control back for the next prefix's re-solve.
        self.ctl = Some(handle.close().expect("close"));
        {
            // Reset the externals we set, restoring the all-false invariant.
            let ctl = self.ctl.as_mut().expect("tail control");
            for &lit in &active {
                ctl.assign_external(lit, TruthValue::False).expect("assign false");
            }
        }
        let choice = choice?;

        let turns: Vec<&Turn> = self.tail.iter().map(|&i| &topo.turns[i]).collect();
        let tail_words: Vec<String> =
            self.turn_ids.iter().enumerate().map(|(k, &id)| self.pool[k][choice[&id]].clone()).collect();
        let tail_blanks = place_blanks(&turns, prem, &tail_words, remcap);
        Some((tail_words, tail_blanks))
    }
}

/// Per-call parameters the cover propagator reads (injected by [`TailGroundProp`]
/// before each re-solve via shared interior mutability — the propagator is owned by
/// Clingo after registration, so this `Rc<RefCell<…>>` is how the varying bag
/// residual and blank budget reach it without re-grounding).
#[derive(Default)]
struct CoverParams {
    draw: [i32; 26],
    budget: i32,
}

/// Theory propagator enforcing the tile cover `Σ_L max(0, demand[L] + draw[L] −
/// fullbag[L]) ≤ budget` in Rust instead of as a ground `#sum` (research/0013). The
/// `#sum` aggregate instantiates one element per (candidate, letter) — ~1.2M on a
/// t=5 tail, 51% of the grounding — and that instantiation is invariant under fact
/// dedup. Moving it to a propagator emits *zero* `contrib` facts and no cover rule,
/// removing both the aggregate grounding and the per-call full-pool solve of it.
///
/// `demand[L]` is the summed per-letter contribution of the currently-true `play`
/// atoms (≤ one per turn). The deficit (blanks float to any letter, so the minimum
/// blanks needed is the summed per-letter shortfall) is **monotonic** in the set of
/// assigned plays — contrib ≥ 0 — so a partial assignment that already overflows can
/// be refuted immediately, giving early pruning the native `#sum` also has. Verdict-
/// identical to [`TailGround`]'s `#sum` cover at every total assignment.
struct CoverProp {
    /// (turn id, candidate index) -> contrib vector, supplied at construction.
    contrib_by_cand: HashMap<(usize, usize), [i16; 26]>,
    /// solver-literal integer of a true `play` atom -> its contrib vector. Built once
    /// at the first `init` (mapping is grounding-invariant); reused across re-solves.
    lit_contrib: HashMap<i32, [i16; 26]>,
    mapped: bool,
    /// Running per-letter demand from the currently-true plays, and the plays
    /// themselves (for the conflict nogood). Reset each `init` (i.e. each re-solve).
    total: [i32; 26],
    assigned: Vec<SolverLiteral>,
    params: Rc<RefCell<CoverParams>>,
}

impl CoverProp {
    fn new(contrib_by_cand: HashMap<(usize, usize), [i16; 26]>, params: Rc<RefCell<CoverParams>>) -> CoverProp {
        CoverProp {
            contrib_by_cand,
            lit_contrib: HashMap::new(),
            mapped: false,
            total: [0; 26],
            assigned: Vec::new(),
            params,
        }
    }
    /// Current cover deficit (minimum blanks the played tiles would need).
    fn deficit(&self, draw: &[i32; 26]) -> i32 {
        let mut d = 0;
        for i in 0..26 {
            let need = self.total[i] + draw[i] - BAG[i] as i32;
            if need > 0 {
                d += need;
            }
        }
        d
    }
}

impl Propagator for CoverProp {
    fn init(&mut self, init: &mut PropagateInit) -> bool {
        // Reset the running cover state for this solve. The literal->contrib mapping
        // is grounding-invariant, so build it only once (re-mapping every re-solve
        // would reintroduce the per-call cost ground-once exists to remove).
        self.total = [0; 26];
        self.assigned.clear();
        if self.mapped {
            return true;
        }
        let sig = Signature::new("play", 2, true).expect("play sig");
        let atoms = init.symbolic_atoms().expect("symbolic atoms");
        let mut it = atoms.iter_with_signature(sig).expect("play iter");
        let mut watches = Vec::new();
        while let Some(item) = it.next() {
            let sym = item.symbol().expect("play symbol");
            let args = sym.arguments().expect("play args");
            let t = args[0].number().expect("t") as usize;
            let c = args[1].number().expect("c") as usize;
            let contrib = match self.contrib_by_cand.get(&(t, c)) {
                Some(&v) => v,
                None => continue,
            };
            let slit = init.solver_literal(item.literal().expect("play lit")).expect("solver lit");
            self.lit_contrib.insert(slit.get_integer(), contrib);
            watches.push(slit);
        }
        for slit in watches {
            init.add_watch(slit).expect("add watch");
        }
        self.mapped = true;
        true
    }

    fn propagate(&mut self, control: &mut PropagateControl, changes: &[SolverLiteral]) -> bool {
        for &lit in changes {
            if let Some(&contrib) = self.lit_contrib.get(&lit.get_integer()) {
                for i in 0..26 {
                    self.total[i] += contrib[i] as i32;
                }
                self.assigned.push(lit);
            }
        }
        let params = self.params.borrow();
        if self.deficit(&params.draw) > params.budget {
            // The played tiles overflow the bag beyond what blanks can cover: this set
            // of plays cannot co-occur. The clause is falsified by the current
            // assignment (all `assigned` are true), so it forces a backtrack.
            let clause: Vec<SolverLiteral> = self.assigned.iter().map(|l| l.negate()).collect();
            match control.add_clause(&clause, ClauseType::Learnt) {
                Ok(false) => return true,
                Ok(true) => {}
                Err(_) => return false,
            }
            match control.propagate() {
                Ok(false) => return true,
                Ok(true) => {}
                Err(_) => return false,
            }
        }
        true
    }

    fn undo(&mut self, _control: &mut PropagateControl, changes: &[SolverLiteral]) {
        for &lit in changes {
            if let Some(&contrib) = self.lit_contrib.get(&lit.get_integer()) {
                for i in 0..26 {
                    self.total[i] -= contrib[i] as i32;
                }
                if let Some(pos) = self.assigned.iter().position(|&l| l == lit) {
                    self.assigned.swap_remove(pos);
                }
            }
        }
    }
}

/// Control context carrying the cover propagator (the `clingo` crate attaches a
/// propagator through a [`ControlCtx`]; the other slots use the no-op defaults).
struct CoverCtx {
    non: defaults::Non,
    prop: CoverProp,
}
impl ControlCtx for CoverCtx {
    type L = defaults::Non;
    type P = CoverProp;
    type O = defaults::Non;
    type F = defaults::Non;
    fn logger(&mut self) -> (&mut Self::L, u32) {
        (&mut self.non, 0)
    }
    fn propagator(&mut self) -> (&mut Self::P, bool) {
        (&mut self.prop, false)
    }
    fn observer(&mut self) -> (&mut Self::O, bool) {
        (&mut self.non, false)
    }
    fn function_handler(&mut self) -> &mut Self::F {
        &mut self.non
    }
}

/// Ground-once tail solver with the tile cover in a [`CoverProp`] propagator rather
/// than a ground `#sum` (research/0013, `REALISE_TAIL_PROP=1`). Same structure as
/// [`TailGround`] — full-bag-feasible pool, pins/blank-budget vary per call — but the
/// program emits no `contrib`/`consumed`/`usable`/`blanktok` facts and no cover rule:
/// just `cand`/`char`/`cross` + the choice and crossing constraints, with the cover
/// enforced in Rust. The bag residual and blank budget reach the propagator through a
/// shared [`CoverParams`] cell set before each solve.
///
/// **MEASURED NEGATIVE — opt-in artifact only, not a usable path (research/0013).**
/// It is verdict-identical (see `tail_prop_matches_ground_once`) and it does cut the
/// one-time grounding (the `#sum` cover is 51% of it), but per-call *solving* blows up:
/// support #1 (12 s / 11 calls under [`TailGround`]) did not finish in >200 s. The
/// UNSAT tail solves the native `#sum` refutes in ~0 ms (research/0011) explode because
/// [`CoverProp`] only learns a per-tuple nogood over the ~5 played atoms when an
/// assignment overflows — refuting UNSAT over a 42 k-candidate pool needs astronomically
/// many such nogoods, whereas clasp's `#sum` reasons about the *bound*. Removing the
/// `#sum` removes the very propagation that made solving free. A propagator that could
/// win would have to replicate clasp's weight-constraint *propagation* (bound-based
/// value pruning), not just detect conflicts — a far larger undertaking whose only
/// payoff is the one-time grounding. Kept behind the flag as the tested base for that.
struct TailGroundProp {
    ctl: Option<GenericControl<CoverCtx>>,
    tail: Vec<usize>,
    turn_ids: Vec<usize>,
    pool: Vec<Vec<String>>,
    pins: Vec<Vec<(usize, usize, usize)>>,
    pin_lit: HashMap<(usize, usize, usize), SolverLiteral>,
    params: Rc<RefCell<CoverParams>>,
}

impl TailGroundProp {
    fn new(topo: &Topology, tail: &[usize], pools: &[Vec<String>]) -> TailGroundProp {
        let tail_ids: std::collections::HashSet<usize> =
            tail.iter().map(|&i| topo.turns[i].id).collect();
        let full = bag_caps();
        let mut s = String::new();
        s.push_str(&format!("#external usable(1..{BLANKS}).\n")); // kept inert: see note below

        // Same crossing-cell bookkeeping as TailGround::new — char on both endpoints.
        let mut char_pos: HashMap<usize, Vec<usize>> = HashMap::new();
        for &ti in tail {
            let turn = &topo.turns[ti];
            for o in &turn.word.overlaps {
                char_pos.entry(turn.id).or_default().push(o.index);
                if tail_ids.contains(&o.cross_turn) {
                    char_pos.entry(o.cross_turn).or_default().push(o.cross_index);
                }
            }
        }
        for v in char_pos.values_mut() {
            v.sort_unstable();
            v.dedup();
        }

        let mut pool: Vec<Vec<String>> = Vec::with_capacity(tail.len());
        let mut pins: Vec<Vec<(usize, usize, usize)>> = Vec::with_capacity(tail.len());
        let mut turn_ids: Vec<usize> = Vec::with_capacity(tail.len());
        let mut contrib_by_cand: HashMap<(usize, usize), [i16; 26]> = HashMap::new();
        for &ti in tail {
            let turn = &topo.turns[ti];
            let id = turn.id;
            turn_ids.push(id);
            let raw = &pools[id - 1];
            let words: Vec<String> =
                feasible_filter(turn, raw, &full, BLANKS).into_iter().map(|k| raw[k].clone()).collect();
            let positions = char_pos.get(&id).cloned().unwrap_or_default();
            s.push_str(&format!("turn({id}).\n"));
            for (c, word) in words.iter().enumerate() {
                s.push_str(&format!("cand({id},{c}).\n"));
                // contrib lives in the propagator, NOT the ground program.
                let cc = contrib_counts(turn, word);
                let mut v = [0i16; 26];
                for i in 0..26 {
                    v[i] = cc[i] as i16;
                }
                contrib_by_cand.insert((id, c), v);
                for &p in &positions {
                    let l = li(word.as_bytes()[p - 1]);
                    s.push_str(&format!("char({id},{c},{p},{}).\n", lc(l)));
                }
            }
            let mut my_pins = Vec::new();
            for o in &turn.word.overlaps {
                if tail_ids.contains(&o.cross_turn) {
                    s.push_str(&format!("cross({id},{},{},{}).\n", o.index, o.cross_turn, o.cross_index));
                } else {
                    my_pins.push((o.index, o.cross_turn, o.cross_index));
                    for i in 0..26 {
                        s.push_str(&format!("#external pin({id},{},{}).\n", o.index, lc(i)));
                    }
                }
            }
            pool.push(words);
            pins.push(my_pins);
        }

        // No `contrib`/`consumed`/`usable`/`blanktok`/`#sum`: the cover is the
        // propagator's job. `usable` is declared (above) only so the symbol exists and
        // never grounds a cover — it is otherwise inert. The pin constraint uses the
        // derived `crosschar` (research/0013), same as TailGround.
        s.push_str(
            "\
1 { play(T,C) : cand(T,C) } 1 :- turn(T).
crosschar(T,P,L) :- play(T,C), char(T,C,P,L).
:- cross(T1,P1,T2,P2), crosschar(T1,P1,L1), crosschar(T2,P2,L2), L1 != L2.
:- pin(T,P,L), crosschar(T,P,L2), L2 != L.
#show play/2.
",
        );

        let params = Rc::new(RefCell::new(CoverParams::default()));
        let ctx = CoverCtx { non: defaults::Non, prop: CoverProp::new(contrib_by_cand, params.clone()) };
        let mut ctl = control_with_context(vec![], ctx).expect("control_with_context");
        ctl.add("base", &[], &s).expect("add prop program");
        let part = Part::new("base", vec![]).expect("part");
        ctl.ground(&[part]).expect("ground prop tail");

        let mut pin_lit = HashMap::new();
        {
            let atoms = ctl.symbolic_atoms().expect("symbolic atoms");
            for atom in atoms.iter().expect("atoms iter") {
                let sym = atom.symbol().expect("symbol");
                if sym.name().ok() != Some("pin") {
                    continue;
                }
                let a = sym.arguments().expect("pin args");
                let letter = (a[2].name().expect("ln").as_bytes()[0] - b'a') as usize;
                pin_lit.insert(
                    (a[0].number().expect("t") as usize, a[1].number().expect("p") as usize, letter),
                    atom.literal().expect("literal"),
                );
            }
        }

        TailGroundProp { ctl: Some(ctl), tail: tail.to_vec(), turn_ids, pool, pins, pin_lit, params }
    }

    /// Re-solve for one prefix commit. Verdict matches [`TailGround::solve`].
    fn solve(
        &mut self,
        topo: &Topology,
        prem: &Premiums,
        words: &[String],
        remcap: &[u32; 26],
        budget: u32,
    ) -> Option<(Vec<String>, Vec<Vec<usize>>)> {
        // Inject this prefix's bag residual and blank budget into the propagator.
        {
            let mut p = self.params.borrow_mut();
            for i in 0..26 {
                p.draw[i] = (BAG[i] as u32).saturating_sub(remcap[i]) as i32;
            }
            p.budget = budget as i32;
        }
        // Pins: committed parent letters as true externals (default-false otherwise).
        let mut active: Vec<SolverLiteral> = Vec::new();
        for (k, ps) in self.pins.iter().enumerate() {
            let id = self.turn_ids[k];
            for &(p, parent, parent_idx) in ps {
                let l = li(words[parent - 1].as_bytes()[parent_idx - 1]);
                match self.pin_lit.get(&(id, p, l)) {
                    Some(&lit) => active.push(lit),
                    None => return None, // committed letter never appears at p: tail UNSAT
                }
            }
        }
        {
            let ctl = self.ctl.as_mut().expect("prop control");
            for &lit in &active {
                ctl.assign_external(lit, TruthValue::True).expect("assign true");
            }
        }
        let ctl = self.ctl.take().expect("prop control");
        let mut handle = ctl.solve(SolveMode::YIELD, &[]).expect("solve prop tail");
        handle.resume().expect("resume");
        let choice = match handle.model() {
            Ok(Some(model)) => Some(read_choice(model)),
            Ok(None) => None,
            Err(e) => panic!("clingo model error: {e}"),
        };
        self.ctl = Some(handle.close().expect("close"));
        {
            let ctl = self.ctl.as_mut().expect("prop control");
            for &lit in &active {
                ctl.assign_external(lit, TruthValue::False).expect("assign false");
            }
        }
        let choice = choice?;

        let turns: Vec<&Turn> = self.tail.iter().map(|&i| &topo.turns[i]).collect();
        let tail_words: Vec<String> =
            self.turn_ids.iter().enumerate().map(|(k, &id)| self.pool[k][choice[&id]].clone()).collect();
        let tail_blanks = place_blanks(&turns, prem, &tail_words, remcap);
        Some((tail_words, tail_blanks))
    }
}

/// Inner-loop instrumentation for one [`realise_hybrid`] call (research/0010): how
/// the outer restart loop actually breaks down — printed under `REALISE_TRACE` so
/// the failure mode (prefix-thrash vs tail-UNSAT-churn vs slow-Clingo) is legible
/// rather than hidden inside the `restarts` count.
#[derive(Default)]
struct HybridStats {
    /// Outer-loop iterations (= prefix attempts).
    outer: usize,
    /// Prefix attempts that hit the per-restart step cap without committing (Clingo
    /// never ran) — the "greedy prefix thrashes" mode.
    prefix_budgethit: usize,
    /// Clingo tail-solves run (= prefix attempts that did commit).
    clingo_calls: usize,
    /// Of those, how many were SAT (0 or 1 — the first SAT returns).
    clingo_sat: usize,
    /// Total / max wall in Clingo, and the subtotal spent on UNSAT calls — the
    /// "is it infeasible or just slow?" split.
    clingo_ns: u128,
    clingo_ns_max: u128,
    clingo_unsat_ns: u128,
}

impl HybridStats {
    fn record_tail(&mut self, dt: u128, sat: bool) {
        self.clingo_calls += 1;
        self.clingo_ns += dt;
        self.clingo_ns_max = self.clingo_ns_max.max(dt);
        if sat {
            self.clingo_sat += 1;
        } else {
            self.clingo_unsat_ns += dt;
        }
    }
    fn report(&self, n: usize, t: usize, label: &str, total_ns: u128) {
        let ms = |x: u128| x as f64 / 1e6;
        let unsat = self.clingo_calls - self.clingo_sat;
        let unsat_avg = if unsat > 0 { ms(self.clingo_unsat_ns) / unsat as f64 } else { 0.0 };
        eprintln!(
            "hybrid n={n} t={t} -> {label}: outer={} prefix_thrash={} | clingo={} (sat={} unsat={}) \
             clingo_time={:.2}s (unsat avg={:.1}ms max={:.1}ms) | greedy_time={:.2}s",
            self.outer,
            self.prefix_budgethit,
            self.clingo_calls,
            self.clingo_sat,
            unsat,
            ms(self.clingo_ns) / 1e3,
            unsat_avg,
            ms(self.clingo_ns_max),
            (ms(total_ns) - ms(self.clingo_ns)) / 1e3,
        );
    }
}

/// Realise via the **greedy-prefix → Clingo-tail hybrid** (handoff B; witness-only).
/// Greedy commits the first `n − tail_size` turns of the fail-first order under the
/// restart engine's Gumbel-perturbed hardest-first value ordering; the remaining
/// `tail_size` turns — the bag-depleted near-exact-anagram tail where greedy's
/// chronological backtracking thrashes — are handed to Clingo as one joint,
/// feasibility-only solve ([`solve_tail`]). Tail-SAT → a witness fill. Tail-UNSAT →
/// re-seed the prefix (a fresh randomised order, hence a fresh prefix and a fresh
/// tail) and retry, until the `max_steps` budget is spent.
///
/// Honest labels (B semantics): a tail-UNSAT certifies only that *this prefix* admits
/// no completion, never the support — so it is never escalated to `Exhausted`; the
/// censored verdict stays `BudgetHit`. The one true negative the hybrid *can* emit is
/// a **prefix** `Exhausted`: if the greedy prefix search itself exhausts with no
/// feasible commitment, no completion can exist, so the support is infeasible. Effort
/// is summed across restarts; `restarts` counts re-seeds (tail-UNSAT + prefix budget
/// hits). Composes with research/0009: the prefix *is* the restart engine.
pub fn realise_hybrid(
    topo: &Topology,
    prem: &Premiums,
    pools: &[Vec<String>],
    max_steps: usize,
    cfg: &HybridCfg,
) -> Realization {
    let order =
        if cfg.prefix_hardest_first { fail_first_order(topo) } else { easy_first_order(topo) };
    let n = order.len();
    let t = cfg.tail_size.min(n);
    let prefix_len = n - t;
    let tail: Vec<usize> = order[prefix_len..].to_vec();
    // Stats line only; NOT REALISE_TRACE (that also fires the greedy per-step trace,
    // which at m=14 is millions of lines). REALISE_TRACE implies stats too.
    let trace = std::env::var("REALISE_HYBRID_STATS").is_ok()
        || std::env::var("REALISE_TRACE").is_ok();
    let t0 = std::time::Instant::now();

    // Merge a tail solution into a (partial) prefix fill and assemble.
    let finish = |mut words: Vec<String>, mut blanks: Vec<Vec<usize>>, tw: Vec<String>, tb: Vec<Vec<usize>>| {
        for (k, &i) in tail.iter().enumerate() {
            words[i] = tw[k].clone();
            blanks[i] = tb[k].clone();
        }
        assemble(topo, prem, words, blanks)
    };

    let mut st = HybridStats::default();

    // Free harvest (research/0014): if REALISE_TAILLOG is set, every tail call below
    // logs (residual bag, tail-DOF features) → SAT/UNSAT. One support id per call,
    // so a support's restarts join for the within-support signal check.
    let logging = taillog_file().is_some();
    let support_id =
        if logging { SUPPORT_SEQ.fetch_add(1, Ordering::Relaxed) } else { 0 };
    let tail_feat = if logging { tail_features_json(topo, &tail) } else { String::new() };
    let mut call_idx = 0usize;

    // Ground the tail ONCE per support and re-solve under assumptions (research/0011)
    // when opted in; verdict-identical to the per-call `solve_tail` but it stops
    // re-grounding the invariant tail structure on every prefix re-draw. Needs an
    // uncapped pool (it grounds the full feasible pool by design). The grounding is
    // *lazy* — built on the first actual tail solve — so a prefix-thrash support that
    // never reaches Clingo pays nothing. A small closure dispatches the active path.
    // `tail_prop` (cover-as-propagator, research/0013) takes precedence over plain
    // `ground_once`; both require an uncapped pool. Each grounds lazily on the first
    // real tail solve, so prefix-thrash supports never pay for it.
    let want_prop = cfg.tail_prop && cfg.pool_cap == 0;
    let want_ground = cfg.ground_once && cfg.pool_cap == 0 && !want_prop;
    let mut tg: Option<TailGround> = None;
    let mut tgp: Option<TailGroundProp> = None;
    let solve_one = |tg: &mut Option<TailGround>,
                     tgp: &mut Option<TailGroundProp>,
                     words: &[String],
                     remcap: &[u32; 26],
                     budget: u32| {
        if want_prop {
            tgp.get_or_insert_with(|| TailGroundProp::new(topo, &tail, pools))
                .solve(topo, prem, words, remcap, budget)
        } else if want_ground {
            tg.get_or_insert_with(|| TailGround::new(topo, &tail, pools))
                .solve(topo, prem, words, remcap, budget)
        } else {
            solve_tail(topo, prem, pools, &tail, words, remcap, budget, cfg.pool_cap)
        }
    };

    // Degenerate empty prefix: nothing to randomise, so a single complete Clingo
    // solve over the whole topology decides it (SAT → witness, UNSAT → a real
    // support `Exhausted`). Re-seeding would only repeat the identical solve.
    if prefix_len == 0 {
        let blank = vec![String::new(); n];
        let tc = std::time::Instant::now();
        let tail_r = solve_one(&mut tg, &mut tgp, &blank, &bag_caps(), BLANKS);
        let dt = tc.elapsed().as_nanos();
        st.outer = 1;
        st.record_tail(dt, tail_r.is_some());
        if logging {
            taillog_line(support_id, 0, &bag_caps(), BLANKS, tail_r.is_some(), dt, &tail_feat);
        }
        let total = t0.elapsed().as_nanos();
        let effort = Effort { wall_ns: total, ..Default::default() };
        let (outcome, label) = match tail_r {
            Some((tw, tb)) => {
                (Outcome::Realized(finish(blank, vec![Vec::new(); n], tw, tb)), "Realized")
            }
            None => (Outcome::Exhausted, "Exhausted"),
        };
        if trace {
            st.report(n, t, label, total);
        }
        return Realization { outcome, effort };
    }

    // Effort snapshot; takes the accumulators as args so it captures only `t0`.
    let effort = |steps, backtracks, deepest_dead_end, restarts| Effort {
        steps,
        backtracks,
        deepest_dead_end,
        restarts,
        wall_ns: t0.elapsed().as_nanos(),
    };

    let mut rng = Rng::new(cfg.restart.seed);
    let mut total_steps = 0usize;
    let mut total_backtracks = 0usize;
    let mut deepest_dead_end = 0usize;
    let mut restarts = 0usize;

    loop {
        let remaining = max_steps.saturating_sub(total_steps);
        if remaining == 0 {
            if trace {
                st.report(n, t, "BudgetHit", t0.elapsed().as_nanos());
            }
            return Realization {
                outcome: Outcome::BudgetHit,
                effort: effort(total_steps, total_backtracks, deepest_dead_end, restarts),
            };
        }
        st.outer += 1;
        let this_cap = cfg.restart.cap.min(remaining).max(1);
        let (pfx, eff) = realise_greedy_prefix(
            topo, prem, pools, this_cap, &order, prefix_len, Some(&mut rng), cfg.restart.temp,
        );
        total_steps += eff.steps;
        total_backtracks += eff.backtracks;
        deepest_dead_end = deepest_dead_end.max(eff.deepest_dead_end);

        match pfx {
            // The prefix search completed with no feasible commitment: no completion
            // can exist, so the support is infeasible — a true negative.
            PrefixOutcome::Exhausted => {
                if trace {
                    st.report(n, t, "Exhausted", t0.elapsed().as_nanos());
                }
                return Realization {
                    outcome: Outcome::Exhausted,
                    effort: effort(total_steps, total_backtracks, deepest_dead_end, restarts),
                };
            }
            // The prefix DFS hit its per-attempt cap without committing — Clingo never
            // ran (the "greedy prefix thrashes" mode); re-seed and try again.
            PrefixOutcome::BudgetHit => {
                restarts += 1;
                st.prefix_budgethit += 1;
            }
            PrefixOutcome::Done { words, blanks, remcap, budget } => {
                let tc = std::time::Instant::now();
                let tail_r = solve_one(&mut tg, &mut tgp, &words, &remcap, budget);
                let dt = tc.elapsed().as_nanos();
                st.record_tail(dt, tail_r.is_some());
                if logging {
                    call_idx += 1;
                    taillog_line(
                        support_id, call_idx, &remcap, budget, tail_r.is_some(), dt, &tail_feat,
                    );
                }
                match tail_r {
                    Some((tw, tb)) => {
                        if trace {
                            st.report(n, t, "Realized", t0.elapsed().as_nanos());
                        }
                        return Realization {
                            outcome: Outcome::Realized(finish(words, blanks, tw, tb)),
                            effort: effort(total_steps, total_backtracks, deepest_dead_end, restarts),
                        };
                    }
                    // Per-prefix UNSAT (not a support negative — B semantics): re-seed.
                    None => restarts += 1,
                }
            }
        }
    }
}

/// The greedy bag-tracking DFS over a fixed turn-visitation `order` (turn indices;
/// must be a valid topological order of the crossing graph so every turn's parents
/// are committed before it), with deterministic hardest-first value ordering. See
/// [`realise_greedy`] for the public entry and the ordering knob.
fn realise_greedy_ordered(
    topo: &Topology,
    prem: &Premiums,
    pools: &[Vec<String>],
    max_steps: usize,
    order: &[usize],
) -> Realization {
    realise_greedy_ordered_v(topo, prem, pools, max_steps, order, None, 0.0)
}

/// The result of the greedy DFS run until `prefix_len` turns are committed — the
/// engine shared by the full greedy realiser ([`realise_greedy_ordered_v`], which
/// runs it to `prefix_len == n`) and the greedy *prefix* of the hybrid realiser
/// ([`realise_hybrid`], which stops short and hands the residual to Clingo). `Done`
/// carries the partial fill (committed words/blanks by turn index) plus the
/// remaining bag and blank budget to continue the tail from.
enum PrefixOutcome {
    Done { words: Vec<String>, blanks: Vec<Vec<usize>>, remcap: [u32; 26], budget: u32 },
    Exhausted,
    BudgetHit,
}

/// Greedy bag-tracking DFS over `order[..prefix_len]` (a valid topological prefix of
/// the crossing graph), hardest-first value ordering — deterministic (`val_rng =
/// None`) or Gumbel-perturbed at temperature `temp` (`Some`). Stops the instant
/// `prefix_len` turns are committed, returning the partial state; `prefix_len == n`
/// realises the whole topology. `Exhausted` (the search completed with no feasible
/// prefix) is value-ordering independent, hence a true negative either way;
/// `BudgetHit` is the `max_steps` cutoff.
#[allow(clippy::too_many_arguments)]
fn realise_greedy_prefix(
    topo: &Topology,
    prem: &Premiums,
    pools: &[Vec<String>],
    max_steps: usize,
    order: &[usize],
    prefix_len: usize,
    mut val_rng: Option<&mut Rng>,
    temp: f64,
) -> (PrefixOutcome, Effort) {
    let n = topo.turns.len();
    let stop = prefix_len.min(n);
    let mut words: Vec<String> = vec![String::new(); n];
    let mut blanks: Vec<Vec<usize>> = vec![Vec::new(); n];
    let mut frames: Vec<GFrame> = Vec::with_capacity(stop);
    let mut remcap = bag_caps();
    let mut budget = BLANKS;
    let mut steps = 0usize;
    let mut backtracks = 0usize;
    let mut deepest_dead_end = 0usize;
    let trace = std::env::var("REALISE_TRACE").is_ok();
    let t0 = std::time::Instant::now();

    // Effort snapshot (restarts are always 0 — a single DFS has none).
    let effort = |steps, backtracks, deepest_dead_end| Effort {
        steps,
        backtracks,
        deepest_dead_end,
        restarts: 0,
        wall_ns: t0.elapsed().as_nanos(),
    };

    loop {
        if frames.len() == stop {
            return (
                PrefixOutcome::Done { words, blanks, remcap, budget },
                effort(steps, backtracks, deepest_dead_end),
            );
        }
        steps += 1;
        if steps > max_steps {
            return (PrefixOutcome::BudgetHit, effort(steps, backtracks, deepest_dead_end));
        }

        let t = order[frames.len()];
        let turn = &topo.turns[t];
        let pinned = pin_pool(turn, &words, pools);
        let ordered =
            feasible_ordered_v(turn, prem, &pinned, &remcap, budget, val_rng.as_deref_mut(), temp);

        if let Some(&cand) = ordered.first() {
            let (b, nrem, nbud) = commit_word(turn, prem, &pinned[cand], &remcap, budget);
            words[t] = pinned[cand].clone();
            blanks[t] = b;
            frames.push(GFrame {
                t,
                pinned,
                ordered,
                cursor: 0,
                remcap_before: remcap,
                budget_before: budget,
            });
            remcap = nrem;
            budget = nbud;
            continue;
        }

        deepest_dead_end = deepest_dead_end.max(turn.id);
        if trace {
            eprintln!(
                "turn {} dead-end (pinned {}, budget {}); backtracking @ step {}",
                turn.id,
                pinned.len(),
                budget,
                steps
            );
        }
        // Dead end at turn t: backtrack to the deepest frame with an untried
        // alternative, restoring the bag to before that turn each time.
        loop {
            let mut f = match frames.pop() {
                Some(f) => f,
                None => {
                    // No frame left to revise: the search is complete and no
                    // feasible prefix exists for these pools — a true negative.
                    return (PrefixOutcome::Exhausted, effort(steps, backtracks, deepest_dead_end));
                }
            };
            backtracks += 1;
            remcap = f.remcap_before;
            budget = f.budget_before;
            f.cursor += 1;
            if f.cursor < f.ordered.len() {
                let cand = f.ordered[f.cursor];
                let (b, nrem, nbud) = commit_word(&topo.turns[f.t], prem, &f.pinned[cand], &remcap, budget);
                words[f.t] = f.pinned[cand].clone();
                blanks[f.t] = b;
                remcap = nrem;
                budget = nbud;
                frames.push(f);
                break; // resume forward from the next turn
            }
            // f had no alternatives left → keep popping (f dropped).
        }
    }
}

/// As [`realise_greedy_ordered`], but with an optional value-ordering `val_rng`:
/// `None` is the deterministic hardest-first DFS; `Some` selects the Gumbel-
/// perturbed value ordering at temperature `temp` (the engine of the restart
/// realiser, [`realise_greedy_restart`]). The variable order is unchanged either
/// way, so the search is complete in both modes (`Exhausted` stays a true negative).
/// A thin wrapper over [`realise_greedy_prefix`] run to the full depth `n`.
fn realise_greedy_ordered_v(
    topo: &Topology,
    prem: &Premiums,
    pools: &[Vec<String>],
    max_steps: usize,
    order: &[usize],
    val_rng: Option<&mut Rng>,
    temp: f64,
) -> Realization {
    let n = topo.turns.len();
    let (out, effort) = realise_greedy_prefix(topo, prem, pools, max_steps, order, n, val_rng, temp);
    let outcome = match out {
        PrefixOutcome::Done { words, blanks, .. } => {
            Outcome::Realized(assemble(topo, prem, words, blanks))
        }
        PrefixOutcome::Exhausted => Outcome::Exhausted,
        PrefixOutcome::BudgetHit => Outcome::BudgetHit,
    };
    Realization { outcome, effort }
}

/// A committed turn on the dynamic DFS stack. Unlike [`GFrame`] the chosen turn
/// is decided at runtime (min live domain), and `newly_ready` records the children
/// this commit unlocked so a backtrack can re-block them and drop their cache.
struct DFrame {
    t: usize,
    /// Candidate indices into `pinned[t]`, hardest-first; `cursor` is the one in play.
    domain: Vec<usize>,
    cursor: usize,
    remcap_before: [u32; 26],
    budget_before: u32,
    newly_ready: Vec<usize>,
}

/// Per-turn overlap parents (deduped) and the children each unlocks — the crossing
/// DAG, used to maintain the ready frontier incrementally.
fn parent_child_graph(topo: &Topology) -> (Vec<usize>, Vec<Vec<usize>>) {
    let n = topo.turns.len();
    let mut remaining = vec![0usize; n];
    let mut children: Vec<Vec<usize>> = vec![Vec::new(); n];
    for (i, turn) in topo.turns.iter().enumerate() {
        let mut ps: Vec<usize> = turn.word.overlaps.iter().map(|o| o.cross_turn - 1).collect();
        ps.sort_unstable();
        ps.dedup();
        remaining[i] = ps.len();
        for p in ps {
            children[p].push(i);
        }
    }
    (remaining, children)
}

/// Commit `word` on turn `t`: write it, place its blanks, and unlock any children
/// whose last parent this is — caching each unlocked child's pinned pool (it
/// changes only when a parent (re)commits). Returns the unlocked children and the
/// new `(remcap, budget)`. Mirrors [`commit_word`]; `dyn_undo` reverses the graph
/// side-effects.
#[allow(clippy::too_many_arguments)]
fn dyn_apply(
    topo: &Topology,
    prem: &Premiums,
    pools: &[Vec<String>],
    t: usize,
    word: &str,
    remcap: &[u32; 26],
    budget: u32,
    children: &[Vec<usize>],
    remaining_parents: &mut [usize],
    words: &mut [String],
    blanks: &mut [Vec<usize>],
    pinned: &mut [Vec<String>],
    committed: &mut [bool],
) -> (Vec<usize>, [u32; 26], u32) {
    let (b, nrem, nbud) = commit_word(&topo.turns[t], prem, word, remcap, budget);
    words[t] = word.to_string();
    blanks[t] = b;
    committed[t] = true;
    let mut newly = Vec::new();
    for &c in &children[t] {
        remaining_parents[c] -= 1;
        if remaining_parents[c] == 0 {
            pinned[c] = pin_pool(&topo.turns[c], words, pools);
            newly.push(c);
        }
    }
    (newly, nrem, nbud)
}

/// Reverse the ready-frontier side-effects of a commit: re-block **every** child
/// (symmetric to `dyn_apply`, which decremented every child's parent count, not
/// only those that reached zero) and drop the pinned cache of the ones this commit
/// had unlocked. The bag is restored by the caller from the frame.
fn dyn_undo(
    children_t: &[usize],
    newly_ready: &[usize],
    t: usize,
    remaining_parents: &mut [usize],
    pinned: &mut [Vec<String>],
    committed: &mut [bool],
) {
    committed[t] = false;
    for &c in children_t {
        remaining_parents[c] += 1;
    }
    for &c in newly_ready {
        pinned[c] = Vec::new();
    }
}

/// Realise with a *forward-checking* DFS. At each node it scans the ready turns
/// (parents committed), computes each one's live domain (pin-filtered pool ∩
/// bag-feasible), and **backtracks immediately if any domain is empty** — a dead
/// end found before descending into the doomed turn. It then branches on a ready
/// turn chosen by:
///   - `min_domain` — the smallest live domain (true most-constrained-variable;
///     `REALISE_ORDER=dynamic`), or
///   - otherwise — the static fail-first key (longest word, then most overlaps;
///     `REALISE_ORDER=fc`), i.e. the exact [`fail_first_order`] sequence *plus*
///     forward-checking, so it realises a superset of plain fail-first within any
///     step budget (FC only prunes provably-dead nodes; same order, same leaves).
///
/// The pinned pool is cached when a turn becomes ready (it depends only on
/// committed parents), so per step only the cheap bag filter is recomputed. Still
/// a complete DFS — variable ordering and sound (empty-domain) pruning do not lose
/// solutions — so `Exhausted` remains a true negative. Per-step it scans the whole
/// ready frontier (~5× the per-step cost of [`realise_greedy_ordered`]); see
/// research/0008 for whether the pruning earns that back.
fn realise_greedy_fc(
    topo: &Topology,
    prem: &Premiums,
    pools: &[Vec<String>],
    max_steps: usize,
    min_domain: bool,
) -> Realization {
    let n = topo.turns.len();
    let mut words: Vec<String> = vec![String::new(); n];
    let mut blanks: Vec<Vec<usize>> = vec![Vec::new(); n];
    let mut committed = vec![false; n];
    let (mut remaining_parents, children) = parent_child_graph(topo);
    // Pinned-pool cache: populated when a turn becomes ready, cleared on backtrack.
    let mut pinned: Vec<Vec<String>> = vec![Vec::new(); n];
    for t in 0..n {
        if remaining_parents[t] == 0 {
            pinned[t] = pin_pool(&topo.turns[t], &words, pools);
        }
    }

    let mut frames: Vec<DFrame> = Vec::with_capacity(n);
    let mut remcap = bag_caps();
    let mut budget = BLANKS;
    let mut steps = 0usize;
    let mut backtracks = 0usize;
    let mut deepest_dead_end = 0usize;
    let trace = std::env::var("REALISE_TRACE").is_ok();
    let t0 = std::time::Instant::now();
    let effort = |steps, backtracks, deepest_dead_end| Effort {
        steps,
        backtracks,
        deepest_dead_end,
        restarts: 0,
        wall_ns: t0.elapsed().as_nanos(),
    };

    loop {
        if frames.len() == n {
            return Realization {
                outcome: Outcome::Realized(assemble(topo, prem, words, blanks)),
                effort: effort(steps, backtracks, deepest_dead_end),
            };
        }
        steps += 1;
        if steps > max_steps {
            return Realization {
                outcome: Outcome::BudgetHit,
                effort: effort(steps, backtracks, deepest_dead_end),
            };
        }

        // Scan the ready frontier: forward-check for an empty domain, else pick the
        // turn to branch on. `min_domain` ranks by live domain size (smaller is
        // more constrained); otherwise by the static fail-first key (longer word,
        // then more overlaps). Both tie-break on lowest index (ascending scan + a
        // strict comparison), so `fc` reproduces `fail_first_order` exactly.
        let mut best: Option<(usize, Vec<usize>)> = None;
        let mut best_rank = i64::MIN;
        let mut dead: Option<usize> = None;
        for t in 0..n {
            if committed[t] || remaining_parents[t] != 0 {
                continue;
            }
            let dom = feasible_filter(&topo.turns[t], &pinned[t], &remcap, budget);
            if dom.is_empty() {
                dead = Some(t);
                break;
            }
            // "Larger rank = pick first." For min-domain, negate the size.
            let rank = if min_domain {
                -(dom.len() as i64)
            } else {
                let w = &topo.turns[t].word;
                (w.length as i64) << 8 | w.overlaps.len() as i64
            };
            if rank > best_rank {
                best_rank = rank;
                best = Some((t, dom));
            }
        }

        if dead.is_none() {
            let (t, mut domain) = best.expect("a connected topology has a ready turn until all placed");
            sort_hardest_first(&topo.turns[t], prem, &pinned[t], &mut domain);
            let cand = domain[0];
            let word = pinned[t][cand].clone();
            let (newly, nrem, nbud) = dyn_apply(
                topo, prem, pools, t, &word, &remcap, budget, &children,
                &mut remaining_parents, &mut words, &mut blanks, &mut pinned, &mut committed,
            );
            frames.push(DFrame { t, domain, cursor: 0, remcap_before: remcap, budget_before: budget, newly_ready: newly });
            remcap = nrem;
            budget = nbud;
            continue;
        }

        let dt = dead.unwrap();
        deepest_dead_end = deepest_dead_end.max(topo.turns[dt].id);
        if trace {
            eprintln!("turn {} empty domain; backtracking @ step {}", topo.turns[dt].id, steps);
        }
        // Backtrack to the deepest frame with an untried candidate, restoring the
        // bag and re-blocking unlocked children each time.
        loop {
            let mut f = match frames.pop() {
                Some(f) => f,
                None => {
                    return Realization {
                        outcome: Outcome::Exhausted,
                        effort: effort(steps, backtracks, deepest_dead_end),
                    };
                }
            };
            backtracks += 1;
            dyn_undo(&children[f.t], &f.newly_ready, f.t, &mut remaining_parents, &mut pinned, &mut committed);
            remcap = f.remcap_before;
            budget = f.budget_before;
            f.cursor += 1;
            if f.cursor < f.domain.len() {
                let cand = f.domain[f.cursor];
                let word = pinned[f.t][cand].clone();
                let (newly, nrem, nbud) = dyn_apply(
                    topo, prem, pools, f.t, &word, &remcap, budget, &children,
                    &mut remaining_parents, &mut words, &mut blanks, &mut pinned, &mut committed,
                );
                f.newly_ready = newly;
                remcap = nrem;
                budget = nbud;
                frames.push(f);
                break;
            }
            // f exhausted → keep popping (f dropped).
        }
    }
}

#[cfg(test)]
mod tests {
    use super::fail_first_order;
    use crate::topology::{Overlap, Topology, Turn, Word};

    fn turn(id: usize, length: usize, overlaps: Vec<(usize, usize, usize)>) -> Turn {
        Turn {
            id,
            word: Word {
                direction: 'H',
                row: 0,
                col: 0,
                length,
                overlaps: overlaps
                    .into_iter()
                    .map(|(index, cross_turn, cross_index)| Overlap { index, cross_turn, cross_index })
                    .collect(),
            },
        }
    }

    /// Fail-first respects the crossing-tree dependency (a child never precedes
    /// its parent) and, among ready turns, takes the most constrained first
    /// (longest word, then most overlaps). Topology: opener T1(len7); T2(len8) and
    /// T3(len10) both cross T1; T4(len8) crosses both T1 and T2.
    #[test]
    fn fail_first_is_topological_and_most_constrained() {
        let topo = Topology {
            n: 15,
            k: 7,
            m: 4,
            turns: vec![
                turn(1, 7, vec![]),
                turn(2, 8, vec![(1, 1, 1)]),
                turn(3, 10, vec![(1, 1, 2)]),
                turn(4, 8, vec![(1, 1, 3), (8, 2, 2)]),
            ],
        };
        // Opener forced first (sole ready). Then among {T2,T3} the longer T3 (len10)
        // wins. T2 next (T4 still blocked on it). T4 last (both parents placed).
        assert_eq!(fail_first_order(&topo), vec![0, 2, 1, 3]);
    }

    /// A pure chain (each turn crosses the previous) has only one valid order, so
    /// fail-first coincides with tree/id order — it never violates dependencies.
    #[test]
    fn fail_first_on_a_chain_is_identity() {
        let topo = Topology {
            n: 15,
            k: 7,
            m: 4,
            turns: vec![
                turn(1, 7, vec![]),
                turn(2, 8, vec![(1, 1, 1)]),
                turn(3, 8, vec![(1, 2, 2)]),
                turn(4, 8, vec![(1, 3, 2)]),
            ],
        };
        assert_eq!(fail_first_order(&topo), vec![0, 1, 2, 3]);
    }
}
