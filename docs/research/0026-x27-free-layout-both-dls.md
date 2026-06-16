# 0026 — Freeing the column layout to capture **both** row-0 DLs lifts the ×27 perfect game from 2660 to **2783**

> **STATUS: FINDING.** 0024/0025 froze the separator set at `{3,5,10,12}`, so the
> ×27 fill placed a NEW tile on the col-3 DL (scored ×27) but **reused** the col-11
> DL from a descender top (scored ×1). That made 0024's "legal fill ≤ 1265" a
> **layout-conditional** ceiling — `fill_play_ub` counted only one DL. This pass
> **frees the layout**: sweeping separator sets with `{3,11} ⊆ sep` puts **both**
> DLs on fill-NEW tiles, so the fill score becomes
> `27·(Σ + value@3 + value@11) − 27·Σ(over-bag) + 50` and can **exceed 1265**. The
> score-maximised **sequence-legal** ×27+×9 perfect game is now **2783**
> (`VENTRILOQUIZING` ×27 fill / `UNTHRIFTYHEADS` spine / `POLYCARBOXYLATE` ×9
> finish), up **+123** on 0025's 2660; the fill alone books **1346** — the old 1265
> ceiling broken by a `Z` on the col-11 DL (×54 instead of ×1). The record's margin
> over the four-×9 "H" family (2190, 0021) widens from 470 to **593**. Code:
> `src/bin/spike_x27_layout.rs`. Board: `reports/spike_x27_layout.md`. Oracle:
> `docs/research/0026.wl` (PASS).

## The result (sequence-legal, 2783)

```
     0  1  2  3  4  5  6  7  8  9 10 11 12 13 14
 0   V  E  N  T  R  I  L  O  Q  U  I  Z  I  N  G   row 0  FILL   VENTRILOQUIZING  ×27
 1   .  M  O  .  E  .  A  .  U  .  N  .  M  E  .
 2   .  B  O  .  J  .  N  .  I  .  F  .  P  A  .
 3   .  O  K  .  E  .  G  .  D  .  E  .  A  R  .
 4   .  L  I  .  C  .  l  .  D  .  R  .  I  N  .   blanks: l(4,6) in *AU**l*, y(7,8) in the spine
 5   .  D  E  .  T  .  A  .  I  .  I  .  R  E  .
 6   .  E  S  .  O  .  U  .  T  .  A  .  E  S  .
 7   U  N  T  H  R  I  F  T  y  H  E  A  D  S  .   row 7  SPINE  UNTHRIFTYHEADS (opener THRIFTY)
 8   .  .  .  .  .  .  .  .  .  .  .  A  .  .  .
 9   .  .  .  .  .  .  .  .  .  .  .  S  .  .  .   col 11  bottom DESCENDER  AASVOGEL
10   .  .  .  .  .  .  .  .  .  .  .  V  .  .  .
11   .  .  .  .  .  .  .  .  .  .  .  O  .  .  .
12   .  .  .  .  .  .  .  .  .  .  .  G  .  .  .
13   .  .  .  .  .  .  .  .  .  .  .  E  .  .  .
14   P  O  L  Y  C  A  R  B  O  X  Y  L  A  T  E   row 14 FINISH POLYCARBOXYLATE ×9 (build CARBOXYL ×3)
```

| group | plays | words | score |
|---|---|---|---|
| spine + opener | P1–P2 | `THRIFTY` (on centre DW) + `UNTHRIFTYHEADS` (U on col-0 TW) | 82 + 122 |
| 4 singles | P3–P6 | descenders at cols 4,6,8,10 | 84 63 70 72 |
| 2 pairs | P7–P10 | `(1,2)` + `(12,13)`; the right descenders carry the rows-0..6 incidentals | (84+104) (78+94) |
| ×27 fill | P11 | `VENTRILOQUIZING` — **1346** in one play (base ×27; **T**@col-3 DL + **Z**@col-11 DL both ×27) | 1346 |
| **row-14 edge** | **P12–P14** | bottom desc `AASVOGEL` (col 11) + ×3 build `CARBOXYL` + ×9 finish `POLYCARBOXYLATE` | **76 + 116 + 392 = 584** |

**14-play total = 2783.** Both levers fire: the **fill** rises 1265→**1346** (+81 — the
col-11 `Z` DL is the prize, +270 gross over the reuse, net +81 after re-choosing the
fill word), and the **row-14 edge** rises 524→**584** (+60). The top half rebalances
to free the tiles both edges need. Blanks: 2 (`l`, `y`), both on cheap interior cells.

## The layout-freeing lever (the gap 0024/0025 deferred)

Row 0's only per-letter premiums are the **two DLs at cols 3 and 11** (TWs at
0/7/14 multiply the whole word; there is no row-0 DW). A fill tile is **new** only at
the TW columns and the **separator** columns — the fill *reuses* the 8 descender
tops. Under the fixed `{3,5,10,12}` layout, col 3 was a separator (DL captured at
×27) but **col 11 was a descender top**, so the fill reused it and its DL scored for
the descender (here a `+1`), not the fill. 0024's `fill_play_ub` therefore counted
only the col-3 DL, and "fill ≤ 1265" was conditional on that layout.

**Put col 11 into the separator set** and the fill places `(0,11)` as a NEW tile,
doubling that letter before the ×27. A `Z` there is worth `27·10 = 270` over the
reuse. The generalized bound is
`fill_play_ub = 27·(Σ + value@3 + value@11) − 27·Σ(over-bag) + 50`,
and `VENTRILOQUIZING` realises it exactly at **1346** — the layout-conditional 1265
is no longer a ceiling.

