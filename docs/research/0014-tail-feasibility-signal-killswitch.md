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

## Confirmed on the wide harvest — directions hold, effect sizes regress

The n=8 result was confirmed on a **150-support harvest** (t=5, seed 101, 7.5 h, 251 822 rows /
146 supports; 90 realized, 60 budget-hit → **44 usable mixed supports** with ≥2 UNSAT prefixes).
The three core directions survive; the magnitudes shrink (the n=8 sample was optimistically
extreme — textbook regression to the mean):

| feature | n=8 AUC | **n=44 AUC** | sign-consistency | binomial p (null ½) |
|---|---:|---:|---:|---:|
| entropy (balance) ↑ | 0.83 | **0.68** | 34/44 | ~3e-4 |
| power J/Q/X/Z ↓ | 0.16 | **0.31** | 35/43 | ~6e-5 |
| vowels ↓ | 0.12 | **0.30** | 33/44 | ~1e-3 |
| vowel fraction ↓ | 0.12 | **0.31** | 33/44 | ~1e-3 |
| total / blanks / exhausted | — | ≈0.5 | inconsistent | noise |

The signal is **real but modest**: the best single feature (entropy) separates the feasible
prefix from a random failing one only ~68% of the time. No univariate feature is a strong prior
alone — which is exactly the regime where a multivariate fit (combine entropy + power + vowels,
and test the raw-26-vector "bag-only" hypothesis) is worth running. Step 3 is greenlit with
realistic expectations: this is a weak prior, and whether it beats `hardest-first` is a live
empirical question for step 4, not a foregone conclusion.

Note the support population: of 146, **33 are all-SAT** (easy — realized on the first prefix, no
within-support contrast) and **56 all-UNSAT** (the budget-hit hard supports we never cracked).
The within-support analysis is blind to *cross-support* (absolute) differences — whether the
all-UNSAT supports have systematically worse bags is a separate, deployable-model question for
step 3 (an absolute P(SAT | bag, tail-shape) model, not a within-support-relative one).

## Step 3 — the multivariate fit (`realizability_predict.wl`)

A logistic feasibility model `P(SAT | features)`, evaluated honestly by **held-out-support
per-support AUC** (split by support, fit on the rest, score each unseen support by the rank of
its SAT prefix in its own UNSAT cloud), 20 random splits:

| feature set | held-out AUC (mean ± sd) |
|---|---:|
| entropy (1 feature) | 0.67 ± 0.06 |
| raw 26-bag | 0.76 ± 0.06 |
| derived-6 (bag features) | 0.79 ± 0.04 |
| derived-6 + tail-shape | 0.80 ± 0.05 |
| **raw 26-bag + tail-shape** | **0.84 ± 0.05** |

Conclusions (gaps ≈ 3 sd, real):

1. **Combining beats any single feature decisively** — 0.84 vs 0.67. The modest univariate
   signals compose into a usable prior; on an unseen support the best model ranks the feasible
   prefix above ~84% of the infeasible ones.
2. **Bag-dominant, not bag-only.** The raw 26-vector *alone* carries real signal (0.76, well
   above entropy's 0.67 — an earlier single-split run that read 0.66 was an unlucky-split
   artifact, corrected by cross-validation). But tail-shape still adds ~8 AUC points
   (0.76 → 0.84), so the deployable model should keep both.
3. **Feature engineering still slightly beats the raw bag** (0.79 vs 0.76) — the
   positive-starvation tax on a 26-dim model is real but smaller than the single split implied.
   A NN remains premature (90 positives total); a positive-rich re-harvest is the prerequisite.

Interpretable standardized logistic coefficients are dominated by the gate's two signals —
`entropy` **+1.08** (p=0.02, balance helps) and `power` J/Q/X/Z **−0.83** (p<0.001, stranded
power tiles hurt); `vowels`/`total`/`exhausted`/`blanks` are weak. (Mild rank-deficiency in the
coefficient fit — one near-collinear feature — so the table is approximate; the two dominant
terms are robust.) `vowel_frac` was dropped (collinear with `vowels`).

## Step 4 — deploying the prior does NOT beat hardest-first (the honest result)

`hardness` (Σ new-tile point values) already spends high-value tiles early, so it *subsumes*
the model's `power` term; the only thing it is blind to is the model's dominant signal, bag
**balance**. So the prior was deployed as exactly that gap: `REALISE_BALANCE_W` adds, to the
restart value ordering, a bonus of `w · entropy(projected residual bag)` — prefer prefix words
that leave a more balanced residual (`w=0` recovers hardest-first bit-for-bit). A/B over 48
supports (same set under `--seed 101`, paired), weights {0, 5, 10}:

| metric | w=0 | w=5 | w=10 (n=36) |
|---|---|---|---|
| realization rate | 29/48 (60.4%) | 32/48 (66.7%) | 23/36 (63.9%) |
| McNemar vs w=0 (flips) | — | b=2, c=5, **p=0.45** | b=2, c=3, p=1.0 |
| median restarts-to-SAT (common supports) | 6 | **9** | 11.5 |

Both readings are negative. (1) The +3/48 rate gain is **not significant** (McNemar p=0.45: 5
supports flipped budget-hit→realized but 2 flipped back). (2) Worse, on the supports both arms
solve, the prior takes **more** restarts to the first SAT (median 6→9, 5→11.5), i.e. it *slows*
the search it doesn't crack. An 8-support smoke (4/8→6/8, "30% faster") had suggested a win — it
was small-sample luck; the conversions were budget-hit supports, not faster solving.

**A 0.84 offline AUC did not translate to a deployment win** — the covariate-shift caveat
materialized, via two mechanisms: (a) the model scored the *final* residual, but greedy commits
*per turn*, so greedily maximizing each turn's projected entropy is a **myopic proxy** that can
spend tiles wrong for what the tail needs; (b) `hardest-first` is already good, and a balance
bias at these weights **perturbs its ordering** and slows the easy supports while only marginally
helping the hard ones. Conclusion: **`hardest-first` already captures the deployable signal**;
the within-support feasibility signal is real offline but does not beat the hand heuristic when
deployed naively as a per-turn value-ordering prior. (`REALISE_BALANCE_W` kept as a tested,
default-off knob; `docs/research/ab_balance.wl` is the paired analysis.)

This is the ADR-0005 characterise-and-predict program's honest endpoint for this lever: the prize
was always the **findings** (which bag-state features predict tail feasibility, quantified), and
those stand regardless. A non-myopic deployment (score the *committed-so-far* trajectory toward a
balanced final residual, or a fine low-weight sweep w∈{1,2,3}) *might* net positive, but the
burden of proof is unmet and the per-turn-proxy gap looks structural, not a tuning miss.

## Carried forward

- **Positive-rich re-harvest** (prerequisite for a NN / raw-bag model): a `realise_hybrid`
  harvest mode that does *not* stop at the first tail-SAT but collects K feasible prefixes per
  support, turning ~90 positives into ~90·K and unblocking high-dim models.
- The pooled-correlation false-null is a reusable lesson: under extreme class imbalance from
  first-SAT-returns, use a per-support rank/AUC or matched-z estimator, never pooled Pearson.
