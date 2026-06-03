# What drives the lexical tax (first WL modelling pass)

ADR-0005 task 4: fit predictors from the support **features** and let the
feature-importance drive the outer search. This is the first pass, on a
**159-record realizing crossing dataset** (N=15, K=7, m∈{4..8}, sparse+dense,
full CSW21; the harness `--dataset`). 159/160 realized — confirming
`docs/research/0001`'s observation that infeasibility is rare in this family.

Targets: the analytic ceiling `upper_bound`, the achieved `score`, and the
**lexical tax** = ceiling − score (ADR-0005's quantity of interest).

## The ceiling is a closed form; the tax is the science

The analytic `upper_bound` is predicted from the premium/reuse features with
**R² = 0.996** — it *is* a near-closed-form of them (it's the rearrangement bound
on premium leverage), exactly as ADR-0005 warned. There is no structure to
discover in the ceiling.

The ceiling and the achieved score are nonetheless **decoupled**: highest ceiling
≠ highest score. At a *fixed* `word_len_sum` the tax still ranges enormously —
e.g. len_sum 63 → tax 73…370, len_sum 55 → 91…374. The tax is structural, not
size-noise. The question is *which* structure.

## The drivers of the (size-normalised) tax

Modelling `tax/upper_bound` (size-normalised, to factor out the ceiling-size
effect) on a curated non-collinear feature subset, standardised:

| feature | std coef | p | reading |
|---|---|---|---|
| **max_word_mult** | +0.55 | 7e-8 | concentrated peak word-multiplier → high tax |
| **cyclomatic** | +0.46 | 2e-16 | crossing-graph cycles → high tax |
| **m** (play count) | −0.54 | 8e-12 | more plays → low tax |
| **word_len_sum** | −0.43 | 6e-10 | more total length → low tax |
| word_mult_sum | +0.21 | 0.23 | (absorbed by max_word_mult) |
| tl, double_dip | ≈0 | ns | letter-premium detail doesn't move it |

R² = 0.74 (adj 0.73) on this subset; 0.79 with the full feature set. The story:

- **Leverage concentration raises the tax.** A support that piles its scoring
  potential onto a few heavily word-multiplied cells (`max_word_mult`) pays for it:
  the dictionary rarely supplies a high-value word that fits *that exact*
  multiplied, cross-constrained slot. Word-multiplier leverage is expensive to
  realize; letter-premium leverage (`tl`, `dl`) is not.
- **Crossing cycles raise the tax.** `cyclomatic` (edges − (m−1), distance from a
  tree) is the most significant predictor (p=2e-16). A cycle is a loop of words
  forced into mutual letter agreement; the lexicon satisfies coupled constraints
  far less efficiently than independent ones. This confirms ADR-0005 Appendix D's
  prediction that cyclomatic would be a strong signal.
- **Distribution lowers the tax.** More plays (`m`) and more total length spread
  the demand across many loose, short, individually-easy constraints, which the
  dictionary fills efficiently.

## Why ceiling and achievable decouple — the punchline

The ceiling-maximising move and the tax-maximising move are *the same move*. The
analytic ceiling (rearrangement inequality) is maximised by **concentrating** the
bag's high-value tiles onto the highest-leverage cells — i.e. high `max_word_mult`,
stacked word-multipliers. But concentration is exactly what the dictionary punishes
(+0.55 tax coefficient). So chasing the ceiling buys you a support the lexicon
cannot cash in. **For the outer search: prefer distributed leverage (high m, long
words, letter-premiums) and low cyclomatic number over a high raw ceiling.**

## Caveats

- The tax here uses **greedy's** achieved score, which `docs/research/0001`
  measured as ≤~15% below optimal. The *absolute* tax is therefore inflated by
  greedy's bias. The *structural drivers* survive this only if the bias is roughly
  orthogonal to them — checked: greedy's backtrack effort (a difficulty proxy)
  correlates just 0.12 with cyclomatic, −0.04 with max_word_mult, 0.05 with the
  tax, and is 0 for the median support. So the drivers are not a greedy-struggle
  artifact. A sharper check — recomputing the tax against the clingo blank-free
  ceiling per support — is the natural follow-up.
- Realizability is not modelled here (159/160 realized → no variance). That needs
  the censored high-m / starved-dictionary regime (`docs/research/0001`).

## Next layer: the exotic substrate features (not yet computed)

The Rust side deliberately stops at closed-form features and emits the raw
substrate (edge list, bitmap, per-word geometry). Still to compute in WL and test
against the tax: graph **algebraic connectivity** (Fiedler λ₂ of the crossing-graph
Laplacian — a refinement of cyclomatic), **box-counting fractal dimension** and
**H₁ holes** of the bitmap, and a **loopy-BP solution-count** estimate for the fill
CSP (a near-direct realizability oracle). Hypothesis from the above: λ₂ will
subsume cyclomatic as the cleaner "constraint-coupling" predictor of the tax.
