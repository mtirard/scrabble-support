# The realizability frontier: a bag-saturation wall, and it's predictable

Going for the real target (m=14) surfaced a wall that is **not** about score — it
is about *realizing any fill at all*. At fixed K=7 a perfect m-game lays 7m of the
100-tile bag; as m→14 the bag saturates (98 tiles) and realization becomes a
near-exact tile-cover problem.

## The greedy realiser falls off a cliff at m=12

Single top-support probes (`--realise`), tiles used in parentheses:

| m | tiles | greedy outcome |
|---|---|---|
| 8 | 56 | realized, **0 backtracks**, 24ms |
| 10 | 70 | realized, **0 backtracks**, 23ms |
| 11 | 77 | realized, **0 backtracks**, 27ms |
| 12 | 84 | **censored** — 1M steps, ~1M backtracks |
| 13–14 | 91–98 | censored |

Flawless (zero backtracking) through m=11, then a phase transition. The
incremental clingo realiser (`--clingo-realise`, batch 3–4, capped *and* uncapped
pools) **also times out >4–5 min** on the hardest m=12 support — so the wall is
combinatorial, not a grounding-size artifact, and is not specific to greedy.

## But it's a decaying frontier, not a wall — and greedy reaches m=14

Realization *rate* over 24 sampled supports each (greedy, max_steps=300k):

| m | realized | rate |
|---|---|---|
| 12 | 14/24 | 58% |
| 13 | 5/24 | 21% |
| 14 | **2/24** | **8%** |

Greedy realizes a perfect 14-bingo game ~8% of the time. The target is reachable,
just low-yield. **0 Exhausted at every m** — greedy never *proved* infeasibility;
the rest censored, so the censored supports' true feasibility is **unknown**
(BudgetHit ≠ infeasible). Distinguishing hard-from-infeasible needs a complete
solver run to convergence (none yet terminates at m≥12).

## Realizability is predictable from cheap, dictionary-free geometry

The supports greedy realizes differ systematically from the ones it censors.
Point-biserial correlation with realize=1, **standardised within m** (so this is
not the m→harder confound), pooled m=12–14 (21 realized vs 51 budget-hit):

| feature | corr | (raw means: realized vs budget-hit, m12+13) |
|---|---|---|
| `max_overlaps_per_word` | −0.59 | 1.9 vs 4.6 |
| `longest_word` | −0.59 | 8.9 vs 11.6 |
| `cyclomatic` / `total_reuse` / `word_len_sum` | −0.54 | (one axis, `0005`) |
| `words_over_kp1` | −0.40 | 0.8 vs 1.7 |
| `max_degree` | −0.40 | 3.9 vs 5.1 |

The killers are **long words** and **constraint hubs** (a word overlapping many
others; high-degree cells; dense reuse). All cheap and known *before* search.

## Two actionable leads

1. **Prune the outer loop for free.** A realizability classifier from these
   features can skip supports likely to censor — no search attempt needed.
2. **Reorder the inner search.** Greedy orders turns hardest-first by *tile
   value*; the data says the binding constraint is *crossing/length
   constrainedness*. Solving the long, highly-overlapped words first
   (most-constrained-variable / fail-first) is the classic CSP fix and is
   directly suggested here.

These are **structural (instance) features**. The richer, open direction is
**search-state features** — properties of the inner search's own candidates and
trajectories — to *learn* a branching heuristic. That design is the live thread
for the next session (see handoff).

## Reproduce

`docs/research/realizability.wl` (rate-by-m + the within-m predictor). Regen
recipe in its header; data under `build/realizability/` (gitignored).
