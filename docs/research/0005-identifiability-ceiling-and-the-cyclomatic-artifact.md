# The identifiability ceiling: scaling is not the bottleneck, the family is

The plan after `0004` was "scale the dataset before widening features," driven by
an overfitting worry (159 rows, ~21 features). Three empirical probes
(`identifiability.wl`, plus a cap sweep) say the worry is **misdiagnosed**: the
limit on what this dataset can teach is not sample size, it is a **structural rank
deficiency of the clean crossing family**. More rows cannot lift it.

## Finding 1 — the feature matrix is rank 17 of 21 (4 exact identities)

`SingularValueList` of the standardised 21-feature matrix has exactly 4 zero
singular values. Seven features are each an exact linear function of the others
(R²=1.000 on all the rest): `cyclomatic`, `longest_word`, `m`,
`max_overlaps_per_word`, `total_reuse`, `word_count`, `word_len_sum`
(`word_mult_sum` is near-redundant, 0.996). The named closed forms:

- `word_count = m` (one word per cell-budget unit — exact, every row).
- `cyclomatic = total_reuse − m + 1` (the graph identity β₁ = E − V + 1 with
  V = `word_count` = m, E = `total_reuse`).
- `total_reuse` is an exact affine function of `(m, word_len_sum)` (R²=1): the
  clean family pins the occupied-cell count to m, so reuse = len-sum − cells(m).

These are **properties of the family, not the sample** — they hold identically at
any n. The effective feature dimension is 17, and the analytic ceiling
`upper_bound` is itself a near-closed-form of the premium features (R²=0.996,
`0002`), so the truly free directions are fewer still.

## Finding 2 — "avoid crossing cycles" was an artifact (retracts 0003/0004)

`0003` and `0004` reported `cyclomatic` as a negative driver and called it the one
signal stable across every framing. It is **not a signal**. Because `cyclomatic`
lies exactly in the span of `(m, word_len_sum)`, its correlation with the size
residual is exactly 0; its −0.27 coefficient in the multivariate fit is the
pseudo-inverse splitting weight across collinear columns (the `LinearModelFit::rank`
warning was the tell, not noise). **This family cannot vary cyclomatic at fixed
size, so it cannot identify a cycle effect at all.** The "stability across
framings" was just the identity reasserting itself each time. Retracted.

## Finding 3 — the *identifiable* signal is already solid at n=159

What is NOT in the size span is genuine and stable. Bootstrap CIs (B=2000) of the
within-size steering correlation, all excluding 0:

| driver | corr [2.5%, 97.5%] |
|---|---|
| `max_word_mult` | **+0.77 [0.65, 0.86]** |
| `tw` | +0.60 [0.43, 0.72] |
| `stacked_words` | +0.55 [0.46, 0.65] |
| `tl` | **−0.32 [−0.45, −0.18]** |

Learning curve (best_score OOS R², 8-feature linear, K=40 resamples): 0.88 (n=40)
→ 0.961 (n=100) → 0.966 (n=140). Plateaus by n≈100; `max_word_mult` steady at
~0.77 with sd shrinking 0.12→0.023. **More rows tighten CIs marginally and change
no conclusion. n=159 is adequate for what is identifiable.**

## Finding 4 — the achievable target cannot be sharpened by raising the cap

`0004` flagged `best_score`'s high-m softness (8 pts uplift at m=8 vs 37 at m=6)
as possibly a cap=300 artifact. A sweep re-ran m=8 at cap=1500 on the identical
seeded supports: it **failed to finish 16 supports in 31 min** (cap=300 does all
160 across every m in ~20 min). The capped `#maximize` branch-and-bound is
super-linear; cap cannot be raised at high m. The m=8 softness is **inherent to
the only tractable optimiser**. `best_score` is therefore an *increasingly slack
lower bound* on true achievable as m grows — model it as such; do not chase it.

## What this means for the next move (revises the handoff's step order)

- **Scaling the clean family is low-value.** It tightens CIs that are already
  tight and cannot raise the rank-17 ceiling. Do it only if high-m coverage is
  wanted for its own sake — not as the overfitting fix it was billed as.
- **Widening features *within* the clean family mostly adds collinear columns**
  (7 of 21 are already redundant). New geometric features computed from the same
  substrate will largely re-enter the size span.
- **The real lever is widening the *family*.** To learn whether crossing topology
  (cycles, reuse, degree) carries independent signal, the generator must produce
  supports where those vary at fixed size — i.e. admit non-clean / cyclic /
  parallel-adjacent crossings (the direction ADR-0004 deferred). Only then do the
  in-span features become identifiable. Absent that, the honest model is the
  ~17-dim independent basis, and the standing guidance is just two clauses:
  **chase word-multiplier premium squares (`max_word_mult`, then `tw`);
  letter-premiums (`tl`) are a mild drag.** Everything else this family offers is
  either size or an identity of size.

## Reproduce

`wolframscript -file docs/research/identifiability.wl` (rank, redundancy,
bootstrap, learning curve). Cap sweep: re-run any `--dataset` build at a higher
`--cap` and observe non-termination at m≥8.
