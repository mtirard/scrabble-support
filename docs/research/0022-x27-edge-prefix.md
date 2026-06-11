# 0022 — The ×27 edge is buildable: a legal 11-play prefix with validated incidentals (bag deferred)

> **STATUS: FINDING.** First realisation of the **×27 edge** family (ADR-0007). A
> legal **11-play prefix** of a perfect game — a 14-letter **Spine**, eight
> 8-letter **Descenders** (2 pairs + 4 singles), and a 15-letter ×27 **FILL** that
> newly covers all three row-0 triple-word squares in one play — is constructible
> against CSW21, with **every maximal run ≥2 a valid word**, including the twelve
> 2-letter **Incidental words** the two descender pairs force. This is the first
> family in the project that *has* incidental words, and they validate.
> **The tile bag is ignored** (closure deferred, per ADR-0007 / research/0020).
> Code: `src/bin/spike_x27.rs` + the TDD'd `src/x27.rs` (block kernel + inverted
> validator); reuses `words.rs`, `premium.rs`. Board: `reports/spike_x27.md`.

## The result

The search's **first** match (15-letter fills scanned in dictionary order):

| role | word | length | note |
|---|---|---|---|
| FILL  (row 0)  | `ABIOGENETICALLY` | 15 | ×27 — TWs (0,0),(0,7),(0,14) all new |
| SPINE (row 7)  | `ABSTRACTEDNESS`  | 14 | cols 0..=13, opener + one extension |
| OPENER         | `TRACTED`         | 7  | spine positions 3..=9, covers centre col 7 |

Descenders (top on row 0 reused by the FILL; foot on row 7 reused by the SPINE):

| col | kind | descender |
|---:|---|---|
| 1  | pair   | `BOOMBURB` |
| 2  | pair   | `ISOMERES` |
| 4  | single | `GABELLER` |
| 6  | single | `NARCOTIC` |
| 8  | pair   | `TOTEABLE` |
| 9  | pair   | `IRONWOOD` |
| 11 | single | `ABAMPERE` |
| 13 | single | `LABARUMS` |

The two **Descender pairs** `(1,2)` and `(8,9)` force twelve 2-letter incidentals
on rows 1..=6 — all valid CSW21 words:

```
pair (1,2):  OS OO MM BE UR RE
pair (8,9):  OR TO EN AW BO LO
```

```
     0  1  2  3  4  5  6  7  8  9 10 11 12 13 14
 0   A  B  I  O  G  E  N  E  T  I  C  A  L  L  Y     row 0  FILL  ABIOGENETICALLY  ×27
 1   .  O  S  .  A  .  A  .  O  R  .  B  .  A  .
 2   .  O  O  .  B  .  R  .  T  O  .  A  .  B  .
 3   .  M  M  .  E  .  C  .  E  N  .  M  .  A  .
 4   .  B  E  .  L  .  O  .  A  W  .  P  .  R  .
 5   .  U  R  .  L  .  T  .  B  O  .  E  .  U  .
 6   .  R  E  .  E  .  I  .  L  O  .  R  .  M  .
 7   A  B  S  T  R  A  C  T  E  D  N  E  S  S  .     row 7  SPINE  ABSTRACTEDNESS
 8.. .  (empty — rows 8..14 are the deferred bottom half)
```

Eleven plays: opener → spine extension → 8 descenders → ×27 fill. 77 cells placed
(15 fill + 14 spine + 8×6 interior descender rows); rows 8..14 untouched.

## Why this is the whole family, geometrically

The layout is forced, not chosen (ADR-0007's dictionary-independent chain): a ×27
needs all three edge TWs new in one 15-letter play ⇒ 8 interior cells pre-filled ⇒
each is a vertical **Descender** foot on the row-7 **Spine** (no 7-tile horizontal
play can reach an interior edge cell). Pigeonhole over the two length-6 interior
blocks forces ≥2 adjacent pairs; we take exactly two, leaving four singles, so the
slab's incidental tax is the minimum 2 pairs × 6 interior rows = 12 bigrams.

A subtlety the inverted validator made precise: an adjacent pair shares **seven**
rows (0..6) but only rows **1..6** are genuine incidentals. At row 0 the two
descender tops are interior letters of the 15-letter FILL (one maximal run of 15);
at row 7 the feet are interior letters of the 14-letter SPINE. Both bigrams are
absorbed by a longer word, so the block kernel constrains rows 1..=6 only — and
`x27::invalid_runs` confirms the realised board carries exactly those 12 bigrams
plus the fill, spine, and eight descenders, nothing else.

## Method

Two pieces of new machinery (TDD'd in `src/x27.rs`):

1. **2×8 block kernel** (`Slab::blocks_for_top`): given a pair's fixed top bigram,
   a depth-6 word-rectangle DFS over 8-letter words bucketed by first letter,
   pruned at each row by the ~127-entry CSW21 bigram table, returns one
   representative block per reachable **foot** bigram. Node-budgeted; memoised by
   top bigram across the whole fill sweep.
2. **Inverted validator** (`maximal_runs` / `invalid_runs`): the ground truth.
   Collect every maximal occupancy run ≥2 on the realised board and dict-check
   each; a non-word run is a *rejection*, never a panic. (This replaces the H
   family's `geometry_ok`, which asserted *no* incidental run exists.)

The driver (`spike_x27.rs`) drives over the tightest set — 15-letter FILLs, which
fix the 8 descender tops. Per single col the allowed foot is read from a precomputed
8-letter `(first, last)` table; per pair from the kernel. It then scans the 14-letter
words that carry a centre-covering 7-letter opener infix (2532 of 9396) for one whose
descender-column letters satisfy every foot constraint, assembles the board, and
accepts on the first validator-clean prefix. First-match = feasibility.

## Verification

- All 11 played words ∈ CSW21 (fill, spine, opener, 8 descenders) — re-asserted in
  `report`, and independently re-grepped against `CSW21.txt`.
- All 12 incidental bigrams ∈ CSW21 (independently re-grepped).
- `x27::invalid_runs` returns empty on the realised grid (the independent run-scan).
- The ×27 is genuine: cols 0, 7, 14 of row 0 are the FILL's *new* tiles (not
  descender columns), so all three TWs are newly covered on the single fill play.
- Unit tests: `cargo test --lib x27::` (kernel pairs only bigram-consistent
  interiors; returns concrete words; run-scan finds both axes and rejects non-words).

## Deferred (ADR-0007, priority order)

- **Bag closure + the 3 bottom descenders** (separator cols, rows 8..14,
  incidental-free) → the full 14-play game. Per research/0020 the bag is the
  killer; a prefix that never closes is itself a publishable negative on the
  perfect-game claim.
- **Incidental-word *scoring*** and any total (the `Turn.incidental` seam ADR-0004
  left open) — validation only, for now.
- **Score maximisation** and **descending triplets** (richer incidental blocks).
