# 0029 — Play order is a score lever: a left-to-right triple lifts the ×27 perfect game to **2867**

> **STATUS: FINDING.** A **Descender triple** can be laid in three incidental-distinct
> play orders, not just the outer-first one 0026–0028 assumed. Scoring each triple in
> its *best feasible* order — outer-first (7 trigrams only), **left-to-right** (the
> seven (c0,c1) bigrams *and* the seven trigrams), or right-to-left (the (c1,c2)
> bigrams) — lifts the sequence-legal ×27+×9 record **2837 → 2867** (+30). The board is
> the SAME maxed fill `OXYPHENBUTAZONE` (1508) / spine `UNRESERVEDNESS` / finish
> `CRINGEWORTHIEST` / layout `sep {2,3,11,12}` / triples `{4,5,6}`+`{8,9,10}` /
> singles `{1,13}` as 0028 — only the right triple's play order changed (outer-first →
> **left-to-right**), and that alone is the +30. Code: `src/bin/spike_x27_order.rs`,
> kernel helper `x27::pair_rows_ok` (TDD'd). Board: `reports/spike_x27_order.md`.
> Oracle: `docs/research/0029.wl` (**PASS, sequence-legal**). The lead over the
> four-×9 "H" (2190) is now **677**.

## The result (sequence-legal, 2867)

```
     0  1  2  3  4  5  6  7  8  9 10 11 12 13 14
 0   O  X  Y  P  H  E  N  B  U  T  A  Z  O  N  E   row 0  FILL  OXYPHENBUTAZONE ×27
 1   .  Y  .  .  A  M  I  .  N  E  P  .  .  E  .
 2   .  L  .  .  V  A  G  .  D  A  h  .  .  E  .   blanks: h(2,10), h(3,6)
 3   .  O  .  .  A  C  h  .  O  K  E  .  .  D  .
 4   .  I  .  .  R  I  T  .  A  W  L  .  .  F  .
 5   .  D  .  .  T  A  J  .  B  O  I  .  .  U  .
 6   .  I  .  .  I  T  A  .  L  O  O  .  .  L  .
 7   U  N  R  E  S  E  R  V  E  D  N  E  S  S  .   row 7  SPINE  UNRESERVEDNESS (opener RESERVE)
 8   .  .  .  .  .  .  .  .  .  .  .  .  Q  .  .
 9   .  .  .  .  .  .  .  .  .  .  .  .  U  .  .   col 12 bottom DESCENDER  SQUIRAGE (spine S → finish E)
10   .  .  .  .  .  .  .  .  .  .  .  .  I  .  .
11   .  .  .  .  .  .  .  .  .  .  .  .  R  .  .
12   .  .  .  .  .  .  .  .  .  .  .  .  A  .  .
13   .  .  .  .  .  .  .  .  .  .  .  .  G  .  .
14   C  R  I  N  G  E  W  O  R  T  H  I  E  S  T   row 14 FINISH CRINGEWORTHIEST ×9 (build WORTHIES ×3)
```

| group | plays | score |
|---|---|---|
| spine + opener | P1–P2 | `RESERVE` 72 + `UNRESERVEDNESS` 107 |
| 2 singles | P3–P4 | cols 1, 13 = 96 78 |
| triple `{4,5,6}` (**outer-first**) | P5–P7 | outer 4,6 (78, 68) + middle 5 **+7 trigrams** (116) = 262 |
| triple `{8,9,10}` (**left-to-right**) | P8–P10 | first 8 (64) + mid 9 **+7 (8,9)-bigrams** (98) + last 10 **+7 trigrams** (106) = **268** |
| ×27 fill | — | `OXYPHENBUTAZONE` — **1508** |
| row-14 edge | — | bottom desc `SQUIRAGE` 106 + ×3 build `WORTHIES` 95 + ×9 finish `CRINGEWORTHIEST` 275 |

**14-play total = 2867.** Everything but the right triple is identical to the 0028
board (2837); its play order alone — outer-first (238) → **left-to-right (268)** —
adds the +30.

## Why play order is a score lever

A triple's three vertical descenders can be laid in any of 3! orders, but for the
incidental words they form these collapse to **three** profiles (the final board, and
hence all *vertical* descender scores, is identical across them — only the horizontal
incidentals differ):

- **Outer-first** (c0, c2, then c1): the two outer columns are non-adjacent ⇒ form no
  incidental; the middle completes all seven rows-0..6 runs at once ⇒ **7 trigrams**,
  new tile = c1. Requires only the trigrams valid (guaranteed by `TripleSlab` + the
  row-0 trigram gate). *Always feasible* — this is what 0026–0028 committed to.
- **Left-to-right** (c0, then c1, then c2): when c1 lands it is adjacent to c0 only ⇒
  forms the seven **(c0,c1) bigrams** (rows 0..6), scored that turn (new tile = c1);
  when c2 lands it forms the seven trigrams (new tile = c2). Scores **7 bigrams + 7
  trigrams**. *Additionally requires* the (c0,c1) column pair to be a valid bigram at
  every row 0..6 — including **row 0** (the descender tops = the fill's letters there),
  a transient played 2-letter word formed before the fill exists.
- **Right-to-left** (c2, then c1, then c0): symmetric ⇒ the **(c1,c2) bigrams** + the
  trigrams; requires the (c1,c2) pair valid.

A bigram order adds *seven whole extra played words* over outer-first, so where the
column pair is dictionary-legal it scores strictly more (the trigram premium merely
shifts from the middle to the outer new tile; the bigrams are net new points). Decided
**per triple**: outer-first stays the fallback, so scoring each triple in its best
feasible order can only raise the total. Here the left triple `{4,5,6}`
(`HAVARTIS`/`EMACIATE`) has no all-valid bigram pair (e.g. `AM` is not a word) and
stays outer-first; the right triple `{8,9,10}` (`UNDOABLE`/`TEAKWOOD`/`NIGHTJARS`-foot)
goes left-to-right because `(8,9)` reads `UT NE DA OK AW BO LO` — all CSW21 — down
rows 0..6.

This is a refinement of *scoring*, not of the search space: the set of feasible boards
is exactly 0028's (the final board is order-independent; `invalid_runs` still sees only
the rows-1..6 trigrams). The sweep re-scores that family with the best feasible order
per triple and seeds the B&B at 2837, so it reports only genuine improvements. Because
0-triple layouts are unaffected (their 0028 ceiling 2783 < 2837), the run swept only
the **36 triple-bearing layouts** (30 one-triple, 6 two-triple); 2867 is the best.

## Why every incidental legitimately scores (it's real Scrabble)

This is ordinary sequential Scrabble scoring, not a double-count to apologise for. In
real Scrabble each *turn* scores the word laid plus every cross-word the turn's new
tiles form with the tiles already on the board; one physical tile therefore contributes
its face value to **every** word it helps form, on the turn that word is laid. So when a
left-to-right triple lays its middle column and forms the seven `(c0,c1)` bigrams, those
bigrams are real played words and score; when the ×27 fill is laid later across row 0,
reusing all eight descender tops, those same tops score again inside the 15-letter fill.
Counting the tops in both turns is exactly what Scrabble does. There is no deferred
"single-count" model and nothing to net out — the scoring is settled and correct.

## What's left (deferred levers, in impact order)

1. **Bottom-edge ×27** (the directional-word asymmetry). The board has full D4 premium
   symmetry, but a vertical word is read top-to-bottom, so flipping the ×27 from row 0
   to row 14 *reverses* every descender's letter order ⇒ a different dictionary slice
   (a word's reversal is rarely a word). Different option set ⇒ possibly a different
   optimum. The next pass; honestly might win or be a clean negative.
2. **More incidental cross-words** — under the settled sequential model, build boards +
   play orders that form *more* valid incidentals (e.g. wider left-to-right runs, where
   width-*k* yields a bigram + trigram + … + *k*-gram per row). Not a model change.
3. **Rigour** — a proven `OTHER12_UB` and score-optimal closure (out of scope per the
   project's stated priorities).

## Verification

- **In-spike**: the accepted board passes `board::invalid_runs` (all 24 maximal runs ∈
  CSW21); 98 tiles; 2 blanks. Each triple's chosen order's transients are enforced by
  construction (outer-first ⇒ `TripleSlab` trigrams + the row-0 trigram gate;
  left-to-right ⇒ additionally `x27::pair_rows_ok` over the (c0,c1) descenders, rows
  0..6).
- **Independent oracle** (`docs/research/0029.wl`, parses the report, shares no code):
  24 runs ∈ CSW21; 98 tiles; 2 blanks vs the standard bag (**S=4**); both row-0 triple
  tops `HEN`,`UTA` valid; all 12 interior trigrams valid; for the **left-to-right**
  triple the seven (8,9) transient bigrams `UT NE DA OK AW BO LO` valid; build
  `WORTHIES` covers (14,7), corners free; `{3,11}⊆sep`. Verdict: **PASS,
  sequence-legal**.

## Honest bounds

Best-found-within-bounds, not a proven maximum (score-greedy closure; heuristic
`OTHER12_UB=1350`, kept ≥ the achievable ≈ structure 1054 + ≤200 bigram bonus;
`MAX_SPINES=250`; `TRIPLE_BUDGET=2M`). The triple-bearing sweep completed (B&B stop at
fill 295/5921; ~46.7M closure attempts, 922 closures). 0-triple layouts were skipped as
provably ≤2783. As in 0028 every improvement rides the single top fill (1508); the +30
is purely the right triple's play order. Compare against the 0028 record **2837**.
