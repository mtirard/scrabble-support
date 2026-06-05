//! Calibrate the greedy oracle's bias (ADR-0005 Decision 3). Both dataset labels
//! come from [`realise_greedy`], which is hardest-first (spends scarce letters for
//! *feasibility*, the opposite of score-maximising) and budget-bounded. Before we
//! trust feature-importance fit against its output we must *measure* how far it
//! strays from an exact oracle, and report the numbers rather than fear the bias.
//!
//! Two quantities, two exact oracles — both clingo, because uncapped `#maximize`
//! over full CSW21 pools does not ground (ADR-0003):
//!
//! - **false-UNSAT rate** — greedy declares a support unrealizable (`Exhausted`,
//!   a *complete* search) yet a fill exists. The honest check is uncapped clingo
//!   *feasibility* over the full pools (first model; no branch-and-bound, so it
//!   grounds where `#maximize` will not). Capping here could fabricate an
//!   infeasibility, so this path never caps.
//! - **score gap-to-optimal** — how far greedy's achieved score sits below the
//!   maximum. The optimum comes from a *capped* `#maximize` (each turn's top-`cap`
//!   words by isolated score). Capping makes it tractable; to keep the reported
//!   optimum an honest *upper* bound on greedy, greedy's own chosen words are
//!   unioned into the capped pool (else a turn greedy filled with a low-ranked
//!   word would yield an "optimum" below greedy itself — observed at cap 300).
//!
//! The exact oracle is expensive (~7 s/instance feasibility), so it runs only when
//! it can change the verdict: on `Realized` we already know feasibility and only
//! solve the capped optimum; on `Exhausted` we run the feasibility check; on
//! `BudgetHit` (censored) we skip unless `resolve_budget_hit` is set.

use crate::fill::turn_score;
use crate::premium::Premiums;
use crate::solve::{realise, realise_greedy, solve, Fill, Outcome};
use crate::topology::Topology;

/// Greedy's verdict for one support, stripped of the [`crate::solve::Fill`].
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Greedy {
    /// Realised, carrying the achieved score.
    Realized(u32),
    /// Complete search found no fill (true negative).
    Exhausted,
    /// `max_steps` cutoff before the search finished (censored).
    BudgetHit,
}

/// What the exact clingo oracle established for one support.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Exact {
    /// A fill provably exists. `optimum` is the capped `#maximize` ceiling when the
    /// optimum was solved (greedy `Realized`), or `None` for a feasibility-only
    /// check (greedy `Exhausted`/`BudgetHit`).
    ///
    /// The ceiling is clingo's *blank-free* objective value — the sum of its
    /// chosen words' blank-free turn scores — **not** the post-blank `Fill::score`.
    /// Clingo's `#maximize` optimises the blank-free score (blanks change only
    /// feasibility in the encoding); rescoring the winner with blanks can fall
    /// *below* greedy's true score (blanks only ever subtract). The blank-free
    /// objective, by contrast, is ≥ the true optimum and ≥ greedy's true score
    /// (greedy's own fill is in the pool), so it is an honest upper bound and the
    /// gap below is guaranteed ≥ 0.
    Feasible { optimum: Option<u32> },
    /// A complete clingo search proved no fill exists for these pools.
    Infeasible,
    /// The exact oracle was not run for this instance.
    Skipped,
}

/// Greedy's verdict beside the exact oracle's, for one support.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Comparison {
    pub greedy: Greedy,
    pub exact: Exact,
}

impl Comparison {
    /// Greedy's *complete* search found nothing, yet a fill provably exists — it
    /// wrongly labelled the support unrealizable. (`BudgetHit` is censored, never
    /// a false-UNSAT.)
    pub fn false_unsat(&self) -> bool {
        matches!(self.greedy, Greedy::Exhausted) && matches!(self.exact, Exact::Feasible { .. })
    }

    /// Ceiling − achieved, when both are known. The arithmetic is signed `i64` and
    /// never clamps; construction guarantees it ≥ 0 (the ceiling is greedy's own
    /// blank-free upper bound — see [`Exact::Feasible`]). A negative value would
    /// therefore signal a bug (greedy's fill not unioned into the capped pool), not
    /// a real surplus.
    pub fn score_gap(&self) -> Option<i64> {
        match (self.greedy, self.exact) {
            (Greedy::Realized(g), Exact::Feasible { optimum: Some(o) }) => Some(o as i64 - g as i64),
            _ => None,
        }
    }
}

/// Knobs for one calibration run.
#[derive(Clone, Copy, Debug)]
pub struct CalOpts {
    /// Greedy's per-instance step budget.
    pub max_steps: usize,
    /// Top-N pool cap for the optimum `#maximize` (0 = uncapped — only sane on
    /// tiny pools; full CSW21 will not ground).
    pub cap: usize,
    /// Also run the (expensive) feasibility check on `BudgetHit` instances to
    /// resolve the censoring into a known Feasible/Infeasible.
    pub resolve_budget_hit: bool,
}

impl Default for CalOpts {
    fn default() -> Self {
        CalOpts { max_steps: 1_000_000, cap: 300, resolve_budget_hit: false }
    }
}

/// Cap each turn's pool to its `cap` highest-scoring words (by isolated turn
/// score), then union in `keep` (greedy's chosen word per turn) so the capped
/// optimum can never undercut greedy's own fill. `cap == 0` keeps the full pool.
fn capped_pools(
    topo: &Topology,
    prem: &Premiums,
    full: &[Vec<String>],
    cap: usize,
    keep: &[String],
) -> Vec<Vec<String>> {
    topo.turns
        .iter()
        .enumerate()
        .map(|(i, turn)| {
            let mut pool = full[i].clone();
            if cap > 0 && pool.len() > cap {
                pool.sort_by_key(|w| std::cmp::Reverse(turn_score(prem, turn, w, &[])));
                pool.truncate(cap);
                if !pool.contains(&keep[i]) {
                    pool.push(keep[i].clone());
                }
            }
            pool
        })
        .collect()
}

