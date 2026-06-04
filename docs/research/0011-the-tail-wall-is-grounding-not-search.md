# The hybrid tail wall is gringo **grounding**, not clasp search — handoff C was aiming at the wrong target

`0010` measured the greedy-prefix → clingo-tail hybrid winning at m=14 (`t=5`: 14/24 vs
restart's 8/24) but bottlenecked on "clingo's per-call UNSAT latency on the near-exact tile
cover" — and attributed that latency to **weak `#sum ≤ bag+blanks` propagation** (ADR-0002/0003),
making a "stronger propagating encoding" or a "custom theory propagator" the planned fix
(handoff C levers ii/iii). **That diagnosis is wrong.** The per-call cost is **grounding**
(gringo expanding the huge bingo-turn candidate pool), not search. clasp proves every one of
these tails SAT/UNSAT in **~0 ms**; the 100–450 ms `0010` saw is gringo, every call, from
scratch. This redirects handoff C entirely.

## How it was measured

`solve_tail` now dumps each generated tail program under `REALISE_DUMP_TAIL=<dir>`
(`src/solve.rs`). Harvested **2064** real `t=5` m=14 tail programs from the `0010` recipe
(seed 101, the same 24 sparse crossing supports), then split grounding vs solving offline with
the clingo 5.8 CLI two ways: clingo's own `Time : T (Solving: S …)` line (grounding ≈ `T − S`),
and a direct `gringo file | clasp` pipe.

## The evidence — solving is ~0, grounding is ~everything

Over **251** harvested tails (a stable snapshot, `/tmp/set1`):

| metric | value |
|---|---|
| Σ total clingo `Time` | **43.57 s** |
| Σ clasp `Solving` | **0.03 s** |
| **grounding (Time − Solving)** | **43.54 s (100%)** |

Every instance — *including the slowest (0.80 s)* — reports `Solving: 0.00s … Unsat: 0.00s`.
Direct pipe confirms it: `tail_00000` grounds in **0.15 s**, clasp solves in **0.00 s**;
`tail_00003` 0.28 s / 0.02 s. The verdict (SAT/UNSAT) is decided instantly once ground.

**clasp configuration is therefore a no-op.** Sweeping `--configuration=crafty/trendy` and
`--sat-prepro=2` over the 8 slowest tails changed nothing (solving was already 0; `sat-prepro`
runs *after* grounding). Handoff C lever (i) is dead on these instances.

## Where the grounding time goes — the bingo-turn pool

Fact-type breakdown of a typical 34 386-line program: `contrib` **60%**, `char` 19%,
`score` 10%, `cand` 10%. Grounding cost is **linear in the candidate count**, dominated by one
turn — the 7-letter bingo turn carries 3 000–22 000 candidates after bag/pin filtering, the
others a few hundred. Capping that pool confirms the linearity (`tail_00015`, 22 019 cands):

| pool cap | candidates | gringo time |
|---|---|---|
| none | 22 019 | 965 ms |
| 2000 | 4 053 | 181 ms |
| 1000 | 2 053 | 98 ms |
| 500 | 1 053 | 51 ms |
| 100 | 253 | 17 ms |

gringo expands `cand/contrib/char` for every candidate and builds the `#sum` aggregate
elements over all of them, **from scratch on every `solve_tail` call** — and the depleted-bag
tail re-draws the prefix (hence re-grounds) hundreds–thousands of times per support. The
`REALISE_HYBRID_STATS` "clingo_time" wraps `build_program + ctl.add + ground + solve`; it was
read as search cost, but it is ~all grounding. One churn support in this run: **639 calls, all
UNSAT, 128.8 s in "clingo", greedy only 9.7 s** — i.e. 128 s of *re-grounding the same tail*.

Two non-levers, ruled out:
- **Candidate dedup** by (letter-multiset, crossing-char vector) — feasibility-equivalent
  words collapse, but only **1–3%** do (the bingo pool is genuinely distinct words). Not a lever.
- **clasp portfolio / heuristic** — solving is already 0 ms.

## What this means — the handoff C levers, re-aimed

- **(i) clasp config/portfolio:** dead. Solving is 0 ms.
- **(ii) "stronger *propagating* encoding":** mis-framed. Propagation is not the bottleneck; a
  **smaller** encoding (fewer ground facts) is. Concretely landed this session: **drop the
  `score` facts in feasibility mode** — they are read only by the absent `#maximize`, pure
  grounding waste. Measured **9%** off grounding over a 40-tail sample, exact (verdict-identical),
  zero risk. (`build_program` now emits `score` only when `maximize`.)
- **(iii) custom theory propagator:** would help only if *search* were the cost — it isn't. But
  a propagator is still interesting for a different reason: it could **remove the `#sum` cover
  from the grounding entirely** (enforce the per-letter `≤ bag+blanks` cover in Rust/C and never
  emit `contrib`), attacking grounding, not propagation. A grounding lever wearing lever (iii)'s
  clothes.

### The real fix (next): ground once per support, vary the rest by assumption

The dominant waste is re-grounding **invariant structure**. Within one support's hundreds–
thousands of prefix attempts the tail's `cand/contrib/char` are fixed; only two things change
per call — the **pins** (committed parent crossing letters) and the **bag residual**
(`remcap`/`budget`). The clingo crate exposes `assign_external` / `release_external` and
`solve(mode, &assumptions)`. Ground the tail's full structure **once per support** with the
full bag, encode pin letters as `#external pin(T,P,L)` and the prefix's per-letter consumption
as assumable unit externals folded into the `#sum`, then each of the thousands of re-solves is
solving-only (~0 ms). This converts `O(calls × grounding)` → `O(grounding + calls × ~0)`: the
128 s churn support collapses to ~seconds, and — the actual win condition — **`t=6` becomes
tractable** (one larger one-time grounding, then cheap solves, instead of thousands of bigger
re-groundings). It is **verdict-identical** to today, so it needs only a verdict+speed check on
the harvested set, *not* an expensive m=14 rate re-run. This is the priority next step.

**Implemented and measured in `0012`** (`solve::TailGround`, `REALISE_TAIL_GROUND=1`). The
verdict-identity holds (rate unchanged at 14/24) and the churn supports win 3–7× (the worst,
1725 s, → 237 s). Two corrections to the hope above: re-solves are *not* near-free — keeping
the full pool moves ~40 ms/call of clasp work onto the critical path (which is *where the
deferred clasp levers can now finally help*); and the one-time full-pool grounding (13–43 s)
taxes quick-realized supports. See `0012`.

## Reproduce

```
# harvest real t=5 tails (kill once enough .lp accumulate):
REALISE_ORDER=hybrid REALISE_HYBRID_PREFIX=failfirst REALISE_DUMP_TAIL=/tmp/tails \
  REALISE_SEED=1 REALISE_TAIL=5 REALISE_RESTART_T=6 REALISE_RESTART_CAP=50000 \
  ./target/release/supports 15 7 14 --crossing --sparse --samples 24 --seed 101 \
  --max-attempts 500000 --max-steps 300000 --dataset /tmp/rate_harvest.json

# grounding vs solving over the harvest (clingo's own Time/Solving split):
for f in /tmp/tails/*.lp; do clingo -q --models=1 "$f" | grep '^Time'; done
# -> every line: "Solving: 0.00s"; Σ(Time−Solving) ≈ 100% of Σ Time.
```
