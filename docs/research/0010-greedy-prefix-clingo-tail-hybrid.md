# The greedy-prefix → clingo-tail hybrid: tail size is everything — t=5 beats restart by +6 at m=14, but clingo's UNSAT cost is the wall

`0009` left the m≥12 frontier with randomized restarts at **54.2%** and one open lever:
the **greedy-prefix → clingo-tail hybrid** (handoff B). Greedy is "flawless through the
high-freedom bulk"; only the **tail** — the near-exact anagram of the *remaining* tiles —
thrashes. So commit the first turns greedily and hand the bag-depleted residual to a
*complete* joint solver (clingo). The result is **not** the marginal/negative one the first
cut suggested: with a small tail it loses, but the failure is a **tail-size artifact**, and
once the tail is big enough to contain the bag-coordination zone the hybrid **wins decisively
at the target** — m=14 jumps to **14/24 (58%)** vs restart's 8/24 (33%), +6. The catch is
that the winning tail size is exactly where clingo's weak multiset-cover propagation becomes
the bottleneck (per-call UNSAT 1–10ms at t=3 → 100–450ms at t=5 → seconds at t=6, intractable).
**The hybrid works at m=14 if clingo can keep up; right now it can't** — which makes
optimizing clingo (handoff C) the clear next priority, not a side quest.

## The lever

