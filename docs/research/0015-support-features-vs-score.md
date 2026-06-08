# 0015 — Which support features buy score? Word-multiplier coverage is the lever; cyclomatic is an artifact that only costs realizability

> **STATUS: RUN — results below.** Harvest seed 101, `15 7 14 --crossing --samples 400
> --best-score --cap 300` (4184 s, commit of `docs/research/0015/supports.json`).
> Companion analysis: `docs/research/0015.wl` (run it with the dataset as `$1`).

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

**Harvest.** 400 sampled crossing supports: **235 Realized, 165 BudgetHit, 0 Exhausted**.
All censoring is budget-hit at the 1 M-step greedy cap — no support was proven infeasible,
they just weren't fillable inside the budget. Means over the 235 realized: `upper_bound`
1600, score 1254, `lexical_tax` 346 (**21 % of the ceiling lost to the dictionary**).

**Method caveat — read first.** `--best-score` bought **zero** uplift over greedy:
`best_score − score == 0` for all 235. I instrumented `best_achievable` to find out *why*,
and it is **not** intractable grounding (my first draft wrongly invoked research/0006): the
capped `#maximize` **grounds and solves on every support** and returns the **exact same words
greedy chose** — `same_words = true`, identical blank-free objective, on every realized
support probed. The reason is the **cap, working as a pre-filter**: `capped_pools` hands clingo
only each turn's top-`cap` words *by individual turn-score* — precisely the candidates greedy
chases — and greedy's score-descending choice already attains that pool's blank-free optimum,
so the `#maximize` confirms greedy rather than improving it. A cap-ladder probe (300 → 400 →
800 → 3000) showed this is **not** candidate-starvation either: at `cap=400` clingo still
picks greedy's words (`beats_greedy = false` on every support), and by `cap≈800` the
`#maximize` goes intractable (>200 s for a *single* support — the branch-and-bound is
super-linear in pool size, per `build_program`). So enlarging the candidate set changes
neither the choice nor the score while wrecking tractability — greedy already sits at the
score-optimal *realizable* fill, and the 21 % gap to `upper_bound` is the joint crossing+bag
constraint tax the upper bound ignores, **not** greedy slack a maximizer could recover.
Consequence for the regression: the response, though labelled `best_score`, **is the greedy
score** — ~15 % low in level vs. the (unrealizable) per-turn-independent ceiling (research/0001)
but monotone in the levers, so the coefficients' *signs and relative magnitudes* stand. Sanity
check passes: `corr(upper_bound, best_score) = 0.834`. (See `reports/support358.md` for the
top realized support, 1490, rendered.)

### Trap 1 — the realizability tax falls on topology, NOT on premium coverage

Realization rate `P(realize)` by feature quartile (low→high). This is the survivorship that
a naive `score ~ feature` fit conditions away:

| feature (low→high quartile) | Q1 | Q2 | Q3 | Q4 |
|---|---:|---:|---:|---:|
| **cyclomatic** (≡ total_reuse) | 0.89 | 0.67 | 0.64 | **0.38** |
| max_degree (2 buckets) | 0.80 | — | — | 0.48 |
| tw | 0.50 | 0.51 | 0.50 | **0.69** |
| dw | 0.52 | 0.58 | 0.53 | **0.71** |
| word_mult_sum | 0.51 | 0.51 | 0.55 | **0.77** |
| double_dip | 0.43 | 0.55 | 0.60 | **0.70** |

The two clusters move in **opposite directions**. Topological density (cyclomatic / reuse /
degree) **halves** realizability from Q1→Q4; premium coverage (tw/dw/word_mult_sum/double_dip)
*rises* into the top quartile. Survivorship contrast on the means: realized supports average
cyclomatic **5.2** vs budget-hit **6.8**, but word_mult_sum **31.2** vs **29.0**. So the score
fit's selection bias is a cyclomatic problem, not a premium-coverage problem — premium-dense
supports survive at least as often as sparse ones. The two-stage picture is clean: premium
coverage buys score (below) with no realizability penalty; topological density buys a wrecked
`P(realize)` for no identifiable score gain.

### Trap 2 — cyclomatic is an exact affine artifact (research/0005 confirmed to the integer)

| | cyclomatic | total_reuse | max_degree | max_overlaps | word_len_sum |
|---|---:|---:|---:|---:|---:|
| cyclomatic | 1.00 | **1.00** | 0.54 | 0.68 | **1.00** |
| max_degree | 0.54 | 0.54 | 1.00 | 0.72 | 0.54 |

`corr(cyclomatic, total_reuse) = corr(cyclomatic, word_len_sum) = 1.000`, and exactly
`word_len_sum − cyclomatic = 111` for **all 400 records** (m=14 fixed ⇒ `word_len_sum =
cyclomatic + const`). Cyclomatic is an affine relabeling of total reuse and of total tile
count — it carries no independent information. Its coefficient is read as "the reuse/size
axis," never as "graph cycles." Only one representative (cyclomatic) is kept in the score fit.

### E[score | realized] ~ features (n = 235, R² = 0.83, adj 0.82)

Standardized coefficients (|std.coef| = comparable importance); `***` p<0.01, `*` p<0.05:

