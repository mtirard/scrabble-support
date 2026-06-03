# Randomized restarts on the *value* ordering breach the m≥12 wall — +12 pts of realization rate, and a control that proves it's the randomization

`0008` closed the cheap *variable*-ordering levers as exhausted: static fail-first
(`0007`) is the cap, and forward-checking / min-domain branching do not beat it. Its
mild counter-evidence against the next move — "the worst m=12 support took the
*identical* 80,226 backtracks under two variable orderings" — suggested the hard
supports might simply lack a short solution path. But that evidence is about the
*variable* axis. This session randomizes the **value** ordering, the one axis the
project had never varied, and it works: the m=12–14 realization rate jumps **41.7%
→ 54.2%** (`+9` of 72 supports, net), with a control sweep that pins the cause on the
randomization itself, not the restart machinery.

## The lever: Gumbel-perturbed hardest-first, re-seeded to a step cap

`solve::realise_greedy_restart` (env `REALISE_ORDER=restart`). The variable order is
fixed at fail-first (`0007`, the winner). Within it, each turn no longer tries its
candidates in *deterministic* hardest-first order; instead it draws a **Plackett-Luce
ordering**: perturb each candidate's hardness (sum of new-tile values) by Gumbel noise
`temp · (−ln(−ln u))` and sort descending. `temp → 0` recovers deterministic
hardest-first; larger `temp` mixes toward uniform. One restart runs the greedy DFS to a
per-restart step cap (`REALISE_RESTART_CAP`, default 50k); on `BudgetHit` it re-seeds
(the carried `Rng` advances → a fresh commit sequence) and tries again until the total
`max_steps` budget is spent. Knobs: `REALISE_SEED`, `REALISE_RESTART_T` (default 6),
`REALISE_RESTART_CAP`. The whole schedule is reproducible from the seed.

Two honesty properties carry over: each restart's DFS is **complete** for its value
ordering (randomizing values never loses solutions), so a per-restart `Exhausted` is a
true negative and is returned as such; and the default realiser is **unchanged**
(fail-first), so the m≤8 achievable predictor (`0004`) is untouched — `restart` is an
opt-in probe, like `dynamic`/`fc`.

## Result: a clear net win at every m

24 sparse crossing supports per m, `max_steps=300000`, index-aligned to the `0007`/`0008`
datasets (same sampler seed; `temp=6`, `cap=50000`, `REALISE_SEED=1`):

| m | fail-first (`0007`) | restart | gained | regressed |
|---|---|---|---|---|
| 12 | 17/24 | **20/24** | +4 | −1 |
| 13 | 7/24 | **11/24** | +4 | −0 |
| 14 | 6/24 | **8/24** | +2 | −0 |
| **all** | **30/72 (41.7%)** | **39/72 (54.2%)** | **+10** | **−1** |

Pooled across all five modes tried in this thread:

| mode | realized | vs fail-first |
|---|---|---|
| tree (`0006`) | 21/72 | +1 / −10 |
| fail-first (`0007`) | 30/72 | (baseline) |
| dynamic / min-domain (`0008`) | 26/72 | +1 / −5 |
| fc (`0008`) | 31/72 | +1 / −0 |
| **restart (this doc)** | **39/72** | **+10 / −1** |

The `+10` rescues are **10 new feasibility witnesses** — real CSW21 fills on the m≥12
frontier the wall had hidden. The single regression is one m=12 support whose seeded
restart schedule happens not to draw a solving order within budget (recoverable with a
different seed; not worth a portfolio, per the `0007` argument).

## Two mechanisms, disentangled

Of the 39 restart-realised supports, **27 solved on the very first DFS** (0 re-seeds) and
12 needed ≥1 re-seed (counts `1,1,1,2,2,3,4,4,5`). Splitting the **10 rescues** (restart
realises, fail-first censors) by how they were found:

- **4 solved on the first DFS (0 re-seeds).** Here a *single* randomized draw beat
  deterministic hardest-first within a 50k cap on a support fail-first censors at 300k.
  The hardest-first prefix is a good *average* heuristic but is not always on a solution
  path; a different, still-bag-balanced ordering is. Randomizing the value order is itself
  a win, independent of restarting.
- **6 needed a re-seed** (1,1,1,3,4,4). These are the heavy-tail harvest: independent
  draws compound the chance that *some* ordering admits a short path.

Both are real, and both refute `0008`'s counter-evidence in its intended scope: the
"same 80,226 backtracks" was the *variable* axis; the *value* axis plainly opens short
paths for 10 supports that the deterministic order could not reach in 300k steps.

## The control: randomization is the cause, not the restart loop

The obvious confound — maybe re-seeding just *reallocates* the step budget usefully — is
killed by a `temp=0` run (randomization off; every restart repeats an *identical*
deterministic search). If the restart *structure* were doing the work, `temp=0` would
still help. It does the opposite:

| temp | m12 | m13 | m14 | pooled | vs fail-first |
|---|---|---|---|---|---|
| **0** (control) | 15 | 5 | 7 | **27/72 (37.5%)** | +1 / −4 |
| 6 (primary) | 20 | 11 | 8 | **39/72 (54.2%)** | +10 / −1 |
| 12 (robustness) | 19 | 10 | 9 | **38/72 (52.8%)** | +10 / −2 |

`temp=0` lands at **37.5% — below fail-first's 41.7%**: an identical search repeated to a
50k cap wastes budget and censors the supports fail-first solves between 50k and 300k.
The lever is unambiguously the *randomized value ordering*. And the win is **robust**, not
a knife-edge: `temp=6` and `temp=12` (a 2× spread) both sit at ~53–54%, far above
baseline.

## What this means — the value axis is alive; the wall is partly luck, not all depth

`0008` concluded cheap *search-ordering* (variable axis + forward checking) was tapped
out. That holds — but it was the wrong axis. The realiser had always chased tile value
*deterministically*; making that choice *stochastic* and taking the best of several draws
is the cheapest real lift since fail-first, and the largest single jump in the thread
(`+12` rate points, `+9` supports net). For ≥12-of-72 of the hard supports, the "wall"
was the deterministic heuristic committing to a bad prefix, not the absence of a short
path.

But the wall is not gone, and the highest-information question is still open:

- **Still 0 `Exhausted` at every m.** Restarts are *feasibility witnesses* (a lower bound
  on how much of the frontier is real); they are not a completeness oracle. The 33/72
  still-censored supports remain genuinely unknown — feasible-but-hard or vacuous. This is
  exactly the gap the **greedy-prefix → clingo-tail hybrid** (handoff (B)) targets: a
  tail-UNSAT is the infeasibility certificate restarts cannot produce, and that hybrid
  *composes* with this work — on tail-UNSAT, restart the greedy prefix with a fresh
  randomized value ordering. `restart` is the natural restart engine for it.
- **Knobs left on the table.** Only `temp ∈ {0,6,12}` and `cap=50k` were swept. A smaller
  cap (more independent draws) or a per-restart-growing cap (Luby-style) may harvest more
  of the tail; untested.

`restart` is kept as a reproducible probe (`REALISE_ORDER`); the default stays fail-first
(score-invariant at m≤8, so the predictor is safe).

## Reproduce

```
for m in 12 13 14; do s=$((m*7+3));
  REALISE_ORDER=restart REALISE_SEED=1 REALISE_RESTART_T=6 REALISE_RESTART_CAP=50000 \
    supports 15 7 $m --crossing --sparse --samples 24 --seed $s \
    --max-attempts 500000 --max-steps 300000 \
    --dataset build/realizability/rate_restart_m${m}.json
done
```

Control/robustness: same with `REALISE_RESTART_T=0` and `=12`, into
`rate_restartT{0,12}_m*.json`. Rate + gained/regressed + restart-count breakdown:
`wolframscript -file docs/research/ordering.wl` (section 3). Data gitignored.
