# Where the ground-once grounding time actually goes — the pin constraint is 30%, the `#sum` cover is 51%, and contrib-dedup (the planned lever) is a 5% non-lever

`0012` left one tax: the ground-once tail solver's **one-time full-pool grounding** (13 s
at t=5, ~600 s for the worst t=6 tail — the single largest cost there). The handoff's Lever 1
was to factor `contrib` per anagram-class, on the theory that `contrib` is ~60–68% of the
program's facts and so dedup'ing it would cut grounding proportionally. **That theory is
wrong, for the same reason `0011`'s clasp-config lever was wrong: it mistakes a proxy
(fact count) for the cost (what gringo instantiates).** This session decomposed the
ground-once grounding directly and found the real structure — and a cheap 30% win the
fact-count view never pointed at.

## Method — peel the ground-once program apart and time gringo on each layer

`TailGround::new` now dumps its once-ground full-bag program under `REALISE_DUMP_GROUND=<dir>`
(this is the program the previous dump tool, `REALISE_DUMP_TAIL`, never captured — that one
dumps the pin/remcap-**filtered** per-call program, the exact trap behind `0011`'s "1–3%
dedup" figure). Harvested two real t=5 m=14 ground-once programs (~37 MB, ~180–197 k
candidates each, the four bingo turns + one shorter turn), then stripped one structural layer
at a time and timed `gringo` (5.8.0) on each. Numbers below are program `ground_00000.lp`
(197 359 candidates); `ground_00001.lp` (178 595) replicates every row within ~1 s.

## The decomposition (gringo real time, one t=5 ground-once tail)

| program variant | gringo | Δ vs orig | ground-program lines | peak RSS |
|---|---:|---:|---:|---:|
| **original** (ground-once as shipped in `0012`) | **13.52 s** | — | 8.83 M | 411 MB |
| factor `contrib` per anagram-class (Lever 1) | 12.87 s | **−5%** | 8.22 M | 278 MB |
| rewrite the pin constraint (this session) | **9.40 s** | **−30%** | 3.50 M | 411 MB |
| pin-rewrite **+** drop `#sum` cover (propagator) | **2.48 s** | **−82%** | 1.14 M | 134 MB |
| floor: `cand` + the `1{play}1` choice rule only | 0.85 s | −94% | 0.40 M | 90 MB |

Reading the layers as additive cost:

- **The pin constraint: ~4.1 s (30%).** `:- pin(T,P,L), play(T,C), char(T,C,P,L2), L2 != L.`
  grounds **one constraint instance per (pin-letter × candidate)**: each prefix-facing
  crossing has 26 `#external pin(T,P,·)` atoms, and for each, gringo joins `play(T,C)` over
  the **whole** candidate pool and `char(T,C,P,L2)` — ≈ 25·|pool| instances per pin position.
  On this tail that is **5.3 M ground instances — 60% of the entire ground program** (8.83 M →
  3.50 M lines when removed). It is by far the single most expensive rule, and the
  fact-breakdown view is blind to it: `char` is only 21% of the *facts*.
- **The `#sum` cover (`contrib`): ~6.9 s (51%).** Removing the `contrib` facts and the cover
  constraint drops 13.52 → 6.61 s. This is the aggregate-instantiation cost: for each of 26
  letters gringo builds one ground sum-element per candidate that uses that letter — ≈ total
  `contrib` facts ≈ 1.18 M elements.
- **Everything else — `cand` + the choice rule + `crosschar`/`cross` agreement — is ~0.85 s
  (6%).** Grounding the pool itself is nearly free.

## Why Lever 1 (factor `contrib`) is a 5% non-lever — the fact-count trap

`contrib` *is* 67.6% of the facts, and dedup is real: across the full-bag pool, distinct
contrib-vectors (letter-multisets, after removing reused overlap letters) are **0.32 of the
candidate count globally** (the same vector recurs across the four bingo turns) — a **51% cut
in the contrib fact-group** when emitted once per class with a per-candidate `inclass(T,C,K)`
map. Built that factored program and measured it: file size −38%, peak RSS −32% … and
**gringo time −5%** (13.52 → 12.87 s), ground-program size −7% (8.83 M → 8.22 M lines).

The reason is structural and decisive: the cost is the **`#sum` aggregate instantiation**, and
the aggregate has **one ground element per (candidate, letter)** regardless of whether the
underlying `contrib` facts are shared. `#sum{ Cnt,p,T : play(T,C), inclass(T,C,K),
kcontrib(K,L,Cnt) }` joins back out to exactly the same (C,L) tuple set as the unfactored
`#sum{ Cnt,p,T : play(T,C), contrib(T,C,L,Cnt) }`. Sharing the facts shrinks the *fact base*
(hence the RAM win) but not the *instantiation*. No projected/derived-atom ASP reformulation
escapes this: the aggregate is keyed per-turn (`T` is in the tuple), and per-turn contrib
dedup is only 0.66–0.76, so even a `playclass`-keyed sum saves ≤30% of elements while adding
a rule that itself grounds once per candidate. **Fact-count is not the grounding cost; the
number of ground rule/aggregate instances is. The two diverge by 6× here.** (This is the same
lesson as `0011`, one level in: there the proxy was "`#sum` is weak so solving is slow" — it
was grounding; here the proxy is "`contrib` is most of the facts so dedup wins" — it's the
aggregate.)

The factoring keeps its place as a **memory** lever (−32% RSS), which could matter if t≥7
grounding goes RAM-bound, but it does not cut grounding time and is not worth its encoding
complexity for that alone.

