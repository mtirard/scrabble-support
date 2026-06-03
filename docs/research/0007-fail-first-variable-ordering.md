# Fail-first turn ordering lifts the realization rate ~1.4× — and a determinism bug it exposed

`0006` left the realiser as the m=14 bottleneck and named the binding constraints:
realization is killed by **long words** and **crossing hubs**, not tile value. But
tile value is exactly what the greedy DFS's *value* ordering (`feasible_ordered`,
hardest-first) already chases, and its *variable* ordering was the unconstrained
default: turns in **tree/id order**, so the opener (full pool, zero pins) is
committed first and the long, highly-pinned turns are only reached deep in the
search — the *opposite* of fail-first. This session swapped the variable axis.

## Decision: most-constrained-variable (fail-first) ordering

`solve::fail_first_order` is a dependency-respecting topological order that, among
the turns whose overlap parents are all already committed, takes the most
constrained one first — **longest word, then most overlaps** (the `0006` killers;
both shrink a turn's surviving candidate domain). It is now the **default**
visitation order in `realise_greedy`; `REALISE_ORDER=tree` restores the `0006`
baseline for A/B. The value ordering (hardest-first, ADR-0003) is untouched — this
is an orthogonal second lever.

## Result: a clear net win at every m

24 sparse crossing supports per m, `max_steps=300000`, the *same* supports under
both orders (index-aligned — see the determinism note):

| m | tree | fail-first | gained | regressed |
|---|---|---|---|---|
| 12 | 14/24 | **17/24** | +3 | −0 |
| 13 | 5/24 | **7/24** | +3 | −1 |
| 14 | 2/24 | **6/24** | +4 | −0 |
| **all** | **21/72 (29%)** | **30/72 (42%)** | **+10** | **−1** |

Fail-first realises 10 supports tree order censors and regresses exactly **one**
(at m=13, a support whose fail-first branch happens to need >300k steps). It is
also **faster** wall-clock (m=12: 38 s vs 71 s) — fewer backtracks per realised
fill. Both orders are still **complete** searches (0 `Exhausted` becomes a false
negative; an `Exhausted` under either order is a true negative under both), so the
gain is purely *finding the existing fill within budget more often*.

### Why it's safe to make default: score-invariant where scoring matters

The achievable predictor (`0004`) is fit on m≤8, where the realiser closes with
**zero backtracking**. There, the achieved score is **identical** under both
orders — m=6: 0/40 supports differ; m=8: 0/39 differ (and fail-first realises
40/40 vs 39/40). With the bag abundant, every turn's top hardest-first word is
feasible regardless of visitation order, so the same fill is found. Reordering
only bites where the bag is tight — exactly the m≥12 frontier where it helps. So
the new default costs the score artifacts nothing.

## A portfolio adds nothing

Because fail-first regresses only 1/72, a two-order portfolio (try fail-first,
retry tree on `BudgetHit`) recovers just that single m=13 support (verified: 8/24
vs 7/24 at m=13, equal elsewhere) at ~2× cost on every censored run. Not worth it;
dropped.

## Methodology note: a determinism bug that nearly inverted the conclusion

The first A/B compared the two datasets **by record index** and showed a symmetric
tradeoff (≈5 gained, ≈5 regressed per m) — suggesting *complementary* orders and a
valuable portfolio. **That was an artifact.** `sample()` collected supports into a
`HashMap<Bb, Played>` and returned `into_values()`; Rust randomises `HashMap`
iteration per process, so the *set* of 24 supports was deterministic (seeded) but
its *order* — and thus every record's index — was reshuffled on each run. Index
`i` of the tree run and index `i` of the fail-first run were **different
supports**. Re-aligning by support **content** (the occupancy bitmap) collapsed the
fake regressions and revealed the true near-monotone win above.

Fixed in `sample.rs`: the deduped supports are now sorted by canonical bits before
return, so dataset index `i` is reproducible across processes. This had silently
threatened *any* index-aligned diff of two dataset versions in this project — the
regen recipes in `0006`/`ordering.wl` are only meaningful with it.

## Open leads (carried forward)

- **The frontier is still steep at m=14** (25%). Fail-first is the cheap static
  proxy for fail-first; the next rung (handoff step 2) is **dynamic** fail-first —
  maintain per-uncommitted-turn surviving-domain counts, branch on the live
  minimum, and dead-end-detect when any domain hits zero (forward checking).
- **Is the censored set infeasible or just hard?** Still unknown — 0 `Exhausted`
  at every m under both orders (no complete solver terminates at m≥12).

## Reproduce

`wolframscript -file docs/research/ordering.wl` (rate + gained/regressed by m;
regen recipe in its header). Data under `build/realizability/` (gitignored).
