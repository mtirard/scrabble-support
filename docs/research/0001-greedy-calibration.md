# Calibrating the greedy oracle's bias

ADR-0005 Decision 3 demanded we *measure* how solver-tuned the dataset's signal is
rather than fear it. Both dataset labels (realizability, achievable score) come
from `solve::realise_greedy`, a hardest-first, budget-bounded DFS. This note
reports the two numbers from `calibrate::calibrate_one` (CLI `--calibrate`),
which puts greedy beside an exact clingo oracle.

## Two oracles, because uncapped `#maximize` does not ground

Uncapped clingo `#maximize` over full CSW21 pools (~34k 7-letter words) does not
terminate in reasonable time even at m=4 (>5 min; ADR-0003's non-scaling). So:

- **False-UNSAT** is checked with uncapped clingo **feasibility** (first model, no
  branch-and-bound — it grounds where `#maximize` will not, ~7 s/instance over full
  pools). Capping here could fabricate an infeasibility, so this path never caps.
- **Score gap** uses a **capped** `#maximize` (each turn's top-`cap` words by
  isolated score, plus greedy's own chosen words unioned in). The reported ceiling
  is clingo's **blank-free objective value** — *not* the post-blank `Fill::score`.

### Why the ceiling must be the blank-free objective

Clingo's `#maximize` optimises the blank-free score (blanks change only feasibility
in the encoding); rescoring the winning fill *with* blanks can land **below**
greedy's true score (blanks only subtract). An early run with the post-blank score
produced a spurious −15 "gap". The blank-free objective fixes this: blank-free ≥
true score, and greedy's own fill is in the capped pool, so

```
ceiling = blankfree_opt  ≥  blankfree(greedy)  ≥  true(greedy)
```

— the gap is guaranteed ≥ 0, and (assuming the true optimum uses each turn's
top-`cap` words, which a score-maximiser does) it is an **upper bound on greedy's
true suboptimality**. Raising `cap` only raises the ceiling.

## Results

**False-UNSAT rate: 0.0%.** Forced by a starved 27-word dictionary so crossings
become genuinely infeasible (full CSW21 is too rich — every randomly sampled
small-m crossing is fillable, so no `Exhausted` arises naturally): 10 `Exhausted`
supports, all confirmed `Infeasible` by a complete clingo search; 0 false-UNSAT.

This is the *expected* result, and structural, not luck: `Topology::from_played`
only ever traces an overlap to an **earlier** turn (`occ` accumulates already-laid
blocks), so `cross_turn < id` always. Greedy's parent-pinned, bag-tracking DFS is
therefore a **complete and sound** feasibility search — it cannot report
`Exhausted` for a fillable support. `realise_greedy`'s `Exhausted` label is exact;
only `BudgetHit` is censored.

**Score gap-to-optimal: ~12–15% (upper bound).** Over full-CSW21 crossing supports
(greedy realises all of them):

| sample | n | mean gap | median | range | gap / score |
|---|---|---|---|---|---|
| m=4 crossing (seed 3, cap 400) | 12 | 62.0 | 62 | 40–91 | ~15% |
| m=6 dense crossing (seed 5, cap 400) | 6 | 70.8 | 77 | 53–89 | ~12% |

Greedy leaves *at most* ~12–15% of the score on the table versus the dictionary
ceiling. With a starved dictionary (one feasible fill) the gap collapses to 0 — the
gap is the cost of greedy's hardest-first heuristic spending leverage cells on
awkward letters rather than high-value ones, exactly as designed for feasibility.

## Implications for modelling

- **Realizability** (the `Exhausted`/`Realized` distinction) is **trustworthy** —
  fit it directly. Only `BudgetHit` needs censored-data treatment.
- **Achievable score is a biased (≤~15% low) proxy for max score.** Confirms
  ADR-0005 Decision 2: do not make greedy's achievable-score the primary regression
  target. Model the solver-independent ceilings (`upper_bound`, and this
  dictionary-constrained blank-free ceiling) and treat achievable-score / lexical
  tax as secondary, bias-corrected by this ~15% figure.

## Reproduce

```
# score gap (full dictionary, greedy realises everything):
supports 15 7 4 --crossing --samples 12 --seed 3 --calibrate --cap 400

# false-UNSAT (needs a starved dict to produce Exhausted cases):
shuf -n 60 CSW21.txt | awk 'length>=7 && length<=9' > tiny.txt
supports 15 7 4 --crossing --samples 12 --seed 3 --calibrate --dict tiny.txt

# resolve censored BudgetHit cases into known feasible/infeasible:
supports 15 7 8 --crossing --samples 4 --calibrate --max-steps 30000 --resolve-budget-hit
```
