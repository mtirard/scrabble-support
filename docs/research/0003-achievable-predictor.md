# Predicting achievable score — the outer-loop oracle

A course correction from `0002`. The **lexical tax** (= analytic ceiling −
achievable) is a poor primary target: the ceiling is a near-closed-form of the
premium features (R²=0.996, `0002`), so the tax just re-encodes premium arithmetic
*minus* achievable, while inheriting both the ceiling's optimism and greedy's bias.
The quantity the outer loop actually needs is **achievable score** — predict that
directly from cheap, dictionary-free geometry, and use the predictor to rank
candidate supports without realizing them. Same 159-record realizing dataset;
reproducible in `achievable.wl`.

Target here is **greedy's** achievable score (the planned upgrade is the clingo-
maxed score — see Caveats). Inputs are the 20 geometric `score::features` + `m` +
the analytic `upper_bound` (all dictionary-free, hence legal outer-loop inputs).

## The predictor works

A plain linear model gives **out-of-sample R² = 0.981** (8× 70/30 splits, sd
0.005). Cheap geometry predicts achievable score almost completely — the outer
loop can score a support for free.

Most of that is scale: `m` + `word_len_sum` alone explain R²=0.90 ("bigger scores
more"; residual sd 45 of a score sd of 141). The useful content is the **within-
size steering signal** — what raises score *beyond* what size buys (correlation of
each feature with the size-residual):

| feature | corr w/ size-residual |
|---|---|
| **max_word_mult** | **+0.76** |
| stacked_words | +0.60 |
| tw (triple-word) | +0.57 |
| word_mult_sum | +0.53 |
| dw | +0.39 |
| tl (triple-letter) | −0.29 |
| double_dip | +0.22 |
| cyclomatic | −0.13 (full standardised fit, p=0.003) |

## The punchline: tax and achievable disagree, and achievable is right

`0002`'s tax model put `max_word_mult` as the top **tax** driver (+0.55) and read
it as "concentration is bad." The achievable model puts `max_word_mult` as the top
**score** driver (+0.76). Both hold: word-multiplier leverage raises the analytic
ceiling *more* than it raises achievable, so the tax rises — but **achievable rises
too**. A high tax on a high-ceiling support can still be a high-scoring support.

So the tax framing would have steered the outer search *away* from the single
feature it should chase. Predicting achievable directly fixes this. **Outer-loop
guidance:**

- **Chase word-multiplier leverage** — `max_word_mult`, `stacked_words`, TW/DW
  hits. The dominant positive driver of score at fixed size.
- **Word-premiums beat letter-premiums** — `tl` is mildly *negative* at fixed size;
  triple-letter squares don't pay like triple-word squares for these tile-heavy
  plays.
- **Avoid crossing cycles** — `cyclomatic` is negative for achievable too (the one
  feature that agrees across both framings: coupling hurts).

## Caveats / next steps

- **Target is greedy (~15% low, `0001`).** This should only *strengthen* the
  conclusion: greedy is the solver that *under*-exploits multipliers, so re-fitting
  against the clingo-maxed achievable would likely push `max_word_mult` higher
  still. Upgrading the harness to log the clingo-capped maxed score as the target is
  the next step (~1–2 s/support, tractable).
- **R²=0.98 is scale-inflated;** the steering signal is the residual content above.
- **Data is m=4..8;** the real board is m=14. Extrapolation untested — the maxed-
  target dataset should extend the m range.
- This revises ADR-0005 Decision 2 (which made achievable a *secondary* target on
  solver-dependence grounds). Justified now: the ceiling is information-free and
  greedy's bias is ~orthogonal to structure (`0002` confound check). An ADR
  amendment should record the promotion of achievable to primary target.
