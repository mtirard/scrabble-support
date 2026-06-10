# 0019 — The four-×9 "H" is buildable: four interlocking 15-letter ×9 words, all 8 TWs, 9 plays, **0 blanks**

> **STATUS: FINDING.** Closes the gate 0018 opened. The four-×9 core — four 15-letter
> words each scoring ×9, capturing all eight triple-word squares in nine plays — is
> realisable with **valid CSW21 words, legal `Family::Geometric` geometry, and zero
> blanks** (the handoff budgeted ≤2). A concrete build scores **1829** over the nine
> plays. Code: `src/bin/spike_four_x9.rs` (reuses `fill::word_score`, `premium.rs`,
> `words.rs` — no scorer re-implementation; extends `spike_cross.rs`). Shareable board:
> `reports/spike_four_x9.md`.

## The result

| line | word | s | ×9 play |
|---|---|---|---:|
| A row 7  | PROGENITORSHIPS | 3 | 293 |
| B col 7  | GRAVIMETRICALLY | 5 | 320 |
| C row 0  | DEHYDROGENIZING | 2 | 446 |
| D row 14 | QUADRISYLLABICS | 6 | 356 |

Interlock (B fixes its partners' centres): `A[7]=B[7]=T`, `C[7]=B[0]=G`, `D[7]=B[14]=Y`.
Merge word (row 7's 8th in-line tile): **FOXSKIN**, vertical at col 10.

```
     0  1  2  3  4  5  6  7  8  9 10 11 12 13 14
 0   D  E  H  Y  D  R  O  G  E  N  I  Z  I  N  G
 1   .  .  .  .  .  .  .  R  .  .  .  .  .  .  .
 2   .  .  .  .  .  .  .  A  .  .  .  .  .  .  .
 3   .  .  .  .  .  .  .  V  .  .  .  .  .  .  .
 4   .  .  .  .  .  .  .  I  .  .  F  .  .  .  .
 5   .  .  .  .  .  .  .  M  .  .  O  .  .  .  .
 6   .  .  .  .  .  .  .  E  .  .  X  .  .  .  .
 7   P  R  O  G  E  N  I  T  O  R  S  H  I  P  S
 8   .  .  .  .  .  .  .  R  .  .  K  .  .  .  .
 9   .  .  .  .  .  .  .  I  .  .  I  .  .  .  .
10   .  .  .  .  .  .  .  C  .  .  N  .  .  .  .
11   .  .  .  .  .  .  .  A  .  .  .  .  .  .  .
12   .  .  .  .  .  .  .  L  .  .  .  .  .  .  .
13   .  .  .  .  .  .  .  L  .  .  .  .  .  .  .
14   Q  U  A  D  R  I  S  Y  L  L  A  B  I  C  S
```

## The nine plays (each lays exactly 7 tiles → +50 bingo every turn)

| # | turn | tiles laid | score |
|---|---|---|---:|
| 1 | A opener `GENITOR` (cols 3–9, through centre) | 7 | 70 |
| 2 | A merge `FOXSKIN` ↓ col 10, completing 8-block `GENITORS` | 7 | 143 |
| 3 | A fill `PROGENITORSHIPS` (PRO… …SHIPS) — TWs (7,0),(7,14) → **×9** | 7 | 293 |
| 4 | B build `METRICAL` ↓ col 7 (centre T reused) | 7 | 63 |
| 5 | B fill `GRAVIMETRICALLY` — TWs (0,7),(14,7) → **×9** | 7 | 320 |
| 6 | C build `HYDROGEN` → row 0 ((0,7) reused, inherited from P5) | 7 | 70 |
| 7 | C fill `DEHYDROGENIZING` — TWs (0,0),(0,14) → **×9** | 7 | 446 |
| 8 | D build `SYLLABIC` → row 14 ((14,7) reused, inherited from P5) | 7 | 68 |
| 9 | D fill `QUADRISYLLABICS` — TWs (14,0),(14,14) → **×9** | 7 | 356 |

**Nine-play total = 1829, 0 blanks.** All eight TWs captured:
(7,0),(7,14),(0,7),(14,7),(0,0),(0,14),(14,0),(14,14).

## Why it works — the two structural facts (both verified by hand against the engine)

1. **Edge rows are ×9, not ×27.** Rows 0/14 carry a TW at col 7 *and* at both corners.
   But col 7's word (B) consumes (0,7)/(14,7) as its **own** end TWs (B's ×9). On the
   edge-row finish those middle cells are **reused** (face value, no multiplier per
   `fill::word_score`), so only the two corner TWs are new → 3×3 = ×9. The middle TW is
   spent once, by B. (To get ×27 you would have to *not* run col 7 through the corners —
   deferred, per 0018.)

2. **The interlock is satisfiable with common centre letters.** B = GRAVIMETRICALLY hands
   its partners centres T (row 7), G (row 0), Y (row 14) — all in the fat part of the
   block-capable / opener-capable centre histograms — so high-scoring partners exist for
   each. The bag never binds: the union of all 63 tiles (4×15 − 3 shared crossings + 6
   merge scaffold) needs **no** blank.

### Spot-checks (engine-exact, reproduced by hand)

- **P3 = 293**: PROGENITORSHIPS letter-sum 23 × 9 = 207; H(4) lands on the col-11 DL in
  the fill (×2) → +36; +50 bingo = 293.
- **P4 = 63**: `METRICAL` (rows 5–12), centre T reused; A(1) on the row-11 DL ×2; word_mult
  1 (no TW/DW in the interior block) → base 13, +50.
- **P2 = 143**: `FOXSKIN` base 21, ×4 from the two DW squares at (4,10) & (10,10) = 84;
  plus the completed 8-block `GENITORS` (only the new S scores, 9); +50.

## The merge geometry fix (new vs. the 1094 cross)

The cross (0018) had no edge rows, so its merge scaffold could sit at an end of the
vertical word. With edge rows present, an end-anchored 7-tile scaffold would reach row 1
(adjacent to row 0) or row 13 (adjacent to row 14) and forge an **incidental** vertical
word against the edge-row tile. Fix: place the in-line merge tile at an **interior**
position (1–5) of the vertical word, so the scaffold straddles row 7 within rows [2,12] —
clear of both edge rows. Also require `merge_col ∉ {6,7,8}` so the scaffold never runs
parallel-adjacent to col 7. Here: FOXSKIN, in-line position 3, col 10 → rows 4–10, three
columns off col 7. The four lines then meet **only** at the three designated crossings
(asserted in code); no incidental perpendicular words.

## Method

`src/bin/spike_four_x9.rs`. Shared tile-id scheme so a blank zeroes a cell everywhere it
appears: row7 col c→`c` (centre id 7); col7 row r→`100+r` (centre shared as id 7, B[0]=100,
B[14]=114); row0 col c→`200+c` except c=7→`100` (the (0,7) cell = B[0]); row14 col c→`300+c`
except c=7→`114` (the (14,7) cell = B[14]); merge scaffold→`400+i`. Search: enumerate B over
all 695 block-capable instances; B fixes the three required centres; take the top-K partners
per (line, centre) by standalone ×9; couple over the shared bag with optimal ≤2-blank
placement; rank by the seven non-merge plays; finalise the merge word (interior in-line
position) on the **global** nine-play total. The 1829 optimum is stable from K=24 to K=64.

## Next gate

Finalisation to a 14-play perfect game: +5 plays / +35 tiles to M = 98, building on this
core. Gated on this finding, deferred to a separate session per the prior handoff. ×27
(edge rows as three-TW lines) remains deferred by the user.