`solve::realise_hybrid` (env `REALISE_ORDER=hybrid`). Each attempt: greedy commits the first
`n − REALISE_TAIL` turns of the **fail-first** order under the `0009` restart engine's
Gumbel-perturbed hardest-first **value** ordering; the remaining `REALISE_TAIL` turns go to
clingo as **one joint, feasibility-only solve** (`solve_tail`) — pinned by the committed
prefix, **bag- and crossing-filtered** (a *sound* filter: drop only words whose new-tile
demand alone overflows the residual bag beyond the blank budget — never the low-scoring
leftover words the tail needs, ADR-0003), no `#maximize` (ADR-0003's wall). Tail-SAT → the
witness; tail-UNSAT → **re-seed the prefix** (fresh randomized order → fresh prefix → fresh
tail) until `max_steps`. It composes with `0009`: the prefix *is* the restart engine.

Witness-only (B semantics): a tail-UNSAT certifies only that *this prefix* admits no
completion, never the support, so it is never escalated to `Exhausted`. The one true negative
it *can* emit is a **prefix** `Exhausted` (the greedy prefix search itself exhausting) — which
never fired: the prefix is always internally feasible; it is the *tail* that fails.

## The headline: tail size decides everything (m=14)

Sweeping `REALISE_TAIL` at m=14 (24 sparse crossing supports, `max_steps=300000`, fail-first
prefix, `temp=6`, `cap=50000`, index-aligned to the `0009` restart set, baseline restart =
8/24):

| tail `t` | m=14 realized | clingo UNSAT / call | what's happening |
|---|---|---|---|
| 3 | 4/24 | ~1–10 ms (max 167 ms) | clingo trivial but **search-bound** — loses |
| **5** | **14/24** | ~100–450 ms (max 6.7 s) | **clingo-bound but wins +6** |
| 6 | — | seconds / call | intractable (killed at >1.5 h) |

At **t=3** the cut is too late: the bag-coordination zone (the last ~5 turns that must jointly
anagram the residual) is *split* — turns 9,10,11 are frozen in the greedy prefix and only
12,13,14 reach clingo. So `sat=0` across **thousands** of prefix re-draws on the censored
supports: clingo correctly, quickly proves each tiny tail infeasible, but the feasible region
needs turns 9–14 coordinated *together*, which the t=3 hybrid never does (restart, which
backtracks 9–14 jointly, finds it — hence restart > hybrid at t=3). At **t=5** clingo owns
enough of the zone to solve the joint cover, and the witnesses appear: 14 supports realize,
several only after hundreds–thousands of clingo calls (e.g. one at 2871 calls / 618 s, one at
1129 calls / 145 s).

The smaller-m, t=3 picture (where there is bag slack, so even the split cut helps a little):

| m | restart | hybrid t=3 | Δ |
|---|---|---|---|
| 12 | 20/24 | 21/24 | +1 |
| 13 | 11/24 | 13/24 | +2 |
| 14 | 8/24 | 4/24 | −4 |

The −4 at t=3 is the artifact above; the t=5 sweep is what matters at the target.

## Where the time goes (inner-loop instrumentation, `REALISE_HYBRID_STATS=1`)

Per-support the outer loop breaks into two failure regimes (the stats line reports
`outer`, `prefix_thrash`, `clingo` calls, `sat/unsat`, and the clingo-vs-greedy time split):

- **Prefix-thrash** — greedy cannot even *commit* the prefix within the 50k per-restart cap:
  exactly 6 cap-hits (`6·50k = 300k`), **clingo never runs** (`clingo=0`). The `n−t`-turn
  prefix is itself hard at m=14 (the bag is near-exact from turn ~9).
- **Tail-UNSAT churn** — the prefix commits fast, clingo rejects the tail, re-draw, repeat
  hundreds–thousands of times, never a SAT. At t=3 each UNSAT is ~ms so this is cheap-but-
  fruitless; **at t=5 each UNSAT is 100–450 ms**, so one churning support spends **1725 s** in
  clingo (5461 calls). This is the cost wall, and it is *clingo*, not greedy.

So the decisive, measured fact: **clingo returns UNSAT correctly and the cost scales with
tail size** — the near-exact multiset cover barely propagates through the per-letter
`#sum ≤ bag+blanks` constraint until most words are chosen, so a 5–6-turn tail is where clingo
starts to hurt. This is precisely handoff C's hypothesis (weak propagation on the tile cover).

## The counter-probe: easy-first is worse (no prefix order rescues the *small* tail)

To give clingo the geometrically-hard turns at t=3, an **easy-first** prefix
(`REALISE_HYBRID_PREFIX=easyfirst`, `solve::easy_first_order`) defers the long/hub turns into
the tail. It is **worse** (m=12 20/24, = restart, below fail-first hybrid's 21): it **strands
the long words at a depleted bag** — a length-12 word needs a near-full bag, and easy-first
hands it the dregs. So fail-first is right on *both* axes — variable ordering (`0007`) **and**
bag balance (ADR-0003) — and the way to give clingo more of the problem is a **bigger tail**,
not a different prefix order. (The bigger tail keeps fail-first's bag-optimal long-words-first
prefix and simply hands clingo the last `t` bag-tight turns.)

## What this means — clingo first, then the residual-feasibility features

The hybrid is **not** a dead end: at m=14 with `t=5` it is the **best realization result in
the project** (58% vs restart's 33%). It is bottlenecked on exactly one thing — clingo's
per-call UNSAT latency on the joint near-exact tile cover, which is what makes `t≥5`
expensive and `t=6` intractable. Two converging, complementary levers:

1. **Optimize clingo (handoff C) — the priority.** Make UNSAT on the 5–6-turn tail fast and
   `t=5/6` become affordable, which is where the hybrid wins big; it may also finally yield a
   real m≥12 **infeasibility certificate** (a fast complete tail solver is the missing piece).
   Levers cheapest-first: clasp configuration/portfolio (`--configuration`,
   `--heuristic=Domain`, aggressive restarts); a **stronger, propagating tile-cover encoding**
   (redundant constraints / symmetry breaking on the multiset cover); a custom **theory
   propagator** on the `#sum` cover (the real ceiling). The t=3↔t=5 latency curve (≈30–100×
   per added tail turn) is the benchmark to beat.
2. **Residual-feasibility features (the predictor).** Every clingo tail call is a *free
   labeled example* `(residual-bag, plays-to-fill) → SAT/UNSAT` — thousands per support. Two
   payoffs: (a) learn *which* bag-residual features drive tail-(in)feasibility — a learned
   version of ADR-0005's hand-designed "bag-balance margin" inner feature, feeding the mission;
   (b) **steer the greedy value ordering toward completable residuals** (and prune doomed
   prefixes before the now-expensive clingo call — worthwhile once UNSAT costs 100 ms, not
   1 ms). The steering use is the high-value one; the prune is a speed bonus.

Sequencing: **clingo first.** A faster clingo enlarges the affordable tail (more realized
supports = more positive labels) *and* makes the feature-prune worth its weight, so it
strictly improves the standing for the feature work; the reverse is not true. The risk is real
(encoding/propagator work is the hard kind), but the t=5 result quantifies the prize: the
hybrid already clears restart by +6 at the target and is held back by clingo alone.

`hybrid` is kept as a reproducible probe (`REALISE_ORDER=hybrid`, default fail-first prefix,
`REALISE_TAIL` the key knob); the default realiser is unchanged (fail-first, score-invariant
at m≤8, predictor safe).

## Reproduce

```
# tail-size sweep at the target (t=5 is the winner; t=6 is intractable pre-C):
for t in 3 5; do
  REALISE_ORDER=hybrid REALISE_HYBRID_PREFIX=failfirst REALISE_HYBRID_STATS=1 \
    REALISE_SEED=1 REALISE_TAIL=$t REALISE_RESTART_T=6 REALISE_RESTART_CAP=50000 \
    supports 15 7 14 --crossing --sparse --samples 24 --seed 101 \
    --max-attempts 500000 --max-steps 300000 \
    --dataset build/realizability/rate_hybridT${t}_m14.json
done
```

`REALISE_HYBRID_STATS=1` prints the per-support inner-loop breakdown (outer iterations,
prefix-thrash count, clingo calls, SAT/UNSAT, and the clingo-vs-greedy time split) **without**
the millions-of-lines greedy per-step trace that `REALISE_TRACE` would emit. m=12/13 t=3 and
the easy-first counter-probe: vary `m`, `REALISE_TAIL`, `REALISE_HYBRID_PREFIX`. Table +
diagnosis: `wolframscript -file docs/research/ordering.wl` (section 4). Data gitignored.