## The cheap win: rewrite the pin constraint through the derived `crosschar` (−30%, verdict-identical)

`crosschar(T,P,L) :- play(T,C), char(T,C,P,L)` already exists in the program and already
projects the *played* candidate's letter onto `(T,P)`. The pin constraint was redundantly
re-deriving that projection per candidate. Rewrite it to consume `crosschar`:

```
- :- pin(T,P,L), play(T,C), char(T,C,P,L2), L2 != L.   % ≈ 25·|pool| per pin position
+ :- pin(T,P,L), crosschar(T,P,L2), L2 != L.            % ≈ 26·26 per pin position
```

`crosschar(T,P,·)` takes at most 26 ground values per `(T,P)`, so the constraint now grounds
≈ 26·26 instances per pin position instead of 25·|pool|. **Verdict-identical:** exactly one
`play(T,C)` is true per turn, so `crosschar(T,P,·)` is precisely that candidate's char at `P`;
the constraint fires iff the played char ≠ the pinned letter — bit-for-bit the old semantics
(the depleted-bag/never-appears-at-P case is already short-circuited in Rust before the solve).
One-line change in `TailGround::new`. The per-call `solve_tail`/`build_program` path was never
affected — it pre-filters pins into the pool and its crossing constraint was already
`crosschar`-based; only the ground-once path carried the `play×char` form.

**Validation (verdict-identity is the safety property, `0012`):**
- `ground_once_matches_solve_tail` (tests/solve.rs) green — pins, empty-prefix-Exhausted,
  per-prefix-UNSAT-censoring, depleted-bag/blank cover.
- Per-support A/B on the t=5 m=14 sweep: every support's `outer / prefix_thrash / clingo /
  sat / unsat` line is **byte-identical** to the pre-rewrite baseline; only `clingo_time`
  moves. The grounding-dominated supports drop most (support #4: 22 calls, 14.72 → 9.18 s,
  −37%; #1: 11 calls, 14.19 → 11.93 s), the call-heavy ones least (#2: 639 calls, 38.60 →
  33.78 s — that cost is per-call *solving*, which the rewrite does not touch). Rate unchanged.

At t=6 the one-time grounding is the dominant cost (the worst tail ~600 s, `0012`), so a flat
~30% off it is the largest single saving available without new machinery, and it composes with
everything below.

## The real ceiling: a cover propagator (Lever 2), now quantified

Stacking the pin-rewrite with removing the `#sum` cover entirely (what a custom theory
propagator does — hold each candidate's contrib as a packed `[u8;26]` in Rust, maintain
running per-letter consumption as `play` atoms are decided, fail the branch when
`Σ contrib + prefix_draw − fullbag > blank_budget`) takes the same tail from **13.52 s → 2.48 s
(−82%)**, ground-program size 8.83 M → 1.14 M lines, RSS 411 → 134 MB. This removes *both* the
51% aggregate grounding *and* the per-call full-pool solving cost `0012` measured (42–270 ms,
the cost ground-once moved onto the critical path), and composes with the pin-rewrite. The
`clingo` 0.8 crate exposes the needed surface (`Control::register_propagator`, the `Propagator`
trait `init`/`propagate`/`undo`/`check`, `PropagateInit::{add_watch, solver_literal}`,
`PropagateControl::add_clause`), so it is buildable. The cover is not a plain per-letter cap —
the 2 blanks float to any letter — so the propagator's test is the deficit form
`Σ_L max(0, demand[L] − fullbag[L]) ≤ budget`, checked incrementally on partial assignments
for early pruning and fully at `check`. This is the session's high-ceiling follow-up; it must
stay verdict-identical (extend `ground_once_matches_solve_tail`, then the byte-identical
per-support A/B).

## Status / next

- **Landed:** pin-constraint rewrite (−30% one-time grounding, verdict-identical) and the
  `REALISE_DUMP_GROUND` harvest hook. Default still per-call (`REALISE_TAIL_GROUND` opt-in).
- **Dropped:** `contrib` anagram-class factoring as a grounding-time lever (measured 5%); it
  survives only as a potential memory lever for t≥7.
- **Next:** the cover propagator (−82% with the rewrite, ceiling 0.85 s) — the one lever that
  attacks the aggregate-instantiation cost the fact view kept hiding, and the only path that
  makes both the t=6 one-time grounding and the per-call solve cheap at once.

## Reproduce

```
# harvest a ground-once full-bag program (kill after a couple .lp appear):
REALISE_ORDER=hybrid REALISE_HYBRID_PREFIX=failfirst REALISE_TAIL_GROUND=1 \
  REALISE_DUMP_GROUND=/tmp/ground REALISE_SEED=1 REALISE_TAIL=5 REALISE_RESTART_T=6 \
  REALISE_RESTART_CAP=50000 ./target/release/supports 15 7 14 --crossing --sparse \
  --samples 24 --seed 101 --max-attempts 500000 --max-steps 300000 --dataset /tmp/h.json

# decompose grounding (gringo 5.8 on the dumped program):
f=/tmp/ground/ground_00000.lp
gringo $f >/dev/null                                              # original
sed 's/play(T,C), char(T,C,P,L2), L2 != L/crosschar(T,P,L2), L2 != L/' $f | gringo >/dev/null  # pin-rewrite
grep -v '^contrib(' $f | grep -v '^:- letter(L), fullbag' | gringo >/dev/null                  # cover removed
```
