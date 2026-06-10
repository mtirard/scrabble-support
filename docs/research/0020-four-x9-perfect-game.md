# 0020 — The four-×9 "H" closes into a legal 14-play PERFECT GAME (feasibility proven)

> **STATUS: FINDING.** Closes the gate 0019 opened. The four-×9 "H" core is not a
> dead end: it finalises into a **complete perfect game — exactly 14 plays, every
> play a 7-tile bingo, 98 tiles placed, 2 left in the bag, ≤2 blanks, zero
> incidental words** — with valid CSW21 words and legal `Family::Geometric`
> geometry. A concrete game scores **1768**. Code: `src/bin/spike_perfect.rs`
> (fill-closure solver `src/fill_closure.rs`, TDD'd; reuses `fill::word_score`,
> `premium.rs`, `words.rs` — no scorer re-implementation). Shareable board:
> `reports/spike_perfect.md`. **Score is explicitly NOT optimised** (Phase 2).

## The result

```
     0  1  2  3  4  5  6  7  8  9 10 11 12 13 14
 0   F  O  R  E  O  R  D  A  I  N  M  E  N  T  s     row 0  (C) FOREORDAINMENTS ×9
 1   .  .  .  .  .  .  .  B  .  .  .  .  .  .  .
 2   .  .  .  .  .  .  .  O  V  E  R  L  E  W  D     filler OVERLEWD  (R, reuses B[2]=O)
 3   V  O  Y  A  G  E  U  R  .  .  .  .  .  .  .     filler VOYAGEUR  (L, reuses B[3]=R)
 4   .  .  .  .  .  .  .  I  A  M  B  U  s  E  S     filler IAMBUSES  (R, reuses B[4]=I)
 5   H  E  D  G  E  H  O  G  .  .  .  .  .  .  .     filler HEDGEHOG  (L, reuses B[5]=G)
 6   .  .  .  .  .  .  .  I  .  .  .  .  .  S  .
 7   C  O  N  T  R  A  I  N  D  I  C  A  N  T  S     row 7  (A) CONTRAINDICANTS ×9
 8   .  .  .  .  .  .  .  A  .  .  .  .  .  E  .
 9   W  R  E  A  K  F  U  L  .  .  .  .  .  E  .     filler WREAKFUL  (L, reuses B[9]=L)
10   .  .  .  .  .  .  .  I  .  .  .  .  .  P  .
11   .  .  .  .  .  .  .  T  .  .  .  .  .  L  .
12   .  .  .  .  .  .  .  I  .  .  .  .  .  Y  .
13   .  .  .  .  .  .  .  E  .  .  .  .  .  .  .
14   J  U  X  T  A  P  O  S  I  T  I  O  N  A  L     row 14 (D) JUXTAPOSITIONAL ×9
                       col 7 (B) ABORIGINALITIES ×9 ; col 13 merge STEEPLY (rows 6–12)
```

| line | word | role |
|---|---|---|
| A row 7  | CONTRAINDICANTS | ×9, opener INDICAN + merge-extends to block INDICANT, fill |
| B col 7  | ABORIGINALITIES | ×9, build ORIGINAL + fill |
| C row 0  | FOREORDAINMENTS | ×9, build REORDAIN + fill |
| D row 14 | JUXTAPOSITIONAL | ×9, build POSITION + fill |
| merge    | STEEPLY (↓ col 13, rows 6–12, in-line pos 1) | row-7's 8th in-line tile (the T of INDICANT) |
| fillers  | OVERLEWD, VOYAGEUR, IAMBUSES, HEDGEHOG, WREAKFUL | 5 × 8-letter, safe rows {2,3,4,5,9} |

Interlock: `A[7]=B[7]=N`, `C[7]=B[0]=A`, `D[7]=B[14]=S`. **2 blanks**, both an `S`
(the game wants 6 S; bag has 4) — placed at (0,14) and (4,12), shown lowercase.

## The 14 plays — every one a 7-tile bingo (+50)

| # | play | new | score |
|---|---|---:|---:|
| 1 | A opener INDICAN (cols 6–12, through centre)            | 7 | 72 |
| 2 | A merge STEEPLY ↓ col 13, completing block INDICANT     | 7 | 75 |
| 3 | A fill CONTRAINDICANTS — TWs (7,0),(7,14) → **×9**       | 7 | 239 |
| 4 | B build ORIGINAL ↓ col 7 (centre N reused)              | 7 | 60 |
| 5 | B fill ABORIGINALITIES — TWs (0,7),(14,7) → **×9**       | 7 | 221 |
| 6 | C build REORDAIN → row 0 ((0,7) reused, from P5)        | 7 | 60 |
| 7 | C fill FOREORDAINMENTS — TWs (0,0),(0,14) → **×9**       | 7 | 239 |
| 8 | D build POSITION → row 14 ((14,7) reused, from P5)      | 7 | 61 |
| 9 | D fill JUXTAPOSITIONAL — TWs (14,0),(14,14) → **×9**     | 7 | 338 |
| 10–14 | fillers (reuse `B[r]` at col 7, safe rows)          | 7 ea | 88,88,72,77,78 |

