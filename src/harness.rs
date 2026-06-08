//! Data harness (ADR-0005 task 3): sample the clean crossing family → convert to
//! a topology → realise → log one record per support carrying the **features**,
//! the solver-independent **upper bound**, the honest **label** + achieved score +
//! **lexical tax**, the effort **covariates**, and — crucially — the **raw
//! substrate** (the 15×15 occupancy bitmap, the crossing-graph edge list, the
//! per-word geometry, and the per-word raw pool sizes). The exotic features
//! (graph spectrum, persistent homology, fractal dimension, loopy-BP count) are
//! computed in WL *from this substrate* (ADR-0005 decision 6), so it is emitted
//! from the start rather than reconstructed later.
//!
//! Output is a JSON array (WL `Import[…,"JSON"]`-ready); the serialiser is
//! hand-rolled to keep the crate dependency-free, like `topology::to_json`.

use crate::calibrate::best_achievable;
use crate::fill::word_cells;
use crate::params::Params;
use crate::premium::Premiums;
use crate::sample::{sample, Bias, Family, Played};
use crate::profile::Profile;
use crate::score::Features;
use crate::solve::{realise_greedy, Effort, Outcome};
use crate::topology::Topology;
use crate::words::WordList;

/// One support's full logged row.
pub struct Record {
    pub seed: u64,
    pub index: usize,
    pub topo: Topology,
    pub features: Features,
    pub upper_bound: u32,
    /// "Realized" | "Exhausted" | "BudgetHit".
    pub label: &'static str,
    /// Greedy's achieved score (Realized only) — feasibility-first, ~15% low.
    pub score: Option<u32>,
    /// The multiplier-aware **achievable target** (Realized only): the best true
    /// post-blank score among greedy and a capped-clingo `#maximize` fill. Always
    /// ≥ `score`. This is the primary regression target (ADR-0005, `0003`).
    pub best_score: Option<u32>,
    pub effort: Effort,
    /// |CSW21 words| of each turn's length, in turn order (the static, solver-
    /// independent dictionary-aware bottleneck signal — ADR-0005 Appendix A.F).
    pub raw_pool_sizes: Vec<usize>,
}

fn jarr<T, F: Fn(&T) -> String>(items: &[T], f: F) -> String {
    let parts: Vec<String> = items.iter().map(f).collect();
    format!("[{}]", parts.join(", "))
}

/// The n×n occupancy bitmap as a JSON matrix of 0/1 (row-major).
fn bitmap_json(topo: &Topology) -> String {
    let mut occ = vec![vec![0u8; topo.n]; topo.n];
    for t in &topo.turns {
        for (r, c) in word_cells(&t.word) {
            occ[r][c] = 1;
        }
    }
    jarr(&occ, |row| jarr(row, |b| b.to_string()))
}

/// The crossing-graph edge list `[turn, pos, cross_turn, cross_pos]` (one per
/// overlap), the substrate for graph-spectral / cyclomatic features in WL.
fn edges_json(topo: &Topology) -> String {
    let mut edges: Vec<[usize; 4]> = Vec::new();
    for t in &topo.turns {
        for o in &t.word.overlaps {
            edges.push([t.id, o.index, o.cross_turn, o.cross_index]);
        }
    }
    jarr(&edges, |e| format!("[{}, {}, {}, {}]", e[0], e[1], e[2], e[3]))
}

/// Per-turn word geometry + overlaps (letters still unknown).
fn words_json(topo: &Topology) -> String {
    jarr(&topo.turns, |t| {
        let w = &t.word;
        let overlaps = jarr(&w.overlaps, |o| {
            format!(
                "{{\"index\": {}, \"cross_turn\": {}, \"cross_index\": {}}}",
                o.index, o.cross_turn, o.cross_index
            )
        });
        format!(
            "{{\"id\": {}, \"direction\": \"{}\", \"row\": {}, \"col\": {}, \"length\": {}, \"overlaps\": {}}}",
            t.id, w.direction, w.row, w.col, w.length, overlaps
        )
    })
}

fn features_json(f: &Features) -> String {
    format!(
        "{{\"tw\": {}, \"dw\": {}, \"tl\": {}, \"dl\": {}, \
         \"word_mult_sum\": {}, \"max_word_mult\": {}, \"stacked_words\": {}, \"double_dip\": {}, \
         \"total_reuse\": {}, \"max_overlaps_per_word\": {}, \"reuse_on_premium\": {}, \
         \"word_count\": {}, \"word_len_sum\": {}, \"longest_word\": {}, \"words_over_kp1\": {}, \
         \"cyclomatic\": {}, \"max_degree\": {}, \
         \"bbox_fill\": {:.6}, \"centroid_offset\": {:.6}, \"symmetry_residual\": {}}}",
        f.tw, f.dw, f.tl, f.dl,
        f.word_mult_sum, f.max_word_mult, f.stacked_words, f.double_dip,
        f.total_reuse, f.max_overlaps_per_word, f.reuse_on_premium,
        f.word_count, f.word_len_sum, f.longest_word, f.words_over_kp1,
        f.cyclomatic, f.max_degree,
        f.bbox_fill, f.centroid_offset, f.symmetry_residual,
    )
}

