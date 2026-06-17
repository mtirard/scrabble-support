# 0031 — The width-4 descender run is a **clean negative**: freeing a DL never repays, **2916 stands**

> **STATUS: NEGATIVE (publishable).** A width-*k* descender run laid so its final column
> completes the run forms a *k*-gram **incidental** at every row — for *k*=4 a **tetragram**
> on top of the bigram/trigram a width-3 run forms (research/0029). But a 4-wide run needs 4
> consecutive descender columns, which (ADR-0007) forces **freeing one of the two row-14
> double-letter squares** (cols 3, 11) from the separator set — i.e. letting the ×27 fill
> *reuse* that descender foot instead of laying a new tile on the DL. The freed-DL sweep
> (`src/bin/spike_x27_quad.rs`, seeded at **2916**) finds **no** width-4 game that beats the
> bottom-edge record: 234,352 closure attempts, **exactly one** width-4 board closes at all,
> and it scores ≤ 2916. The 7 tetragram cross-words do not repay the freed DL. **2916 stands.**
> The `QuadSlab` kernel + width-4 gates are TDD'd and now part of the toolkit (`src/x27.rs`);
> oracle `docs/research/0031.wl` corroborates the two facts the negative rests on.

## The lever, and why it costs a DL

The bottom-edge ×27 record (research/0030, **2916**) captures *both* row-14 DLs (cols 3, 11)
as **new** fill tiles by keeping `{3,11}⊆sep`. ADR-0007 proved that with both captured the
longest descender run is 3 (cols 3 and 11 split each half of the board). A width-4 run
therefore **must free col 3 or col 11** to a descender, and the ×27 fill then *reuses* that
foot — `fill::word_score` skips the DL premium on a reused cell, so the fill loses exactly

```
27 · val(freed letter)   =  27·val(P) = 81   (free col 3)
                            27·val(Z) = 270  (free col 11)   on the maxed fill OXYPHENBUTAZONE
```

Against that cost the width-4 run offers, in its richest legal play order (left-to-right), a
**tetragram** at each of 7 rows on top of the bigram + trigram a width-3 left-to-right run
already scores. A tetragram is a 3-reused + 1-new 4-letter word at word-multiplier 1 on most
interior rows, so its *marginal* value over the trigram is roughly one extra reused face value
per row — single digits each, optimistically ~7×(low tens) across the run. The arithmetic is
plausibly break-even-to-negative before the constraints bite; the sweep settles it empirically.

## The sweep (and what makes it so tight)

`spike_x27_quad.rs` re-enumerates the bottom-edge layout with **exactly one** of {3,11} freed,
restricted to layouts that contain a width-4 quad (all runs ≤4). It reuses the
**reversed-word-slice trick** of research/0030 (kernels run over `rev8={reverse(w)}`, a placed
descender is `D=rev(R)`); the freed DL needs no special fill handling because the freed column
is a descender, already in `lay.desc`, so the fill reuses it automatically. Play order for any
contiguous run is chosen by `best_run_order`, which simulates **every permutation** of the
run's columns, scores the transient word each laid column completes (its maximal contiguous
placed run, rows 8..=14), **rejects any permutation that forms a non-CSW21 transient**, and
takes the highest-scoring legal order. (A valid tetragram does *not* imply valid sub-bigrams or
sub-trigrams, so some quads have *no* legal play order at all and are dropped.)

- **70 width-4 layouts** (35 freeing col 3, 35 freeing col 11), `MAX_SPINES=250`,
  `MAX_FINISHES=30000`, `QUAD_BUDGET=2M` (matches the proven `TRIPLE_BUDGET`), `OTHER12_UB=1350`
  (0030's value — achievable other-12 ≈ 1043 on the 2916 board + ≤~100 for a quad's tetragram
  rows ⇒ a safe ceiling), 2 blanks, seeded at **2916**.
- **B&B reached its stop** at fill 171/5921 (`ADENOHYPOPHYSES`, fill UB 1049 ≤ 2916−500−1350 =
  1066), so the search is **complete within bounds** — not truncated.
- **234,352 closure attempts, 1 closure.** Exactly one width-4 board bag-balances into a legal
  98-tile game, and it does not beat 2916. The tetragram constraint is the killer: a 4-letter
  CSW21 word must stack validly down all 6 interior rows of four adjacent descenders *and* its
  row-14 fill-top must be a tetragram *and* its feet must match a spine, leaving almost no
  bag-balancing freedom (closure rate ~4·10⁻⁶, vs ~1.4·10⁻⁵ for the width-≤3 bottom sweep — the
  same order of magnitude, so the pipeline is closing boards, just starved of feasible ones).

The single closure proves the machinery is not silently rejecting everything; the negative is
structural, not a bug.

## Why this is the end of the incidental-structure line

The fill is already the dictionary max (1508) and the ×9 finish edge is maxed for the bottom
slice (`BRACHYPINAKOIDS`, 365). The descender structure's incidental lever — bigrams (0024–28),
play-order trigrams (0029), the bottom-edge slice (0030) — is now exhausted at width 3: width 4
exists but is too rare and too costly (a forfeited DL) to ever overtake a both-DLs-captured
board. Wider runs (5, 6) would free *more* DLs for *even rarer* pentagram/hexagram-valid stacks
— strictly worse. **The incidental-structure lever bottoms out at 2916.**

## Verification

- **Kernel**: `Tetragrams` / `QuadSlab::{feet_for_top,blocks_for_corners}` /
  `quad_rows_ok_bottom` / `trigram_rows_ok_bottom` are TDD'd exactly as the 2×8/3×8 kernels
  were (7 new toy tests; 21 `x27` tests green). `best_run_order` also re-derives each accepted
  triple's order (and never rejects a valid triple, since outer-first is always legal).
- **In-spike**: every accepted board passes `board::invalid_runs` (all maximal runs ∈ CSW21),
  98 tiles, ≤2 blanks; transient gates enforced by construction + `best_run_order`'s per-row
  validity check.
- **Independent oracle** (`docs/research/0031.wl`, shares no code): recomputes the freed-DL
  costs (81 / 270) from CSW21 tile values, and independently scans CSW21 to locate *where* the
  scarcity lives — finding the fill quad-gate is **permissive** (71% of 15-letter fills admit a
  tetragram window; the maxed fill itself passes via `AZON` at cols 10..13). So the clean
  negative is **not** a fill-gate artefact: it is driven downstream (a tetragram-valid 8-row
  stack with spine-matching feet that also balances the 98-tile bag is vanishingly rare — 1
  closure in 234,352 attempts), and the lone survivor cannot overcome the forfeited DL. (There
  is no winning board to parse; the negative is the result.) Verdict **PASS**.

## What's left (deferred levers, in impact order)

1. **End-of-game rack-tile bonus** — the project scores only tiles on the board, but a perfect
   game leaves 2 tiles unplaced (100-tile bag − 98 placed), which under the end-game rule add to
   the out-player's score. A genuinely *missing* scoring term (and a small lever: which 2 tiles
   to leave). Handed off separately — the next live task.
2. **Rigour** — a proven `OTHER12_UB` and score-optimal closure (out of scope per the project's
   stated priorities).
