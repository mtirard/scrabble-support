# The achievable target, realized: re-fit against clingo-maxed `best_score`

`0003` predicted **greedy's** achievable score and flagged the upgrade to the
clingo-maxed score as the owed next step (greedy is feasibility-first, ~15% low
by the `0001` calibration). The harness now logs that maxed score as `best_score`
beside greedy's `score` (capped-clingo `#maximize`, cap 300, greedy's own words
unioned in; `calibrate::best_achievable`). Same 160-support dataset, regenerated;
re-fit in `achievable.wl` against `best_score`.

## The true uplift is ~4.6%, not the 12–15% the calibration implied

Over the 159 realized supports, capped-clingo beats greedy on **107** of them; the
post-blank uplift is **mean 4.65%, median 4.06%, max 19.9%** (mean 23.6 pts, max
137). The clamp holds — min uplift 0, no support regresses (clingo's blank-free
optimum can rescore below greedy after blanks; `best_score` takes the max of the
two true scores, so it never undercuts greedy).

The headline correction: the `0001` calibration reported a **12–15%** score gap,
but that was greedy vs the **blank-free** `#maximize` ceiling. The *realisable*
gain over greedy — true post-blank — is only **~4.6%**. Most of the calibration
gap is blank penalty that **any** realiser pays, not score greedy left on the
table. Greedy is a far better achievable oracle than the blank-free gap suggested.

Uplift is not monotone in size — mean pts by `m`: 23 (m=4), 30 (5), **37 (6)**,
20 (7), 8 (8). It peaks at m=6 then decays: at high `m` the capped `#maximize`
over 7–8 turns has less multiplier headroom *and* the cap bites harder. This is a
caveat for the m=14 extrapolation (see below).

## The predictor still works; the steering signal sharpens as predicted

`best_score ~ cheap geometry`: in-sample standardised **R²=0.982**, out-of-sample
**R²=0.964** (8× 70/30, sd 0.016) — essentially unchanged from greedy's fit; cheap
geometry predicts the *maxed* achievable score just as completely.

The within-size steering signal (corr of each feature with the m+`word_len_sum`
size-residual), maxed target beside greedy:

| feature | best_score | greedy | Δ |
|---|---|---|---|
| **max_word_mult** | **+0.779** | +0.760 | **+0.020** |
| tw | +0.614 | +0.574 | **+0.040** |
| stacked_words | +0.555 | +0.598 | −0.043 |
| word_mult_sum | +0.521 | +0.528 | −0.007 |
| dw | +0.345 | +0.386 | −0.042 |
| tl | −0.323 | −0.287 | **−0.036** |
| double_dip | +0.226 | +0.223 | +0.003 |

`0003` predicted `max_word_mult` would climb under the maxed target — it does, but
only modestly (+0.020); it stays the #1 steering driver. The larger, sharper
moves are around it and **point the same way**:

- **`tw` climbs (+0.040)** and **`tl` goes more negative (−0.036)** — the maxed
  optimum leans *harder* into word-multiplier premium squares (triple-word
  especially) and *further* away from letter-premiums than greedy did. The
  word-premium > letter-premium guidance from `0003` strengthens.
- **`stacked_words` falls (−0.043)** and `dw` falls (−0.042): the maxed solver
  gets its leverage from *which premium squares* it lands on, not from raw
  word-count/stacking. Greedy, lacking multiplier awareness, over-credited
  stacking.

`cyclomatic` stays negative in the full standardised fit (std coef −0.27,
p≈2e-6). **⚠ Retracted by `0005`:** this is a collinearity artifact, not signal.
In the clean crossing family `cyclomatic = total_reuse − m + 1` *exactly* and
`total_reuse` is an exact affine function of `(m, word_len_sum)`, so cyclomatic
lies in the size span and its size-residual correlation is exactly 0. The −0.27
came from a rank-deficient fit. This family **cannot** vary cyclomatic at fixed
size, so it cannot identify a cycle effect at all.

## Outer-loop guidance (unchanged in direction, sharper in emphasis)

Chase **word-multiplier premium squares** — `max_word_mult` first, then **TW**
hits (`tw`); word-premiums beat letter-premiums (`tl` negative, now more so).
De-emphasise raw stacking / `dw` relative to what greedy's signal suggested.
(The earlier "avoid crossing cycles" bullet is **retracted** — see the `cyclomatic`
note above and `0005`: it was never identifiable from this family.)

## Caveats / next steps

- **`best_score` is itself cap-limited.** cap=300 and the `#maximize` super-linear
  blowup mean the maxed target *under*-improves at high `m` (8 pts at m=8). The
  true outer-loop optimum is ≥ `best_score`; the steering signal is a lower bound
  on the real multiplier leverage, so the conclusions are directionally safe but
  the m=8 magnitudes are soft.
- **Overfitting risk stands.** 159 records, 22 features (~7:1). The R²=0.96 is
  scale-inflated; the residual steering signal is the content. **Scale the dataset
  before widening features** (more seeds/samples, extend `m` toward the board's
  m=14, modelling censoring not dropping it). This is now the live next step.
- **ADR-0005 Decision 2 amendment still owed** — achievable is now the realized
  *primary* target, not greedy's proxy. (Carried over from `0003`.)
