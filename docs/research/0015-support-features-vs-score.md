# 0015 — Which support features buy score? (premium coverage & cyclomatic vs realised score)

> **STATUS: PLAN / SCAFFOLD — not yet run.** This document states the question, the
> method, and the two confounds that must be controlled *before* any coefficient is
> believed. A fresh session fills in the Results / Conclusion sections from a real
> harvest. Companion analysis: `docs/research/0015.wl`.

## The question

The project's leverage thesis (ADR-0005): the way to break the score ceiling is to
pick **good supports**, not to optimise word placement within a fixed one. This study
asks the first quantitative version of that: **among supports we can realise, which
geometric features predict a high realised score?** Candidate levers — premium
coverage (TW/DW/TL/DL hits, stacked word-multipliers, double-dips) and the
crossing-graph cyclomatic number.

Concrete anchor: seed-101 #128 (`reports/support128.md`) realised **1478** against a
**1952** ceiling — a ~474 lexical tax — with two TW×2 plays (ZOOPHORI 284, DRIVEWAY
248) carrying a third of the total. The hypothesis is that TW-coverage and word-mult
stacking are the dominant score levers; cyclomatic is a suspected *cost*, not a benefit.

## Method

Per-support regression of realised score on the `Profile` features (ADR-0006). The
dataset already carries everything needed — `features` (incl. `cyclomatic`, `tw/dw/tl/dl`,
`word_mult_sum`, `max_word_mult`, `stacked_words`, `double_dip`, `reuse_on_premium`),
`upper_bound`, `label`, `score`, `best_score`, `lexical_tax`, and the substrate.

### Harvest (no new Rust required for the per-support study)

```
cargo run --release -- 15 7 14 --crossing --samples 400 --seed 101 \
    --dataset docs/research/0015/supports.json --best-score --cap 300
```

- `--best-score` toggles the capped-clingo `#maximize` refinement (`best_score`, the
  achievable target — the preferred regression response over greedy `score`, which runs
  ~15% low). It is slow at m=14 (research/0006); budget for hours, or drop it for a fast
  first pass on greedy `score`.
- A 400-sample crossing harvest will be dominated by `Exhausted`/`BudgetHit` at m=14
  (research/0012–0014 realization rates). That censoring is the point — see trap 1.

### Responses
- **Primary:** `best_score` (achievable target). Fallback: greedy `score`.
- **Secondary:** `lexical_tax` (= `upper_bound − score`) — does premium density *cost*
  more dictionary tax, eroding its own ceiling gain?

## Two confounds that MUST be controlled before trusting any coefficient

**Trap 1 — selection bias (survivorship).** We can only regress score over *realized*
supports, but realizability is itself correlated with the features under study
(CONTEXT.md: "dense, high-premium supports are the least likely to admit a valid
crossword filling"; realization rate craters at high cyclomatic, research/0012–0014). A
naive `score ~ cyclomatic` fit is conditioned on survival and will *understate* the cost
of density. **Mitigation:** report the **realization rate per feature bucket** (use the
`label` field — Realized vs Exhausted/BudgetHit) alongside the score fit, and frame the
result as a two-stage `P(realize) · E[score | realize]`, not a single regression.

**Trap 2 — the cyclomatic artifact (collinearity).** research/0005 already burned us:
"the clean family is rank-17, cyclomatic is an artifact." Before reading any
cyclomatic→score coefficient as real, **check it isn't collinear** with `total_reuse`,
`max_degree`, `word_count`, `word_len_sum`. Report the feature correlation matrix and a
variance-decomposition / rank check.

## Results

_TODO (fresh session): fill from the harvest. Lead with the per-bucket realization rate
table (trap 1), the feature collinearity matrix (trap 2), THEN the score regression with
honest CIs. Negative results are the prize — if premium coverage doesn't net positive
once realizability cost is netted out, that is the finding._

## Conclusion

_TODO._

## Carried forward

- **Per-play study** (needs a small Rust wiring step): wire `Profile::play_rows_json`
  into the dataset output (the per-support path uses only `features`/aggregate today), to
  regress per-play score on per-play premium coverage. Deferred until the per-support
  picture is clear.
- **`premium_coverage` / `word_premium_coverage`** ratios are precomputed on `Profile`
  (`support_row_json`) but not yet in the `harness::Record` JSON — derivable in WL from
  `tw+dw+tl+dl` and the new-tile count for now.
