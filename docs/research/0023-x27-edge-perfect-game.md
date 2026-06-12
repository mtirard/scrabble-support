# 0023 — The ×27 edge CLOSES into a perfect game: 14 bingo plays, 2 blanks, **2393**

> **STATUS: FINDING.** Closes the gate 0022 opened (which built a legal ×27 prefix
> but deferred the bag). The ×27-edge descender-slab family is **not** a dead end:
> it finalises into a **complete perfect game — exactly 14 plays, every play a
> 7-tile bingo, 98 tiles placed, 2 left in the bag, 2 blanks** — with valid CSW21
> words, the ADR-0007 layout held fixed, and every maximal run (including the 12
> incidental bigrams) a valid word. A concrete game scores **2393**, above the
> **2190** of the four-×9 "H" family (research/0021). Code:
> `src/bin/spike_x27_close.rs` (reuses `fill_closure`, `x27::Slab::blocks_for_corners`,
> the inverted validator, `premium.rs`, `words.rs`). Board: `reports/spike_x27_close.md`.
> **Feasibility-first (first close), not yet score-maximised.**

## The result

```
     0  1  2  3  4  5  6  7  8  9 10 11 12 13 14
 0   Q  U  I  Z  Z  I  F  I  C  A  T  I  O  N  S   row 0  FILL  QUIZZIFICATIONS  ×27
 1   .  M  M  .  A  .  U  .  E  F  .  N  .  A  .
 2   .  B  A  .  R  .  R  .  P  E  .  G  .  I  .
 3   .  O  M  .  A  .  L  .  H  A  .  R  .  V  .
 4   .  N  A  .  T  .  O  .  A  R  .  O  .  E  .
 5   .  A  T  .  I  .  U  .  L  I  .  O  .  T  .
 6   .  T  E  .  T  .  G  .  I  N  .  V  .  E  .
 7   B  E  S  E  E  C  H  I  N  G  N  E  S  S  .   row 7  SPINE  BESEECHINGNESS
 8   .  .  .  X  .  O  .  .  .  .  E  .  .  .  .
 9   .  .  .  P  .  R  .  .  .  .  W  .  .  .  .
10   .  .  .  L  .  D  .  .  .  .  L  .  .  .  .
11   .  .  .  O  .  U  .  .  .  .  Y  .  .  .  .
12   .  .  .  D  .  R  .  .  .  .  W  .  .  .  .
13   .  .  .  E  .  O  .  .  .  .  E  .  .  .  .
14   .  .  .  D  .  Y  .  .  .  .  D  .  .  .  .
```

| group | plays | words |
|---|---|---|
| spine + opener | P1–P2 | `BESEECHINGNESS` (opener `EECHING`, covers centre) |
| 8 top descenders | P3–P10 | singles: `ZARATITE` (4) `FURLOUGH` (6) `INGROOVE` (11) `NAIVETES` (13) · pairs: `UMBONATE`/`IMAMATES` (1–2), `CEPHALIN`/`AFEARING` (8–9) |
| ×27 fill | P11 | `QUIZZIFICATIONS` — scores **1319** in one play (base ×27) |
| 3 bottom descenders | P12–P14 | `EXPLODED` (col 3), `CORDUROY` (col 5), `NEWLYWED` (col 10) |

12 incidental bigrams (pairs at cols 1–2, 8–9, rows 1–6), all valid:
`MM BA OM NA AT TE` · `EF PE HA AR LI IN`. Blanks: 2 (one Z, one M).

## Why closure was the hard part, and how the search cracked it

The 11-play prefix and the 3 bottom descenders draw from **one** 100-tile bag (98
letters + 2 blanks); a perfect game places 98, leaving only **2 tiles + 2 blanks**
of slack. So closure is not "fill the bottom rows" — it is *anagram the entire bag
into 14 pinned/crossing words at once*. v1 (0022) chose its prefix **bag-blind**:
it overdrew the bag by 14 tiles (seven B's against a bag of two) and stranded every
scarce singleton (J/Q/X/Z/K). That prefix is not even a legal placement, let alone
closeable.

Three things made the joint problem tractable:

1. **Bag-aware end to end.** Every descender candidate is pre-filtered to be
   individually tileable against the running leftover; the 21 directly-committed
   tiles (spine 14 + fill's 7 new) are bag-screened before any slot work.
2. **Scarce-letter-first.** Fills and spines are swept in decreasing order of
   J/Q/X/Z/K content, planting the hard singletons in the two big free levers. The
   very first close rides `QUIZZIFICATIONS` — Q, two Z, X — exactly the tiles that
   stranded v1.
3. **The multiset solver does the balancing.** After (fill, spine) fix the corners,
   the residual is a multiset exact cover over 9 slots, solved by
   `fill_closure::solve_budget` (the same engine as the H family's 0020). The two
   **Descender pairs** are pre-resolved into "super-slots" — one candidate = one
   `Slab::blocks_for_corners` block (L ++ R, 14 free tiles) — so the solver keeps
   its slot-independence while the pairs' bigram coupling stays satisfied.

The 8 top descenders are pinned at **both** ends (top = fill, foot = spine) plus
bigram-coupled in pairs — ~48 of 98 tiles in doubly-pinned 8-letter words. That was
the freedom bottleneck feared going in; it turns out enough interior variety
(`blocks_for_corners` enumerates *all* interiors, not one per foot bigram) survives
to balance the bag.

## Verification

- **Independent oracle** (Wolfram, not the spike's own validator): all 25 maximal
  runs ≥2 ∈ CSW21; 98 tiles; exactly 2 blanks (Z, M) against the standard bag
  (**S = 4** — an earlier check with a mistyped `S = 2` bag spuriously reported 4
  blanks; the program was correct throughout).
- In-spike: every word re-asserted ∈ CSW21; 98 cells; ≤2 blanks; the three row-0
  TWs newly covered by the single fill play (the ×27); a defensive realised-board
  blank guard; `x27::invalid_runs` clean.
- **Deterministic**: candidate lists are sorted before solving (`blocks_for_corners`
  bucketing is HashMap-ordered), so the reported game reproduces run to run.

## Consequences and next steps

- **The perfect-game claim now holds for the ×27 family**, and at 2393 it *exceeds*
  the four-×9 "H" (2190) — though this is a **feasibility-first** close (the first
  the scarce-first sweep reaches), not a proven or searched maximum.
- **Score maximisation** is the open lever. As agreed, with closure proven the
  ADR-0007 layout can now be *freed* (separator/pair placement, richer incidental
  blocks, descending triplets) to push the total — a B&B-over-frames pass like
  `spike_perfect` (0021) is the natural mechanism. The fill alone already books
  1319; the eight low-premium interior descenders are where points are lost.
- Incidental-word **scoring** remains the deferred ADR-0004 seam (`Turn.incidental`);
  here incidentals are scored only via the engine's per-play `word_score` in the
  indicative total, not yet first-class.
