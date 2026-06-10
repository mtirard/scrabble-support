# 0021 — Score-maximising the four-×9 "H" perfect game: **2190** over 14 bingo plays

> **STATUS: FINDING.** Pushes 0020 (which proved feasibility at 1768) to a score
> maximum *within the fixed support family*. The four-×9 "H" finalises into a
> legal 14-play perfect game — 14 plays, every one a 7-tile bingo, 98 tiles, 2
> left in the bag, 2 blanks, zero incidental words — scoring **2190**, above the
> ~2050 reported for parallel-play perfect games. Code: `src/bin/spike_perfect.rs`
> (now a branch-and-bound maximiser). Board: `reports/spike_perfect.md`.
> **Heuristic maximum, not a proven optimum** (see Caveats).

## The result

```
     0  1  2  3  4  5  6  7  8  9 10 11 12 13 14
 0   D  E  H  Y  D  r  O  G  E  N  I  Z  I  N  G   row 0  (C) DEHYDROGENIZING ×9
 1   .  .  .  .  .  .  .  R  .  .  .  .  .  .  .
 2   .  .  .  .  .  .  .  A  U  T  O  T  U  N  E   filler AUTOTUNE (R, reuses B[2]=A)
 3   T  O  l  A  R  J  E  V  .  .  .  .  .  .  .   filler TOLARJEV (L, reuses B[3]=V)
 4   .  .  .  .  .  .  .  I  .  .  B  .  .  .  .
 5   O  U  T  V  E  N  O  M  .  .  E  .  .  .  .   filler OUTVENOM (L, reuses B[5]=M)
 6   .  .  .  .  .  .  .  E  .  .  E  .  .  .  .
 7   P  R  O  G  E  N  I  T  O  R  S  H  I  P  S   row 7  (A) PROGENITORSHIPS ×9
 8   .  .  .  .  .  .  .  R  .  .  W  .  .  .  .
 9   .  .  .  .  .  .  .  I  .  .  A  .  .  .  .
10   D  A  E  M  O  N  I  C  .  .  X  .  .  .  .   filler DAEMONIC (L, reuses B[10]=C)
11   .  .  .  .  .  .  .  A  .  .  .  .  .  .  .
12   .  .  .  .  .  .  .  L  A  T  E  W  A  K  E   filler LATEWAKE (R, reuses B[12]=L)
13   .  .  .  .  .  .  .  L  .  .  .  .  .  .  .
14   Q  U  A  D  R  I  S  Y  L  L  A  B  I  C  S   row 14 (D) QUADRISYLLABICS ×9
                  col 7 (B) GRAVIMETRICALLY ×9 ; col 10 merge BEESWAX (rows 4–10)
```

Frame = the 0019 score-optimal core (PROGENITORSHIPS / GRAVIMETRICALLY /
DEHYDROGENIZING / QUADRISYLLABICS); merge **BEESWAX**; fillers AUTOTUNE, TOLARJEV,
OUTVENOM, DAEMONIC, LATEWAKE. Interlock `A[7]=B[7]=T`, `C[7]=B[0]=G`,
`D[7]=B[14]=Y`. **2 blanks**: the `R` at (0,5) and the `L` at (3,2) (lowercase).

| # | play | new | score |
|---|---|---:|---:|
| 1 | A opener GENITOR | 7 | 70 |
| 2 | A merge BEESWAX ↓ col 10, completing block GENITORS | 7 | 135 |
| 3 | A fill PROGENITORSHIPS ×9 | 7 | 293 |
| 4 | B build METRICAL | 7 | 63 |
| 5 | B fill GRAVIMETRICALLY ×9 | 7 | 320 |
| 6 | C build HYDROGEN | 7 | 69 |
| 7 | C fill DEHYDROGENIZING ×9 (blank R) | 7 | 437 |
| 8 | D build SYLLABIC | 7 | 68 |
| 9 | D fill QUADRISYLLABICS ×9 | 7 | 356 |
| 10–14 | AUTOTUNE / TOLARJEV / OUTVENOM / DAEMONIC / LATEWAKE | 7 ea | 68,86,67,76,82 |

**98 tiles, 2 left in the bag, 2190 total.**

## The surprise: the 1829 core IS closeable

0020 guessed the score-optimal 0019 core couldn't close — its leftover after the
*FOXSKIN* merge (35 tiles, 20 vowels : 15 consonants) is brutal. But the merge word
is **inner-loop**, not fixed: swapping FOXSKIN → **BEESWAX** changes the leftover
multiset, and that remainder *does* close with five fillers (2 blanks). So the
highest-frame-score core in the corpus finalises into a perfect game after all —
the apparent obstruction in 0020 was an artefact of freezing the merge. This is why
the maximiser does **not** freeze any part of the core.

## Method — branch-and-bound over frame score

The 14-play score is dominated by the four ×9 plays (here 293+320+437+356 = 1406 of
2190), so the maximum sits among the highest-frame-score interlocked quadruples.
`spike_perfect`:

1. **Ranks frames** by a *frame-score* = sum of precomputed per-line scores
   (P1+P3 for A, build+×9 for B/C/D), 0-blank. Each per-line score is computed
   once per candidate, so ranking all ~6.7 M bag-fitting quadruples is a few adds
   each; a bounded min-heap keeps the top-K.
2. **Closure phase**, descending frame-score: for each frame, precompute the
   pin-filtered, tileable candidate lists once (free-histograms precomputed in the
   pin buckets), then try the structurally-valid layouts (DW-row-first) and, for
   each, run the bag-closure solver (`fill_closure::solve_budget`, a node-budgeted
   backtrack). Score every closing realisation with the engine; keep the global
   best. Branch-and-bound prunes once `frame_score + fill_ceiling ≤ best`.

The geometry is validated **letter-independently** and cached per `(merge_col,
mpos)`: the realised board's only maximal runs are the 10 intended words AND
exactly 98 cells are occupied (the cell-count guard rejects layouts where a filler
crosses the merge column — those would silently make a filler a 6-tile play).

## Verification

- All 15 played words in CSW21 (frame, opener, 4 blocks, merge, 5 fillers).
- Independent multiset check: 98 tiles placed, blank deficit exactly 2 (one R, one
  L), 2 left in the bag.
- Realiser asserts (exit 0): dict membership, pin equalities, 98 tiles, ≤2 blanks,
  and the no-incidental run-scan on the realised board.

## Caveats — this is a heuristic maximum

Not a proven optimum. The maximiser is bounded for tractability: top-`K=120` frames
only, ≤120 layouts/frame (DW-first), a per-`solve` examination budget, and a
heuristic fill-ceiling for the B&B cutoff. The solver also takes the *first* closure
per layout, not the highest-scoring fill for that pin-set. Raising these bounds
(and a true fill-maximiser) would likely add tens of points. The structural ceiling
of this family is **frame-score-max + fill-max**; the four ×9 plays cap near the
0019 core (~1829 over 9 plays incl. merge), so this family plausibly tops out in the
low-2200s without ×27 edge rows or parallel-ladder fillers.

## Deferred (unchanged)

- **×27 edge rows** (rows 0/14 as three-TW lines) — not pursued; col 7 consumes
  their middle TW, capping them at ×9.
- **Parallel-play / general turn engine** — score-max via parallel-ladder fillers
  with scored incidental cross-words is a different (larger) construction; the
  ~2050 figure cited for it is now exceeded by this single-family build.
