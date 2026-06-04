# The residual bag a prefix leaves *does* predict tail feasibility — a within-support signal exists, and the naive estimator would have missed it

`0013` closed the clingo tail: ground-once + the pin-rewrite make the per-call solve ~constant
(~40 ms), and the cover's ~7 s one-time grounding is the irreducible floor. That unblocked the
deferred work — a **data-driven greedy heuristic**. The thesis (handoff): the hybrid realiser's
`hardest-first` value ordering is geometric and bag-blind; a *learned tail-feasibility prior*
could steer the prefix toward draws that leave a fillable tail and lift the realization rate.

Before fitting anything, this session ran the **kill-switch** the plan demanded: a learned prior
can only help if, **within a single support**, the residual bag that admits a tail completion
differs systematically from the bags that do not. If feasibility is invariant to the cheap
bag-state features greedy can act on, no heuristic helps — stop. The answer: **the signal is
real**, and the obvious way to measure it gives a false negative.

## Method — the restart churn *is* the labelled dataset

The hybrid loop (`realise_hybrid`, `src/solve.rs`) re-seeds the prefix on every tail-UNSAT, so a
single hard support emits hundreds–thousands of (committed-prefix → tail-SAT/UNSAT) pairs for
free. New hook **`REALISE_TAILLOG=<path>`** logs one JSONL row per `solve_one` call: a stable
per-support id (one `realise_hybrid` call = one support, so a support's restarts join), the call
index, the **residual bag handed to the tail** (`rem[26]`), the blank budget, the SAT verdict, the
clingo wall, and the constant per-support tail-DOF features (`tail_lens`/`pins`/`internal`/`cyclo`).
Pure env-gated side-effect — verdict-identity holds (19/19 `tests/solve.rs`, incl. the
`ground_once`/`tail_prop` guards). Logged at the **per-completed-prefix** point, not per greedy
commitment: that is the free signal, and `remcap` there is exactly the bag clingo must fill.

Harvest (the documented t=5-tail / t=6-restart operating point, 24 supports, seed 101, 1314 s):
**17 668 rows / 22 supports** (2 supports never committed a prefix → no tail call → no rows). Of
the 22: **10 mixed** (UNSAT churn + a winning SAT prefix), 8 all-UNSAT (budget-hit), 4 all-SAT.
Only the mixed supports carry within-support contrast, and only those with ≥2 UNSAT prefixes give
a usable distribution — **n = 8** usable supports.

Cheap residual-bag features tested: total tiles, Shannon entropy (bag balance), power-tile count
(J/Q/X/Z), vowel count, vowel fraction, # exhausted letters, blanks remaining.

## The estimator matters — pooled correlation gives a false null

| | pooled point-biserial corr | within-support AUC | per-support mean z | sign |
|---|---:|---:|---:|---:|
| vowels stranded | −0.020 | **0.12** | **−1.63** | 0/8 |
| vowel fraction | −0.020 | **0.12** | **−1.60** | 0/8 |
| power tiles J/Q/X/Z | −0.021 | **0.16** | **−1.42** | 0/8 |
| bag entropy (balance) | +0.011 | **0.83** | **+0.94** | 8/8 |
| # exhausted letters | −0.009 | 0.28 | −0.77 | 1/8 |
| total tiles | −0.008 | 0.44 | +0.12 | 4/8 |
| blanks remaining | +0.008 | 0.56 | −0.12 | 1/8 |

**The pooled within-support point-biserial correlation reads ~0 on every feature and would have
tripped the kill-switch — falsely.** It is the wrong estimator: the hybrid returns on the first
SAT, so each support is ~1000 UNSAT : 1 SAT, and Pearson *r* is mechanically diluted to zero no
matter how extreme the single SAT point sits. The correct question is per-support: **is the lone
SAT prefix systematically extreme within its own support's UNSAT cloud?**

- **AUC** = the SAT prefix's percentile in the support's UNSAT distribution (0.5 = no signal).
- **z** = `(SAT_feature − mean(UNSAT)) / sd(UNSAT)`; **sign** = how many of the 8 supports agree.

Both agree, sharply. The **winning** (tail-SAT) prefix, relative to the same support's failing
prefixes, leaves a residual bag that is **more balanced** (entropy at the 83rd percentile, 8/8)
with **fewer stranded vowels** (12th pct, 0/8) and **fewer stranded power tiles** (16th pct,
0/8). 8/8 sign consistency is *p* ≈ 0.008 under a coin-flip null. `total` and `blanks` are noise
(AUC ≈ 0.5) — their residual is near-constant within a support, so they carry no within-support
information.

## Why this is mechanistically right, and why it's a usable lever

A lone Q, or a vowel glut, or a stranded high-value tile is exactly what makes the **coupled
endgame** UNSAT — those tiles can't be woven into the tail's mutually-crossing words. The prefix
draws that *absorb* the awkward tiles and hand the tail a balanced remainder are the ones that
complete. Crucially this is **orthogonal to `hardest-first`**, which orders turns by geometry
(length, overlap count) and is blind to residual-bag composition. So "prefer prefix draws that
leave a balanced, power-tile-light residual" is a genuinely new value-ordering prior, not a
re-derivation of the existing heuristic.

## Status and the honest limit

Kill-switch **passed**: a within-support tail-feasibility signal exists in cheap bag-state
features. But **n = 8** usable supports is thin — 8/8 is suggestive, not conclusive. Before
fitting the step-3 logistic prior and A/B-ing it against `hardest-first`, the four directions
(entropy ↑, vowels ↓, vowel-fraction ↓, power ↓) must be **confirmed on a wider support
harvest** (breadth over depth: the per-support data is already abundant; what's scarce is
supports). The analysis is `docs/research/realizability_signal.wl`; re-run it on the wider
harvest before any model is fit.

## Carried forward

- **Wide harvest pending:** ~150 supports (sweep seeds; t=5 for cost) appended to one
  `REALISE_TAILLOG` JSONL, then re-run the gate on ~90+ mixed supports to confirm direction.
- The pooled-correlation false-null is a reusable lesson: under extreme class imbalance from
  first-SAT-returns, use a per-support rank/AUC or matched-z estimator, never pooled Pearson.
- Step 3 (interpretable SAT classifier → ordering prior) and step 4 (A/B vs `hardest-first`)
  remain, gated on the wide-harvest confirmation.
