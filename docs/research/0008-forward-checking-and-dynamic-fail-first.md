# Step 2 (forward checking / dynamic fail-first): a negative result — cheap search levers cap at static fail-first

`0007` made static fail-first (most-constrained-variable by *length, then
overlaps*) the realiser's default and lifted the m=12–14 rate 29%→42%. The handoff's
step 2 was to go *dynamic*: maintain each uncommitted turn's live surviving-
candidate domain, branch on the minimum, and dead-end the moment a domain hits zero
(forward checking). Built it (`solve::realise_greedy_fc`, `REALISE_ORDER=dynamic`
for min-domain branching, `=fc` for forward-checking on the static order).
Min-domain branching **regresses** `0007`; FC on the static order beats it by a
single support across 72 at ~6× cost. Neither is worth adopting. Two findings
explain why, and they redirect the program.

## Finding 1 — forward-checking prunes, but min-domain branching is a *worse* heuristic than the static proxy

Realization rate, 24 sparse crossing supports per m, `max_steps=300000`,
index-aligned (the deterministic sampler from `0007`):

| m | tree | fail-first (`0007`) | dynamic (min-domain + FC) |
|---|---|---|---|
| 12 | 14/24 | **17/24** | 15/24 |
| 13 | 5/24 | **7/24** | 5/24 |
| 14 | 2/24 | 6/24 | 6/24 |
| **all** | 21/72 (29%) | **30/72 (42%)** | 26/72 (36%) |

Dynamic beats tree but **loses to static fail-first** (content-aligned vs
fail-first: gained 1, regressed 5). Yet on the 25 supports *both* realise, dynamic
uses **12% fewer backtracks** (128.8k → 112.8k) — the forward-checking genuinely
prunes. The two facts only reconcile one way: **FC (early dead-end detection) helps,
but the min-domain *variable ordering* is a worse global heuristic than the static
(length, overlaps) proxy** — it misjudges the hardest supports and pushes 5 of them
past the budget. This confirms the handoff's "bridge" hypothesis in its strong
form: the static instance signal (`0006`) already captures constrainedness as well
as the live domain count does, and reacting to the live count adds noise, not
signal. Dynamic is also ~5× slower (a full ready-frontier scan per step).

## Finding 2 — forward-checking on the *static* order barely prunes and rescues just one support

Isolating FC from the bad reordering — same fail-first order, plus early dead-end
pruning (`REALISE_ORDER=fc`). FC can only prune provably-dead nodes (same order,
same solution leaves), so it must realise a *superset* of fail-first. It does — but
a vanishing one:

| m | fail-first | fail-first + FC (`fc`) |
|---|---|---|
| 12 | 17/24 | 17/24 |
| 13 | 7/24 | **8/24** |
| 14 | 6/24 | 6/24 |
| **all** | 30/72 | **31/72** |

FC flips exactly **one** budget-hit (m=13), with 0 regressions, for ~6× the per-step
cost. And on the supports both realise the backtrack counts are essentially
*identical* (m=12: 130,778 → 130,772; m=13: 293,877 → 293,877 unchanged) — FC barely
prunes at all. The reason is structural: the fail-first order *already* branches on
the most-constrained ready turn, so a dead end surfaces at the very next commit
anyway; FC's look-ahead at the other ready turns almost never beats that by more than
a step. (The 12% backtrack drop in Finding 1 came from dynamic's *reordering* — a
different search tree — not from FC, and that reordering net-regresses.)

The one m=13 rescue aside, the budget-hits are **deeply** censored — needing orders
of magnitude more search, not a 1-step trim. Consistent with `0006`: the hardest
m=12 support censors greedy at 1M steps *and* times clingo out past 4–5 min, and the
worst m=12 support here took the *identical* 80,226 backtracks under both fail-first
and dynamic ordering — different heuristics, same wall.

## What this means — cheap search-ordering is exhausted; the frontier is a real wall

Variable ordering and forward checking are the cheap CSP levers, and they top out
at static fail-first (`0007`). The remaining m≥12 censoring is not a heuristic
deficiency — those supports need fundamentally more search. The honest next moves
are bigger lifts, and the user should pick:

1. **Settle feasibility of the censored set.** Is the perfect-game target at m=14
   even mostly *fillable*, or partly vacuous? This is the highest-information
   question — but it is blocked by the same wall (`0006`: no complete solver
   terminates at m≥12; greedy would need ~10⁹ steps, clingo times out). Would need a
   genuinely stronger complete solver or a feasibility proof technique.
2. **Randomized restarts.** The backtrack distribution is heavy-tailed (most
   solved at 0 backtracks, a few at tens of thousands). Restarts with randomized
   value ordering can rescue heavy-tailed instances *if* a short solution path
   exists under some ordering — but the "same 80,226 backtracks under both orders"
   evidence is mild counter-evidence that the hard supports have one. Cheap to try,
   uncertain payoff.
3. **Learned branching heuristic** (handoff step 3). The FC machinery built here is
   the natural substrate: its per-step ready-frontier scan is exactly where per-node
   search-state features (live domain sizes, remaining-bag scarcity) would be
   emitted to train/deploy a policy. The handoff's three traps (class imbalance,
   credit assignment, distribution shift) still apply.

`dynamic` and `fc` are kept as reproducible probes (`REALISE_ORDER`); the default
stays fail-first.

## Reproduce

`REALISE_ORDER={dynamic,fc} supports 15 7 $m --crossing --sparse --samples 24
--seed $((m*7+3)) --max-steps 300000 --dataset build/realizability/rate_<mode>_m$m.json`.
Rate + backtrack comparison: extend `docs/research/ordering.wl` (reads the
`rate_<mode>_m*.json` sets). Data gitignored.