**98 tiles placed (14 × 7), 2 left in the bag, 1768 total.** All 8 TWs captured.

## Why this is a genuinely harder problem than 0019 (and how it was solved)

0019 built the 9-play core to MAX SCORE (1829). Closing into 14 plays makes the
**tile bag a closed global budget**: all 98 placed tiles come from one English bag
(2 blanks), so the 5 fillers + merge must consume the *leftover* after the frame —
they can't be arbitrary words. The high-scoring 1829 frame greedily soaks up rare
consonants, leaving a vowel-heavy, consonant-starved remainder (A5 E8 O4 U3 / B1 D1
F1 J1 M1 N2 T5 V1 W2 + 2 blanks after the merge) that is brutal to tile. **So the
frame is NOT sacred** — frame and fillers were co-optimised, trading the 1829 score
for a *tileable* remainder. The winning frame (1768) is built from common,
vowel-balanced words whose leftover closes trivially.

### Two pieces, cleanly separated

1. **Geometry is letter-independent and incidental-word-free by construction.** The
   three frame rows (0,7,14) cut every column into ≤6-cell segments ⇒ no vertical
   bingo is possible ⇒ **every filler is a horizontal 8-letter word running in from
   an edge to col 7, reusing `B[r]` as its 8th letter (7 new tiles).** Placed on the
   *safe* interior rows {2,3,4,5,9,10,11,12} (those not adjacent to a frame row),
   with adjacent fillers on opposite sides and the merge scaffold deconflicted, they
   form **zero incidental cross-words.** `spike_perfect::geometry_ok` proves this per
   layout by an occupancy run-scan (the only maximal runs are the 4 frame lines +
   col-7 word + merge + 5 fillers); valid layouts are cached per `(merge_col, mpos)`.
   The realiser re-asserts the no-incidental scan on the final lettered board.

2. **Letters reduce to a pinned bag-closure.** With geometry fixed, finalisation is a
   geometry-free multiset problem: the 6 fill words (1 merge ×7 with an INTERIOR pin
   `= A[merge_col]`; 5 fillers ×8 with an END pin `= B[r]`) have 6 + 5×7 = **41 free
   positions** that must EXACTLY consume the 41-tile leftover (= bag − 57-tile frame),
   using ≤2 blanks, discarding 2 tiles. `src/fill_closure.rs` solves it: pin-filter +
   tileability-prefilter each slot's CSW list against the leftover (the many
   zero-count letters a frame leaves prune hard), then backtrack fail-first with a
   per-letter blank-deficit bound. TDD'd (5 unit tests: free-histogram, prefilter,
   exact cover, blank-assisted cover, infeasible).

The search drives over interlocked frame quadruples `(A,B,C,D)` (reusing the 0018/0019
block-capable / opener-capable pools + the B→A/C/D centre interlock), runs the fill
solver on each leftover, and stops at the **first full closure** = feasibility proven.
Here it took **1137 frames / a single closure attempt** before the bag closed.

## Verification

- All 15 played words (4×15, opener, 4 blocks, merge, 5 fillers) are in CSW21.
- Independent multiset check (outside the realiser): 98 tiles placed, blank deficit
  exactly 2 (both `S`), 2 tiles left in the bag.
- Realiser asserts: dict membership, pin equalities (`merge[mpos]=A[merge_col]`,
  `filler[end]=B[r]`), 98 tiles placed, ≤2 blanks, and the no-incidental run-scan.
- Pre-existing unrelated failure `tests/solve.rs::tail_prop_matches_ground_once`
  remains (fails on clean `main`); not touched here.

## What this does and does not establish

- **Establishes:** the "four ×9 multipliers" avenue *closes* into a legal perfect
  game — the structural question 0019 left open. Tile supply, legality of arbitrary
  formed words, and play order are all satisfiable simultaneously.
- **Does NOT establish (Phase 2, deferred):** maximum score. 1768 is the first
  feasible closure, not an optimum; the frame was deliberately de-scored for a
  tileable remainder. Score-max needs the general turn engine (parallel-ladder
  fillers, incidental cross-words scored) + possibly ×27 edge rows — all still
  deferred as agreed.
