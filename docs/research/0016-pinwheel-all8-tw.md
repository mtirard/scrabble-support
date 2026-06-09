# 0016 — Constructive all-8-TW "pinwheel" supports: the rigid 4-frame core is un-completable, but a 3-frame seed reaches all 8 TW and realises to **1658** (> 1490)

> **STATUS: RUN — results below.** New best realised score **1658** (`reports/pinwheel1658.md`),
> beating the research/0015 best of 1490 (`reports/support358.md`) by **+168 (+11.3%)**, and —
> unlike 358's 5/8 — covering **all 8 triple-word squares** (four ×9 words). Code: `src/pinwheel.rs`,
> `sample::sample_pinwheel`, `--pinwheel` (commit of this doc). `reports/` is untracked scratch.

## The question (handoff)

research/0015 settled that the only lever on realised score is the **support**, not the fill (the
capped `#maximize` ties greedy), and that the dominant score axis is **word-multiplier coverage**
(`word_mult_sum`, std-coef 0.95) while realizability is cratered by topological density
(cyclomatic), *not* by premium coverage. The concrete bet: a support whose word-multiplier plays
cover **all 8 TW** should both score high and still fill, because each all-edge length-8 word hits
2 TW at word-mult ×9 while needing only one interior crossing — it spends the *good* axis without
touching the *bad* one. 358 already hit 5/8; the missing 3 were the target.

## The construction — a pinwheel of ×9 frame words

The 8 TW are 4 corners + 4 edge-mids (`premium::TW_TOP`). A length-≤8 word covers only **collinear**
TW, and a length-8 word spans exactly one edge half (`cols 0..7` or `7..14`), so covering 8 TW with
short words **requires four edge "frame" words**, pinwheeled so each corner/mid is claimed once
(`src/pinwheel.rs::all8_frame_core`):

- Top `(0,0)→(0,7)` H · Right `(0,14)→(7,14)` V · Bottom `(14,7)→(14,14)` H · Left `(7,0)→(14,0)` V

Each frame = 7 new tiles + 1 reused overlap (its single crossing), placed on a **non-TW** cell so
the reused tile — which `word_mult`/`score` ignore — doesn't waste a triple. Each frame crosses an
interior **spoke** that reaches the board edge at the overlap cell; spokes tie to the centre through
the opener and a central column word. Ten plays, all 8 TW as new tiles, cyclomatic ~0 (a tree).

## Finding 1 — the rigid 4-frame core is **un-completable to m=14** (exhaustive proof)

`src/pinwheel.rs::probe::probe_extension_to_m` runs an exhaustive 50 M-node DFS from the 10-play
`all8_frame_core` over the clean-crossing move set (`generate_crossing_moves`). Result: **deepest
reachable depth = 13**, budget barely touched — there is *no* clean-crossing extension to the 14th
play. The cause is geometric, not a search artifact:

- The four edge frames need four perpendicular feeders (top/bottom→vertical, left/right→horizontal),
  and feeding the left/right frames with a *length-8 single-overlap* word forces an inner crossing
  at col 7 (a "central" vertical word), because col 7 is the nearest column 7 cells from the edge.
- Feeders therefore sit at cols {0,4,7,10,14} and rows {0,4,7,10,14}: a tic-tac-toe whose interior
  pockets are 3×3. Every line is chopped into runs of ≤6 cells — **below the 7 a clean play needs** —
  and the no-incidental-adjacency rule (`generate_crossing_moves`) kills any window that brushes a
  parallel neighbour. So the seed maxes out at 13 plays.

A greedy TW-attracted growth probe (`probe_max_tw_coverage`, 20 k attempts) independently plateaus:
7259 full supports, **max TW = 7, zero 8s** — 8-TW is qualitatively past where greedy growth reaches.

## Finding 2 — a 3-frame seed *does* complete, and its fillers recover the 8th TW anyway

Drop the **left frame + west spoke** → `core_blocks`: 8 plays covering **6 TW** via three ×9 frames
(cyclomatic 1). This frees the board's left half, and `probe_3frame_extension` confirms it extends
to m=14 immediately (deepest 14, 80 M budget essentially untouched). `sample::sample_pinwheel` seeds
this core and lets the randomised crossing-family DFS fill the remaining `m−8` plays.

The payoff: because the left half is open, the **sampler fillers organically lay a left-edge ×9
word** (a col-0 word through `(7,0)`+`(14,0)`) that the *rigid* left frame could not complete — a
*different geometric configuration* of the same TW pair. So completions land at **7–8 TW**, and the
top candidates are all-8-TW after all. All-8-TW is reachable in 14 clean plays; it just isn't
reachable as the symmetric four-frame pinwheel.

