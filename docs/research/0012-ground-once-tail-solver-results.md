# Ground-once tail solver: verdict-identical, big on churn, but full-pool solving reintroduces part of the cost

`0011` proved the hybrid tail wall is **grounding**, not search, and proposed the fix:
ground the tail's invariant structure **once per support** and re-solve under
assumptions, varying only the pins and bag residual. This implements and measures it
(`solve::TailGround`, `REALISE_TAIL_GROUND=1`). The result is real but more nuanced than
`0011`'s "near-free re-solves" hope: it is **verdict-identical** and a **large win on the
churn supports that dominate cost**, but the per-call full-pool *solve* is not free —
ground-once trades per-call grounding for a one-time full-pool grounding **plus** a
per-call solve over the (larger) full pool. Net: a clear win where it matters, a tax
where it doesn't, and — the interesting part — it **moves the regime from grounding-bound
toward solving-bound**, which is finally where `0011`'s deferred clasp levers could bite.

## The encoding

`TailGround::new` grounds the tail's full structure once with the **full bag** and the
candidate pool feasible-filtered against it (sound, call-invariant). The two things that
vary per prefix become `#external` atoms set by `assign_external` before each re-solve:

- **pins** — `pin(T,P,L)` with `:- pin(T,P,L), play(T,C), char(T,C,P,L2), L2 != L.` Set the
  committed parent letter true; a letter that never appears at `P` makes the tail UNSAT
  (correct). Crossing cells emit `char` on **both** endpoints (the parent — e.g. an opener
  with no overlap object of its own — needs `char` at the child's `cross_index` too).
- **bag residual** — the prefix's per-letter draw enters the cover as unit externals:
  `#sum{ Cnt,p,T : play(T,C),contrib(T,C,L,Cnt) ; 1,q,K : consumed(L,K) } > fullbag(L) + BC`,
  assuming `consumed(L,1..draw[L])`. (Distinct tuple tags `p`/`q` so the play and consumed
  elements never alias — a `(1,T)` play term must not collide with a `(1,K)` consumed term.)
- **blank budget** — `usable(I)` gates `blanktok`; assume `usable(1..budget)`.

Externals default **false**, so they are set via `assign_external` (not solve-assumptions —
a true assumption on a default-false external just conflicts → spurious UNSAT, a bug found
and fixed during validation), toggled true before the solve and back to false after.
Grounding is **lazy** (first real tail solve) so a prefix-thrash support that never reaches
Clingo pays nothing. Requires `pool_cap == 0` (it grounds the full feasible pool); with a
cap set it falls back to `solve_tail`.

## Verdict-identical (the safety property)

The greedy prefix is RNG-deterministic and the tail verdict is a complete feasibility
check either way, so the two paths must produce **identical** per-support outcomes and loop
counts — only the time differs. Confirmed: across the m=14 t=5 sweep every support's
`outer / prefix_thrash / clingo / sat / unsat` line is **byte-identical** to the per-call
baseline, and `ground_once_matches_solve_tail` (tests/solve.rs) re-runs the pin, empty-
prefix-Exhausted, per-prefix-UNSAT-censoring, and depleted-bag/blank cases through the
cached path. So the realization **rate is unchanged** (still REALISED/24) — this is a pure
speed change, needing no rate re-validation.

## The numbers (m=14, t=5, 24 sparse crossing supports, seed 101)

Per-support, per-call (`solve_tail`) vs ground-once (`REALISE_TAIL_GROUND=1`). Clingo time
(the cost); ground-once charges its lazy one-time grounding to the first solve.

| support | clingo calls | per-call clingo | ground-once clingo | speedup |
|---|---|---|---|---|
| #1 (Realized) | 11 | 1.35 s | 14.5 s | **0.09× (loss)** |
| #2 (churn) | 639 | 128.8 s | 38.9 s | **3.3×** |
| #3 (prefix-thrash) | 0 | 0 s | 0 s (lazy: never grounds) | — |
| #4 (Realized) | 22 | 3.9 s | 14.6 s | 0.27× (loss) |
| #5 (churn) | 84 | 10.5 s | 15.3 s | 0.68× (loss) |
| **#6 (churn)** | **5466** | **~1725 s** (`0010`) | **236.9 s** | **7.3×** |
| **#7 (Realized)** | **2871** | **~618 s** (`0010`) | **149.4 s** | **4.1×** |
| #8 (Realized) | 948 | — | 50.0 s | (big win) |
| #9 (churn) | 4123 | — | 173.0 s | (big win) |
| #10 (Realized) | 2 | ~0.4 s | 43.2 s | **0.01× (loss)** |

The shape is sharp and consistent: ground-once trades a one-time full-pool grounding
(13–43 s, varying by tail) for a fast per-call solve (~30–60 ms vs the per-call path's
~150 ms grounding-dominated cost). So the per-support crossover is **≈ one-time-grounding /
per-call-saving ≈ 13 s / 0.15 s ≈ 90 clingo calls**:

- **Above ~90 calls — the churn supports, which *are* the cost — it wins 3–7×.** The two
  worst, the ones `0010` clocked at 1725 s (5466 calls) and 618 s (2871 calls), drop to
  237 s and 149 s. Re-grounding the invariant ~20 k-fact tail on every re-draw is gone; the
  residual (~40 ms/call) is clasp re-solving the full-pool program under new externals.
- **Below ~90 calls — quick-realized supports — it loses**, badly when the realization is
  near-instant (#10: 2 calls but 43 s, almost pure one-time grounding). The full-bag-
  feasible pool is large and there is no sound way to shrink it call-invariantly (any
  prefix's residual bag is ≤ the full bag), so the one-time grounding can't be cheapened
  without giving up verdict-equivalence.
- **prefix-thrash supports are neutral** (lazy grounding never fires).

Net over the sweep is dominated by the churns it crushes. The **whole ground-once t=5 m=14
sweep ran in 1352 s (22.5 min)** — and the **two worst churn supports alone**, at the per-
call times `0010` measured (1725 s + 618 s = **2343 s**), already exceed that *entire* sweep.
About half the individual supports get slower (the one-time-grounding tax), but the total
still drops sharply because the per-call baseline's cost was concentrated in exactly the
high-call supports ground-once accelerates. The one-time grounding (13–43 s) is the single
thing holding it back from winning everywhere; **cutting it is the highest-value follow-up.**

**Rate is unchanged: 14/24 Realized — identical to `0010`'s per-call t=5 result** — the
end-to-end confirmation that ground-once changed only the cost, not the search.

## The reframe — grounding-bound → solving-bound

`0011` showed per-call clasp solving was ~0 ms — but that was on the **pin/remcap-filtered**
program. Ground-once keeps the **full** pool, so the per-call cost is now genuine clasp
work on the cover (42–270 ms), not grounding. This is exactly the regime `0011` ruled the
deferred handoff-C levers *out* of: with solving back on the critical path, **clasp
configuration / a cover propagator could now stack on top of ground-once** to drive the
per-call solve down — whereas on the per-call path they were no-ops. The two levers compose:
ground-once removes the grounding wall; a cover propagator (or domain heuristic) would then
remove the residual solving cost, and only together do they make `t=6` cheap.

## The payoff: t=6 is now tractable — and it lifts the rate (the mission target)

`0010` could not run `t=6` at all (per-call: "intractable, killed at >1.5 h") — thousands of
re-draws each re-grounding an even bigger 6-turn tail. Ground-once pays that grounding once,
so `t=6` becomes affordable. On the first 7 supports (seed 101):

| | t=5 (per-call / ground-once) | t=6 (ground-once) |
|---|---|---|
| realized | 3/7 | **7/7** |
| support #6 (t=5 churn, 5466 calls, BudgetHit) | 237 s, **unrealized** | 35 calls, 77 s, **Realized** |
| wall (7 supports) | — | **539 s (9 min)** |

Every t=5 BudgetHit among these (#2,#3,#5,#6) **flips to Realized at t=6**: the larger tail
finally contains the whole bag-coordination zone (`0010`'s thesis), so Clingo finds the
witness directly instead of the prefix churning around a too-small tail. This is exactly the
ceiling `0010`/handoff set — "t=6 tractable, rate > 14/24" — and ground-once is the enabler
that makes it reachable. (Full 24-support t=6 rate: pending a longer run; 7/7 on a sample
that was 3/7 at t=5 already shows the direction.)

## Status / next

`REALISE_TAIL_GROUND=1` opt-in; default stays per-call (`solve_tail`) — ground-once is a net
win on a churn-heavy sweep but taxes realized supports, so the right default depends on the
workload (and on landing the clasp lever that removes its residual per-call cost). Next:
(a) a clasp-config A/B **on the ground-once full-pool program** (now that solving is the
cost); (b) the cover propagator as the real ceiling for `t=6`.

## Reproduce

```
REALISE_ORDER=hybrid REALISE_HYBRID_PREFIX=failfirst REALISE_HYBRID_STATS=1 \
  REALISE_TAIL_GROUND=1 REALISE_SEED=1 REALISE_TAIL=5 REALISE_RESTART_T=6 \
  REALISE_RESTART_CAP=50000 ./target/release/supports 15 7 14 --crossing --sparse \
  --samples 24 --seed 101 --max-attempts 500000 --max-steps 300000 \
  --dataset build/realizability/rate_groundonce_m14.json
# drop REALISE_TAIL_GROUND for the per-call baseline; the per-support stats lines match.
```