impl Record {
    /// The lexical tax = upper_bound − achieved score (Realized only) — the
    /// dictionary's distance below the ceiling, ADR-0005's quantity of interest.
    pub fn lexical_tax(&self) -> Option<u32> {
        self.score.map(|s| self.upper_bound.saturating_sub(s))
    }

    pub fn to_json(&self) -> String {
        let e = &self.effort;
        let score = self.score.map_or("null".to_string(), |s| s.to_string());
        let best = self.best_score.map_or("null".to_string(), |s| s.to_string());
        let tax = self.lexical_tax().map_or("null".to_string(), |t| t.to_string());
        format!(
            "{{\n  \"seed\": {}, \"index\": {}, \
             \"params\": {{\"n\": {}, \"k\": {}, \"m\": {}}},\n  \
             \"features\": {},\n  \
             \"upper_bound\": {}, \"label\": \"{}\", \"score\": {}, \"best_score\": {}, \"lexical_tax\": {},\n  \
             \"effort\": {{\"steps\": {}, \"backtracks\": {}, \"deepest_dead_end\": {}, \"restarts\": {}, \"wall_ns\": {}}},\n  \
             \"substrate\": {{\n    \
             \"raw_pool_sizes\": {},\n    \
             \"edges\": {},\n    \
             \"words\": {},\n    \
             \"bitmap\": {}\n  }}\n}}",
            self.seed, self.index,
            self.topo.n, self.topo.k, self.topo.m,
            features_json(&self.features),
            self.upper_bound, self.label, score, best, tax,
            e.steps, e.backtracks, e.deepest_dead_end, e.restarts, e.wall_ns,
            jarr(&self.raw_pool_sizes, |s| s.to_string()),
            edges_json(&self.topo),
            words_json(&self.topo),
            bitmap_json(&self.topo),
        )
    }
}

/// Build one record for a sampled support against the loaded dictionary. `cap`
/// bounds each turn's pool for the capped-clingo `#maximize` that produces
/// `best_score` (the achievable target); see [`calibrate::best_achievable`].
#[allow(clippy::too_many_arguments)]
pub fn record_for(
    seed: u64,
    index: usize,
    p: &Params,
    prem: &Premiums,
    played: &Played,
    words: &WordList,
    max_steps: usize,
    cap: usize,
    optimise: bool,
) -> Record {
    let topo = Topology::from_played(p, played);
    // One traversal feeds both the aggregate and the ceiling (ADR-0006).
    let prof = Profile::of(prem, &topo);
    let (f, ub) = (prof.features, prof.upper_bound);

    let pools: Vec<Vec<String>> = topo
        .turns
        .iter()
        .map(|t| words.of_len(t.word.length).to_vec())
        .collect();
    let raw_pool_sizes: Vec<usize> = pools.iter().map(Vec::len).collect();

    let r = realise_greedy(&topo, prem, &pools, max_steps);
    // `best_score` (the capped-clingo refinement of greedy's fill) only applies on
    // Realized, and only when `optimise` is set — the `#maximize` is intractable in
    // the bag-saturated high-m regime (research/0006), so it is opt-in. On
    // Exhausted / BudgetHit there is no fill to refine — null (censored targets,
    // modelled by label not score).
    let (label, score, best_score) = match &r.outcome {
        Outcome::Realized(fill) => {
            let best = optimise
                .then(|| best_achievable(&topo, prem, &pools, &fill.words, fill.score, cap));
            ("Realized", Some(fill.score), best)
        }
        Outcome::Exhausted => ("Exhausted", None, None),
        Outcome::BudgetHit => ("BudgetHit", None, None),
    };

    Record {
        seed,
        index,
        topo,
        features: f,
        upper_bound: ub,
        label,
        score,
        best_score,
        effort: r.effort,
        raw_pool_sizes,
    }
}

/// Sample the (convertible) family and log a record per distinct support.
#[allow(clippy::too_many_arguments)]
pub fn run(
    p: &Params,
    n_samples: usize,
    seed: u64,
    max_attempts: u64,
    bias: Bias,
    family: Family,
    max_steps: usize,
    cap: usize,
    optimise: bool,
    words: &WordList,
) -> Vec<Record> {
    assert!(family != Family::Geometric, "the harness needs a convertible family");
    let prem = Premiums::for_board(p.n);
    let report = sample(p, n_samples, seed, max_attempts, bias, family);
    report
        .supports
        .iter()
        .enumerate()
        .map(|(i, pl)| record_for(seed, i, p, &prem, pl, words, max_steps, cap, optimise))
        .collect()
}

/// The dataset as a single JSON array of records.
pub fn dataset_json(records: &[Record]) -> String {
    let body: Vec<String> = records.iter().map(Record::to_json).collect();
    format!("[\n{}\n]\n", body.join(",\n"))
}
