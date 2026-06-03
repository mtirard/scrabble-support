# The greedy-prefix → clingo-tail hybrid is a negative result at m=14 — the tail is not the bottleneck

`0009` left the m≥12 frontier with randomized restarts at **54.2%** realization and one
open lever: the **greedy-prefix → clingo-tail hybrid**. The premise (handoff B): greedy is
"flawless through ~m=11" on the high-freedom bulk and only thrashes on the **tail** — the
near-exact anagram of the *remaining* tiles. So commit the first turns greedily, hand the
bag-depleted residual to a *complete* joint solver (clingo) exactly where greedy's
chronological backtracking is weakest. It was the most promising untried idea. It does not
work: it helps marginally where there is slack (m=12 +1, m=13 +2) but **regresses −4 at the
target m=14**, lands pooled **below** restart (38/72 vs 39/72), and costs 10–30× the
wall-clock. The premise is false at m=14, and the effort covariates say exactly why.

## The lever

`solve::realise_hybrid` (env `REALISE_ORDER=hybrid`). Each attempt: greedy commits the first
`n − REALISE_TAIL` turns of the **fail-first** order under the *restart engine's*
(`0009`) Gumbel-perturbed hardest-first **value** ordering; the remaining `REALISE_TAIL`
turns are handed to clingo as **one joint, feasibility-only solve** (`solve_tail`) — pinned
by the committed prefix, bag- and crossing-filtered, no `#maximize` (ADR-0003's wall). On
tail-SAT it returns the witness; on tail-UNSAT it **re-seeds the prefix** (a fresh randomized
order → a fresh prefix → a fresh tail) until `max_steps` is spent. It *composes* with `0009`:
the prefix is the restart engine.

It is deliberately **witness-only** (B semantics): a tail-UNSAT certifies only that *this
prefix* admits no completion — never the support — so it is never escalated to `Exhausted`.
The one true negative the hybrid *can* emit is a **prefix** `Exhausted` (the greedy prefix
search itself exhausting with no feasible commitment, which proves the support infeasible).
It never fired — the prefix is always internally feasible; it is the *tail* that fails.

## Result: a net loss, driven by the target

24 sparse crossing supports per m, `max_steps=300000`, `REALISE_TAIL=3`, fail-first prefix,
`temp=6`, `cap=50000`, index-aligned to the `0009` restart datasets:

| m | restart (`0009`) | hybrid | gained | regressed |
|---|---|---|---|---|
| 12 | 20/24 | **21/24** | +1 | −0 |
| 13 | 11/24 | **13/24** | +2 | −0 |
| 14 | 8/24 | **4/24** | +0 | **−4** |
| **all** | **39/72 (54.2%)** | **38/72 (52.8%)** | +3 | −4 |

The gains at m=12/13 are real (3 new feasibility witnesses where there is bag slack), but the
m=14 column — *the actual target* — is a clean −4 with **zero** gains: every support restart
realizes that the hybrid does not, and nothing the other way. Pooled, the hybrid sits below
restart. And it is slow: 5–30 min per m for 24 supports (m=13 worst at 30 min) versus
restart's ~40–100 s — 10–30×, and the comparison is already *generous* to the hybrid, which
gets the clingo tail-solves as compute that does not count against its `max_steps` budget.

## Diagnosis: at m=14 the hardness is in the prefix, not the tail

The effort covariates on the m=14 censored supports settle the mechanism. They split into two
regimes, both fatal:

- **Prefix-thrash (restarts ≈ 6, ~300k backtracks).** `300000 / 50000 = 6` per-restart caps:
  the greedy *prefix* DFS burns the **entire** step budget backtracking inside the first 11
  turns and completes a prefix only ~6 times — clingo barely runs. The 11-turn "prefix" is
  *itself* the hard near-anagram problem.
- **Tail-UNSAT churn (restarts in the hundreds–thousands).** Here the prefix commits fast but
  *every* tail is UNSAT, so the loop re-draws the whole prefix endlessly (m=13 median 325,
  max 22807 re-seeds). A wholesale prefix re-draw almost never reconstructs the *one* early
  prefix whose tail closes.

Three facts compose into the result:

1. **The "easy prefix, hard tail" decomposition does not exist at m=14.** A full game places
   `14·7 = 98` new tiles into a 98-tile bag (±2 blanks): the bag is near-exact from turn ~9
   on, so difficulty is *front-loaded*, not isolated in a 3-turn tail.
2. **Fail-first correctly commits the long/hard words early** — and this is *bag-optimal*, not
   just geometric: a long word consumes many tiles and must be laid while the bag is full. So
   the fail-first **tail** is the *least*-constrained, short, low-overlap turns — exactly the
   turns that are **not** the bottleneck. Clingo's completeness is spent where it is not
   needed.
3. **The hybrid resets globally where restart repairs locally.** On a dead tail, restart's
   full DFS backtracks the *last few* turns under a good early prefix; the hybrid throws away
   all `n−3` prefix turns and re-draws from scratch. For m=14's zero-slack residual, precise
   *local* control of turns ~9–13 is the whole game, and the wholesale re-draw destroys it.

## The counter-probe confirms it: no prefix order rescues the hybrid

If fail-first leaves clingo the easy turns, give clingo the hard turns instead — an
**easy-first** prefix (`REALISE_HYBRID_PREFIX=easyfirst`, `solve::easy_first_order`) that
commits the high-freedom turns first and defers the long/hub turns *into* the clingo tail.
It is **worse**: m=12 **20/24** (= restart, below fail-first hybrid's 21), because it
**strands the long words at a depleted bag** — a length-12 word needs a near-full bag, and
easy-first hands it the dregs. So the two axes pull the same way: fail-first is right for the
*variable* ordering (`0007`) **and** the bag balance (ADR-0003), and there is no cut order
that simultaneously (a) keeps the bag balanced and (b) gives clingo the genuinely hard turns.
Either clingo gets the easy turns (fail-first) or it gets turns it cannot bag-satisfy
(easy-first).

## What this means — restarts remain the frontier

The hybrid was the strongest remaining idea, and it is a dead end at the target for a
structural reason worth keeping: **the m=14 tail is not a separable bottleneck.** The bag
tightens too early for any "commit the bulk, solve the tail" split to isolate the hard part,
and clingo's joint multiset-cover propagation — the thing that *should* beat greedy on a
near-exact anagram — never gets to act on the turns that bind, because committing them
greedily *is* the hard problem and deferring them breaks the bag.

Two corollaries:

- **Randomized restarts (`0009`, 54.2%) stand as the realiser frontier.** The cheap
  composable levers are now exhausted on both the variable axis (`0007`/`0008`) and this
  prefix/tail-split axis.
- **The infeasibility certificate is still out of reach.** The hybrid emitted **0**
  `Exhausted` at every m (the prefix is always internally feasible; only per-prefix tails
  fail, and those do not certify the support). The remaining route to a real m≥12 `Exhausted`
  is the genuinely hard one the `0009`/handoff flagged: a *complete* tail solver under an
  *exhausted* prefix space, or a stronger clingo encoding (handoff C) — neither cheap.

`hybrid` is kept as a reproducible probe (`REALISE_ORDER=hybrid`, default fail-first prefix);
the default realiser is unchanged (fail-first, score-invariant at m≤8, predictor safe).

## Reproduce

```
for m in 12 13 14; do s=$((m*7+3));
  REALISE_ORDER=hybrid REALISE_HYBRID_PREFIX=failfirst REALISE_SEED=1 REALISE_TAIL=3 \
    REALISE_RESTART_T=6 REALISE_RESTART_CAP=50000 \
    supports 15 7 $m --crossing --sparse --samples 24 --seed $s \
    --max-attempts 500000 --max-steps 300000 \
    --dataset build/realizability/rate_hybridT3_m${m}.json
done
```

Easy-first counter-probe: same with `REALISE_HYBRID_PREFIX=easyfirst` into
`rate_hybridE3_m*.json`. Table + the m=14 prefix-thrash diagnosis:
`wolframscript -file docs/research/ordering.wl` (section 4). Data gitignored.