## What freeing a separator changes — and the geometry it forces

Separators are **4 columns** among `{1..6, 8..13}`; the other 8 are descender tops.
Col 7 (TW) splits the non-TW columns into two halves of six: left `{1..6}`, right
`{8..13}`. To capture **both** DLs we need `{3,11} ⊆ sep`. A half of six columns with
only **one** separator always leaves a run of **≥3 consecutive tops** — a *triple*,
which needs a 3-wide block kernel (ADR-0007 deferred). So each half needs a **second**
separator: left `{3,x}`, right `{11,y}`, using all four. Avoiding any 3-run of tops
forces **x ∈ {4,5,6}** and **y ∈ {8,9,10}** — **9 layouts**. Each yields a different
**pair/single partition** (the runs of consecutive tops):

| x | left tops | y | right tops |
|---|---|---|---|
| 4 | pairs (1,2),(5,6) | 8 | pairs (9,10),(12,13) |
| 5 | pair (1,2), singles 4,6 | 9 | pair (12,13), singles 8,10 |
| 6 | pairs (1,2),(4,5) | 10 | pairs (8,9),(12,13) |

Cols **1,2 are always a pair** (never separators), so the fill's `(f[1],f[2])` must be
a valid CSW21 **bigram** — the **row-0 pair-top gate** (the 0024 transient-legality
lesson), now generalized to **every** pair the layout creates. The winning layout is
`sep {3,5,9,11}` (x=5, y=9): pairs `(1,2)=EN`, `(12,13)=IN`, singles `{4,6,8,10}` —
the partition closest to 0024/0025's, and the most fill-permissive (fewest pair gates).

## The fill is again the dominant knob

After the gate, the top fills by generalized UB are `DEMYTHOLOGIZING` (1373),
several at 1346 (incl. `VENTRILOQUIZING`), then `METHOXYBENZENES` at 1292 (its own
generalized UB — only +27 from the col-11 DL, since its col-11 letter is `E`). The
maximiser sweeps **fills** in descending generalized-UB order with branch-and-bound;
for each fill it tries every **compatible layout** (pair gate passes, pair feet
block-reachable, single feet present), each **compatible spine**, **finishes** in
descending ×9-UB order (a second "fill", chosen first — it pins the 8 build cells and
both corner TWs), each **bottom descender column** `c ∈ sep`, and each **build
offset**, re-solving the whole closure (8 top descenders + the one bottom descender)
against the leftover bag via `fill_closure::solve_budget`.

`DEMYTHOLOGIZING` (the highest UB, 1373) tops out at **2761**; `VENTRILOQUIZING`
(1346) wins at **2783** because its bottom edge closes richer (`POLYCARBOXYLATE` ×9 =
392 vs `DEMYTHOLOGIZING`'s best). The lesson repeats: the fill UB caps the total, but
**closure** picks the winner among the high-UB fills.

## Verification

- **In-spike**: every accepted board passes `board::invalid_runs` (all 24 maximal
  runs ∈ CSW21); 98 tiles; ≤2 blanks (score-aware). The transient gates are enforced
  by construction — the pair-top bigrams (`bg.ok`), the pair interiors (the slab), and
  the build-window-is-an-8-word filter.
- **Independent oracle** (`docs/research/0026.wl`, shares no code — it *parses* the
  board out of the report): 24 maximal runs all ∈ CSW21; 98 tiles; exactly 2 blanks
  against the standard bag (**S = 4**); the transient row-0 pair tops `EN`,`IN` valid
  (pairs parsed from the report's LAYOUT line — not hardcoded); the row-14 build
  `CARBOXYL` valid, matching the board, covering `(14,7)`, corners free; and both DLs
  (cols 3,11) confirmed in the separator set (fill-new). Verdict: **PASS,
  sequence-legal**.

## Consequences and next steps

- The score-maximised **sequence-legal** ×27 perfect game is **2783**; the ×27
  family's lead over the four-×9 "H" (2190) widens to **593**.
- The **1265 fill ceiling was layout-conditional** and is now broken (1346); a fill's
  legal value is `27·(Σ + the captured DLs)`, and freeing col 11 captures the second.
- **Honest bounds** (cf. 0024/0025): best-found-within-bounds, **not** a proven
  global maximum, and the search is **budget-sensitive**. The fill term (1346) is
  realised exactly and the generalized UB is a true dictionary bound, but: the spine
  sweep is capped (`MAX_SPINES = 250`), the per-attempt closure is capped
  (`SOLVE_BUDGET`), the finish B&B and the outer fill B&B use a **heuristic**
  `OTHER12_UB = 1150` (the winner books 1045 there), and closure is score-*greedy*
  (`solve_budget`), not score-optimal. 2783 is the best found by the committed bounds
  (which complete in ~15 min). A wider-budget run (`MAX_SPINES = 800`,
  `SOLVE_BUDGET = 1.5M`) found *individual* fills closing higher than the committed
  bounds do — e.g. `DEMYTHOLOGIZING` rose 2761→2770 — but ran over an hour without
  completing, so the within-family maximum is plausibly a little **above** 2783. A
  proven maximum needs the rigour lever below.
- **Open levers (deferred), in rough impact order.** (1) *Triples* — a half with one
  separator leaves a 3-run of tops; a 3-wide block kernel (ADR-0007) would open
  layouts this pass excludes, and could free col 11 *without* a second left/right
  separator. (2) *Richer incidental blocks* / first-class incidental scoring
  (ADR-0004 seam). (3) *Rigour* — a proven `OTHER12_UB` and score-optimal closure for
  a provable within-family maximum.