| feature | coef | p | std.coef |
|---|---:|---:|---:|
| **word_mult_sum** | +13.0 | 0.000 *** | **0.95** |
| tl | +6.7 | 0.001 *** | 0.20 |
| max_word_mult | **−4.8** | 0.002 *** | **−0.18** |
| dw | +8.3 | 0.043 * | 0.15 |
| dl | +3.2 | 0.073 | 0.10 |
| cyclomatic | +3.5 | 0.006 *** | 0.10 |
| tw | +6.3 | 0.372 | 0.12 |
| stacked_words / double_dip / reuse_on_premium / bbox_fill | — | ns | <0.1 |

**`word_mult_sum` is the lever, by an order of magnitude** (std 0.95, ~10× the next; univariate
`corr = 0.881`). The sum of per-play word multipliers explains most of the cross-support score
variance. Raw TW/DW *counts* add little once it is in the model (it already encodes them as
×3/×2); `tw` is outright insignificant. Two nuances sharpen the lever:

- **`max_word_mult` is negative** (std −0.18, p=0.002): holding the *sum* fixed, concentrating
  multiplier mass into one hero play scores **worse** than spreading it across plays. This
  refines the support128 anchor ("two TW×2 plays carrying a third of the score") — breadth of
  word-multiplier coverage beats a single big multiplier.
- **`tl` (triple-letter) is a real secondary lever** (std 0.20, p=0.001), independent of
  word_mult_sum (letter premiums aren't in it).

Cyclomatic's coefficient flips sign with conditioning — **−0.124 univariate, +0.10 in the fit** —
the classic suppression signature of a collinear artifact. It buys no score (and per trap 1
costs half your realizability).

### Secondary — premium word-multiplier coverage is ~⅔ self-eroding via lexical tax

`corr(upper_bound, lexical_tax) = 0.969`: ceiling and tax rise almost in lockstep. Regressing
the tax (R²=0.79):

| feature | coef | p |
|---|---:|---:|
| word_mult_sum | +28.4 | 0.000 |
| prem_count (tw+dw+tl+dl) | −5.5 | 0.030 |

`word_mult_sum` lifts the *ceiling* ~+41/unit but only **+13 reaches achievable score** — the
other **~+28 is lost to dictionary tax**. The lever still nets strongly positive (+13, with no
realizability cost), but it is partly self-eroding: the denser the word-multiplier coverage, the
harder the dictionary makes it to cash in. Holding word_mult_sum fixed, more premium *cells*
slightly *reduce* tax (−5.5, p=0.03) — bare letter premiums are cheaper to capture than word
multipliers.

## Conclusion

Among realizable supports, the single dominant score lever is **word-multiplier coverage
(`word_mult_sum`)** — std coef 0.95, +13 achievable points per unit — and crucially it carries
**no realizability penalty** (premium-dense supports realize as often or more, trap 1). Triple-
letter coverage is a genuine secondary lever. The suspected cyclomatic lever is a non-finding
three times over: it is an *exact* affine artifact of reuse/size (trap 2), its univariate score
correlation is *negative*, and it *halves* `P(realize)` (trap 1).

This sharpens ADR-0005's leverage thesis into a concrete support-selection directive:

> **Pick supports with broad word-multiplier coverage spread across many plays (not one hero
> multiplier), take the triple-letter cells, and AVOID topological density (reuse / cyclomatic).**
> Density inflates the ceiling, but the ceiling is mostly lexical tax and the support becomes
> unfillable.

Two honest limits. (1) These are **greedy-score** coefficients: the `#maximize` adds nothing
over greedy here, but — verified by instrumentation — because greedy already attains the
score-optimal realizable fill (clingo picks identical words), not because the optimiser fails.
So the coefficients are directionally trustworthy and ~15 % low only relative to the
*unrealizable* per-turn ceiling. (2) ~⅔ of `word_mult_sum`'s *ceiling* contribution is eaten by
lexical tax, so the achievable payoff is a third of the headline ceiling gain. Both caveats
lower the *magnitude* of the win, not its *direction*: word-multiplier coverage is the lever,
density is a trap.

### Side-finding: the capped `#maximize` is redundant, and "give it more freedom" doesn't help

This run was the first close look at the `best_achievable` maximizer (the realiser got
research/0007–0014; the optimiser did not). The result is a clean negative: over the capped
pool the `#maximize` never improves on greedy because greedy's score-descending value ordering
already lands on the blank-free optimum, and *raising* the cap to give clingo more candidates
(a) doesn't change its choice (the extra words are strictly lower-scoring) and (b) blows up
grounding by `cap≈800`. To actually beat greedy the optimiser would need a *different* objective
or pool, not a bigger one — e.g. candidates chosen for crossing-flexibility rather than
individual score, or a decomposed `#maximize` (the move that unblocked realization in
research/0013). Filed as the real lever for any future "optimise the fill" work.

## Carried forward

- **Per-play study** (needs a small Rust wiring step): wire `Profile::play_rows_json`
  into the dataset output (the per-support path uses only `features`/aggregate today), to
  regress per-play score on per-play premium coverage. Deferred until the per-support
  picture is clear.
- **`premium_coverage` / `word_premium_coverage`** ratios are precomputed on `Profile`
  (`support_row_json`) but not yet in the `harness::Record` JSON — derivable in WL from
  `tw+dw+tl+dl` and the new-tile count for now.