## Method

```
# Seed the 3-frame core, fill to m=14, rank candidates by upper_bound; realise the i-th best.
REALISE_ORDER=hybrid cargo run --release -- 15 7 14 --pinwheel --samples 200 --seed 1 \
    --only <i> --report-json reports/pinwheel_<i>.json --best-score --cap 300
python3 docs/research/render_report.py reports/pinwheel_<i>.json > reports/pinwheel<i>.md
```

Pool (seed 1, 200 distinct supports in 245 attempts, 79 s): `upper_bound` 2135–**2302** (vs 358's
2003), TW 7–8 (mean 7.0), DW 5–8, cyclomatic 1–6, longest 9–11. The `--pinwheel` path forces the
Crossing family and ranks by the analytic ceiling so `--only i` drills the i-th-best candidate.

## Results — 6 / 8 of the top candidates realise; best **1658**, all 8 TW

The 8 highest-`upper_bound` candidates, `REALISE_ORDER=hybrid` (research/0013 tail, built for hard
m=14), `--best-score --cap 300`, 1 M-step budget each:

| `--only` | upper_bound | cyclomatic | feasibility | optimized | TW |
|--:|--:|--:|--:|--:|--:|
| 0 | 2302 | 1 | 1586 | 1607 | 8 |
| 1 | 2299 | 3 | 1652 | 1652 | 8 |
| 2 | 2289 | 3 | 1582 | 1582 | 8 |
| 3 | 2288 | 1 | 1648 | 1648 | 8 |
| 4 | 2287 | 3 | 1514 | 1553 | 8 |
| **5** | 2280 | 2 | 1627 | **1658** | **8** |
| 6 | ≤2280 | — | — | BudgetHit | — |
| 7 | ≤2280 | — | — | BudgetHit | — |

**6 / 8 realised** (two censored as `BudgetHit` at the 1 M-step cap — not proven unrealizable) — well
above the "expect a low hit-rate" prior, vindicating research/0015's claim that premium-dense
supports realize fine; it's *density* (cyclomatic), not coverage, that hurts, and these are
near-trees. The winner (`--only 5`, `reports/pinwheel1658.md`) lays four ×9 words — LIXIVIAL `(7,0)`
248, HANDKNIT `(14,7)` 239, BROWSERS `(0,0)` 203, BOVINELY `(0,14)` 203 — for **893 points from the
frames alone**, vs 358's two ×9 words (TSADDIQS 239 + FAVOURER 185 = 424). That ~+469 of frame
word-multiplier is exactly the `word_mult_sum` lever 0015 named, partially eroded by lexical tax
(ceiling 2280 → realised 1658 is a ~27% tax, in line with 0015's ~21–30%).

Two notes that *refine* 0015's side-finding: (1) the capped `#maximize` here **did** beat greedy on
3 of the 6 realised supports (`--only 0` +21, `--only 4` +39, `--only 5` +31) and tied on the other
3 — so the optimiser is not uniformly redundant; on supports whose greedy value ordering misses the
pool optimum it recovers tens of points. (2) cyclomatic did not gate *realizability* in this small
sample (1-, 2-, and 3-loop supports all filled; the two budget-hits are not the densest), and score
is fill-variance, not a clean function of cyclomatic here (1582–1652 across the cyc-3 supports).

## Conclusion

The handoff's bet pays off, with a twist. **All 8 TW are coverable in a 14-play clean-crossing
support, and such a support realises to 1658 — a new best, +168 over 1490 — with four ×9 words.**
But the *symmetric four-frame pinwheel* that motivated it is geometrically un-completable (proven);
the working route is a **3-frame seed whose free side lets the sampler complete the fourth ×9 word
in a non-frame configuration**. The result re-confirms research/0015's leverage thesis end-to-end:
maximise word-multiplier coverage (here four ×9), keep the topology a near-tree, and the dictionary
fills it.

### Carried forward

- Only the top-4 by `upper_bound` were realised; the pool has 200 candidates to ≈2302 ceiling, and
  the realise rate is high — a wider sweep (more `--only`, more seeds) likely pushes past 1658.
- The 3-frame seed is one orientation (top/right/bottom frames). The three other rotations, and
  diagonal frame choices, are unexplored and may admit higher-`upper_bound` completions.
- A length-15 edge word covers 3 TW at ×27 (handoff's deferred "v2"); still ~8 crossings each, but
  with the 3-frame trick (open one side) its completability is now worth a probe.
