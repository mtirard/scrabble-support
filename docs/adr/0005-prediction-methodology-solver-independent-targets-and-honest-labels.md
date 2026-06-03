---
status: accepted
---

# Prediction methodology: solver-independent targets and honest labels

The program (per the project's mission) is characterise-and-predict: generate data over the
**clean crossing family** (ADR-0004), fit predictors for **realizability** and **max score**
from support **features**, and let the feature-importance — the structure uncovered about
Scrabble — drive the outer search. This ADR records *how we measure* so the signal is not an
artefact of our weak lexical solver, and what features we engineer. The empirical insights
themselves will land in `docs/research/` (created when there are findings); insights that force
codebase changes get their own future ADRs.

## The load-bearing risk: both labels come from `realise_greedy`, and it is weak

`solve::realise_greedy` is hardest-first (it spends scarce letters early *for feasibility* — the
opposite of score-maximising) and budget-bounded. So:

- **Realizability** is a *censored* observation. Today `None` conflates "search exhausted — no
  fill exists for these pools" (a complete, true negative) with "hit `max_steps`" (unknown).
- **Achievable score** is not even a good *lower* bound on max score, because greedy strands the
  high-value letters by design.

Sharpened, the danger is precise. Decompose the score target:

```
achievable = analytic_upper_bound  −  lexical_tax
```

The **upper bound** (best tiles → best reachable multiplier cells + a reuse bound) is
solver-independent but nearly a closed form of the premium/reuse features, so predicting *it* is
near-circular. The scientifically interesting quantity is the **lexical tax** (how far the
dictionary forces you below the ceiling) — and *that* is exactly the solver-dependent number.
There is no escaping it: the one quantity worth modelling is the one the weak solver corrupts.

## Decisions

1. **Honest realizability label.** The feasibility oracle returns `{Realized(fill), Exhausted,
   BudgetHit}` instead of `Option`. `Exhausted` is a true negative (complete search); `BudgetHit`
   is censored. Model realizability as censored data, never as "timeout = unrealizable".

2. **Solver-independent targets are primary.** Model the **analytic upper bound** (score ceiling)
   and the **static dictionary-aware constrainedness metrics** (below) — neither needs the solver,
   so feature-importance against them is clean. Treat achievable-score and the lexical tax as
   *secondary, solver-tied* observations.

   > **Amendment (2026-06, research/0003 + 0004): achievable score is now the *primary* target.**
   > The analytic ceiling turned out to be a near-closed-form of the premium features (R²=0.996,
   > `0002`) — information-free as a regression target, kept only as a cheap *input feature*. The
   > lexical tax (= ceiling − achievable) inherits both the ceiling's optimism and the solver's bias
   > and *mis*-steers (it flags `max_word_mult` as the top thing to *avoid*, when achievable says
   > chase it — `0003`). Achievable score is what the outer loop actually needs, and the two fears
   > behind making it secondary both dissolved: (a) solver-dependence — the harness now logs the
   > clingo-**maxed** `best_score` (`calibrate::best_achievable`), and the true post-blank gain over
   > greedy is only ~4.6% (`0004`), so the target is barely solver-tied; (b) bias orthogonality —
   > greedy's bias is ~orthogonal to structure (`0002` confound check). **Model achievable
   > (`best_score`) as primary; keep the ceiling as an input feature, not a target.**

3. **Calibrate the bias; don't hand-wave it.** On a small subset (~100 supports) run an expensive
   exact / optimal oracle (the clingo `solve`/`realise` feasibility path exists; a true max-score
   solver for a handful) and *measure* greedy's false-UNSAT rate and its score gap-to-optimal.
   Report that number so we know how solver-tuned the signal is. This is cheaper than a good
   solver and more honest than fearing the bias.

4. **Do not over-invest in the lexical solver yet.** Honest labels + solver-independent targets +
   a measured bias buy more than a marginally better greedy. (Clingo `#maximize` is still ruled
   out — ADR-0003's non-scaling stands.)

5. **Feature taxonomy — three kinds, kept separate:**
   - **Outer (geometric):** cheap, support-only, no dictionary. Steers the outer search over
     supports.
   - **Inner (dictionary-aware):** computed from `topology × CSW21`. The escape hatch for the bias
     worry — **most are *static*** (pool sizes, pin tightness, crossing-letter feasibility,
     bag-balance margin), computable *without running the solver*, so they attack realizability
     prediction without inheriting solver bias.
   - **Covariates (solver effort):** steps, backtracks, deepest dead-end, restarts, wall-time.
     *Logged, used for calibration and difficulty disentangling — never fed as structural
     predictors.*

6. **Rust emits, WL models — and the Rust/WL split for features.** Rust computes the closed-form
   features and emits the **raw substrate** (crossing-graph edge list, the 15×15 bitmap, per-word
   geometry, pinned pool sizes) to CSV/JSON; the exotic features (graph spectrum, persistent
   homology, fractal dimension, loopy-BP solution-count) are computed in WL from that substrate.
   No graph-spectral / homology library in Rust.

7. **Fix `score::features` first.** It currently counts **all** occupied premium cells; premiums
   apply only to **new** tiles, word-multipliers skip reused tiles, and it ignores the reuse term
   entirely. The sharpened premium/reuse/crossing features (Appendix A) replace it *before* the
   dataset is generated, so we model features worth modelling rather than regenerate later.

## Appendix A — feature catalogue (implementation backlog)

Excessively wide on purpose; winnow empirically. Tag: **[R]** compute in Rust, **[W]** compute in
WL from emitted substrate, **[cov]** covariate (log only).

**A. Premium exploitation** — *sharpened: new tiles only.* [R]
- TW/DW/TL/DL hits by **new** tiles, per type.
- Word-multiplier **stacking**: per word, product of word-premiums its new tiles hit (×4/×6/×9);
  count of stacked words, max stack, Σ word-mults.
- Letter-premium-under-word-multiplier "double-dip" count.
- Premium-cell coverage fraction (of the board's fixed premium cells) and hits-per-tile.

**B. Reuse term (the ADR-0002/0004 lever)** [R]
- Total reuse count (Σ overlaps).
- **Reuse-degree distribution:** a cell crossed by *k* later words pays *k* times — max degree, Σ.
- Overlaps-per-word distribution (multi-crossing words).
- Reuse weighted by the reused cell's premium.

**C. Word geometry** [R]
- Length distribution (min/max/mean/var), longest, count of words beyond `K+1`, Σ length.

**D. Crossing-graph topology** (nodes = plays, edges = overlaps)
- **Cyclomatic number** = edges − (m−1) — distance from a tree; expected strong realizability
  signal. [R]
- Max degree, degree distribution, **girth** (tightest letter-agreement loop), diameter. [R]/[W]
- **Algebraic connectivity** (Fiedler value λ₂ of the Laplacian). [W]

**E. Board-spatial / shape**
- Radius of gyration, bounding-box fill ratio, centroid offset from centre. [R]
- **Symmetry residual** — L1 distance to nearest D4 image. [R]
- **Box-counting fractal dimension** (continuous sparse↔dense). [W]
- **Topological holes (H₁)** — enclosed empty pockets; persistent homology if fancy. [W]

**F. Inner / dictionary-aware (static, solver-independent)** [R]
- Per-word raw pool size and **pinned** pool size after crossings; min (bottleneck word), median,
  log-product.
- **Crossing-letter feasibility / entropy** — letters jointly admissible at each crossing.
- **Bag-balance margin** — distance from forced new-tile demand to an anagram of the bag.
- **Constrainedness κ** (CSP theory) — single scalar "how over-constrained is the fill".
- Rare-letter forcing — lower bound on J/Q/X/Z/K demand from lengths/crossings.

**G. Out-there (log-and-see)**
- **Loopy-BP solution-count estimate** for the fill CSP — approximate log-count of valid fillings;
  if it works, almost a direct realizability oracle. [W]
- Cell-graph spectral radius; play-order entropy; bitmap compressed-size proxy. [W]

**H. Targets & covariates**
- Realizability `{Realized, Exhausted, BudgetHit}`; achievable score; analytic upper bound; lexical
  tax (= bound − achievable). Covariates [cov]: steps, backtracks, deepest dead-end, restarts,
  wall-time.