/// The best *true* (post-blank) score among greedy's fill and a capped-clingo
/// `#maximize` fill, with greedy's words unioned into the capped pool. This is the
/// harness's **achievable target** (ADR-0005, `0003`): a multiplier-aware score
/// that removes greedy's ~15% feasibility-first bias.
///
/// Clingo optimises the *blank-free* score, so its winning fill can rescore
/// *below* greedy once blanks subtract (see [`Exact::Feasible`]); we therefore
/// clamp from below by greedy. Both fills are valid realisations, so their max is
/// a genuinely achievable score — never an optimistic upper bound.
pub fn best_achievable(
    topo: &Topology,
    prem: &Premiums,
    full_pools: &[Vec<String>],
    greedy_words: &[String],
    greedy_score: u32,
    cap: usize,
) -> u32 {
    let pools = capped_pools(topo, prem, full_pools, cap, greedy_words);
    let clingo = solve(topo, prem, &pools).map_or(0, |f| f.score);
    greedy_score.max(clingo)
}

/// As [`best_achievable`] but returns the winning *fill* (greedy's feasibility
/// witness vs the capped-clingo `#maximize` refinement) rather than just its score
/// — so a concrete optimised board can be rendered. Clamps to greedy from below for
/// the same blank-rescore reason, so the returned fill is always a valid realisation.
pub fn best_achievable_fill(
    topo: &Topology,
    prem: &Premiums,
    full_pools: &[Vec<String>],
    greedy: &Fill,
    cap: usize,
) -> Fill {
    let pools = capped_pools(topo, prem, full_pools, cap, &greedy.words);
    match solve(topo, prem, &pools) {
        Some(f) if f.score > greedy.score => f,
        _ => greedy.clone(),
    }
}

/// The blank-free score of a fill (`words` in turn order) — the value clingo's
/// `#maximize` actually optimises, and an upper bound on the true (post-blank)
/// score.
fn blank_free_score(topo: &Topology, prem: &Premiums, words: &[String]) -> u32 {
    topo.turns
        .iter()
        .zip(words)
        .map(|(turn, w)| turn_score(prem, turn, w, &[]))
        .sum()
}

/// Run an uncapped clingo *feasibility* check over the full pools (whole topology
/// in one batch, no `#maximize`): `true` iff a fill exists. This is the honest
/// "does a fill exist" oracle — it grounds where `#maximize` will not.
fn feasible(topo: &Topology, prem: &Premiums, full: &[Vec<String>]) -> bool {
    let n = topo.turns.len().max(1);
    realise(topo, prem, full, n, 0, 0, false).is_some()
}

/// Calibrate the greedy oracle on one support against the exact clingo oracle.
pub fn calibrate_one(
    topo: &Topology,
    prem: &Premiums,
    full_pools: &[Vec<String>],
    opts: &CalOpts,
) -> Comparison {
    let g = realise_greedy(topo, prem, full_pools, opts.max_steps);
    match &g.outcome {
        Outcome::Realized(fill) => {
            // Greedy proved feasibility; only the optimum remains. Solve the capped
            // `#maximize` (greedy's words unioned in) for an honest upper bound.
            let pools = capped_pools(topo, prem, full_pools, opts.cap, &fill.words);
            // Clingo maximises the blank-free score; read that objective value (not
            // the post-blank Fill::score) so the ceiling is a genuine upper bound.
            let optimum = solve(topo, prem, &pools).map(|f| blank_free_score(topo, prem, &f.words));
            Comparison { greedy: Greedy::Realized(fill.score), exact: Exact::Feasible { optimum } }
        }
        Outcome::Exhausted => {
            let exact = if feasible(topo, prem, full_pools) {
                Exact::Feasible { optimum: None }
            } else {
                Exact::Infeasible
            };
            Comparison { greedy: Greedy::Exhausted, exact }
        }
        Outcome::BudgetHit => {
            let exact = if opts.resolve_budget_hit {
                if feasible(topo, prem, full_pools) {
                    Exact::Feasible { optimum: None }
                } else {
                    Exact::Infeasible
                }
            } else {
                Exact::Skipped
            };
            Comparison { greedy: Greedy::BudgetHit, exact }
        }
    }
}

/// An aggregate calibration over many supports.
pub struct Report {
    pub comparisons: Vec<Comparison>,
}

impl Report {
    /// Fraction of greedy `Exhausted` verdicts that were actually feasible, over
    /// the cases where the exact oracle *ran* (Skipped exhausted cases drop out).
    /// `None` when no exhausted case was resolved.
    pub fn false_unsat_rate(&self) -> Option<f64> {
        let resolved = self
            .comparisons
            .iter()
            .filter(|c| matches!(c.greedy, Greedy::Exhausted) && c.exact != Exact::Skipped);
        let total = resolved.clone().count();
        if total == 0 {
            return None;
        }
        let wrong = resolved.filter(|c| c.false_unsat()).count();
        Some(wrong as f64 / total as f64)
    }

    /// The (signed) score gaps over instances where both greedy and the optimum
    /// are known, in comparison order.
    pub fn score_gaps(&self) -> Vec<i64> {
        self.comparisons.iter().filter_map(Comparison::score_gap).collect()
    }

    pub fn mean_gap(&self) -> Option<f64> {
        let g = self.score_gaps();
        if g.is_empty() {
            return None;
        }
        Some(g.iter().sum::<i64>() as f64 / g.len() as f64)
    }

    pub fn max_gap(&self) -> Option<i64> {
        self.score_gaps().into_iter().max()
    }
}
