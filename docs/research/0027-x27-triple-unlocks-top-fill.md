# 0027 — A 3-wide descender **triple** unlocks the top fill, lifting the ×27 game from 2783 to **2832**

> **STATUS: FINDING.** ADR-0007 deferred the **3-wide block kernel**; this pass
> implements it (`x27::Trigrams` + `x27::TripleSlab`) and wires a **Descender
> triple** — three consecutive top columns whose six interior rows are valid
> 3-letter **Incidental words** — into the maximiser. The score-maximised
> **sequence-legal** ×27+×9 perfect game rises **2783 → 2832** (+49):
> `OXYPHENBUTAZONE` ×27 fill = **1508** / `BIGHEARTEDNESS` spine / `EXTRAJUDICIALLY`
> ×9 finish, layout `sep {1,3,5,11}`, triple `{8,9,10}`=`UTA`, pair `(12,13)`,
> singles `{2,4,6}`. Code: `src/bin/spike_x27_triple.rs`, kernel in `src/x27.rs`.
> Board: `reports/spike_x27_triple.md`. Oracle: `docs/research/0027.wl` (**PASS,
> sequence-legal**). The lead over the four-×9 "H" family (2190, 0021) widens from
> 593 to **642**.

## The result (sequence-legal, 2832)

```
     0  1  2  3  4  5  6  7  8  9 10 11 12 13 14
 0   O  X  Y  P  H  E  N  B  U  T  A  Z  O  N  E   row 0  FILL  OXYPHENBUTAZONE ×27
 1   .  .  O  .  A  .  O  .  M  E  D  .  M  O  .
 2   .  .  I  .  R  .  N  .  P  A  V  .  I  T  .
 3   .  .  C  .  A  .  O  .  I  S  O  .  T  A  .
 4   .  .  K  .  N  .  W  .  R  E  W  .  T  I  .
 5   .  .  I  .  G  .  n  .  A  L  S  .  E  R  .   blanks: n(5,6) in NOWnEO•col6, x(14,1) in the finish
 6   .  .  N  .  U  .  E  .  G  E  O  .  R  E  .
 7   B  I  G  H  E  A  R  T  E  D  N  E  S  S  .   row 7  SPINE  BIGHEARTEDNESS (opener HEARTED)
 8   .  .  .  .  .  .  .  .  .  .  .  F  .  .  .
 9   .  .  .  .  .  .  .  .  .  .  .  F  .  .  .   col 11 bottom DESCENDER  EFFLUVIA
10   .  .  .  .  .  .  .  .  .  .  .  L  .  .  .
11   .  .  .  .  .  .  .  .  .  .  .  U  .  .  .
12   .  .  .  .  .  .  .  .  .  .  .  V  .  .  .
13   .  .  .  .  .  .  .  .  .  .  .  I  .  .  .
14   E  x  T  R  A  J  U  D  I  C  I  A  L  L  Y   row 14 FINISH EXTRAJUDICIALLY ×9 (build JUDICIAL ×3)
```

| group | plays | score |
|---|---|---|
| spine + opener | P1–P2 | `HEARTED` + `BIGHEARTEDNESS` = 80 + 116 |
| 3 singles | P3–P5 | cols 2,4,6 = 88 74 62 |
| 1 pair | P6–P7 | `(12,13)`, right desc carries rows-0..6 bigrams = 72 + 92 |
| **triple** | **P8–P10** | cols 8,10 outer (68, 80) + col 9 middle **+ 6 trigram incidentals** (100) |
| ×27 fill | P11 | `OXYPHENBUTAZONE` — **1508** (base ×27; **P**@col-3 DL + **Z**@col-11 DL both ×27) |
| row-14 edge | P12–P14 | bottom desc `EFFLUVIA` + ×3 build `JUDICIAL` + ×9 finish `EXTRAJUDICIALLY` = 86 + 104 + 302 |

**14-play total = 2832.**

## What the triple actually buys — *not* what the brief expected

The brief framed the decisive question as "does the triple's incidental gain (tens of
points) beat the **fill value forfeited** by the row-0 trigram gate?" The triage
(`docs/research/0027-triage.wl`) answered the gate question first and found there is
**no fill forfeited**: the top fill passing the left-`{4,5,6}` trigram gate is
`DEMYTHOLOGIZING` (generalized UB **1373**) — already *above* the 0026 champion's
realised 1346. So the gate is not the constraint.

The real lever is **layout freedom**, and it is worth far more than the incidentals.
0026's nine layouts all had **cols 1,2 as a forced pair** (`{3,x,11,y}`, x∈{4,5,6},
y∈{8,9,10}), so every fill had to pass a `(f[1],f[2])` **bigram** gate.
`OXYPHENBUTAZONE` — the dictionary's single highest fill UB (**1508**) — has
`(1,2)`=`XY`, not a bigram, so 0026 could never use it. A triple **absorbs a freed
separator**: keeping the right run `{8,9,10}` as a triple lets the right half carry
only the col-11 separator's share, freeing a separator for **col 1**. With col 1 a
separator (`sep {1,3,5,11}`), `XY` is never a played bigram, and the 1508 fill enters
a legal game. The fill jumps **1346 → 1508 (+162)**; the triple's own incidentals are
secondary (P10's middle descender books 100, comparable to a pair's right descender).

The row-0 trigram gate still bites — it just bites on the *triple* columns, where
`OXYPHENBUTAZONE`'s `{8,9,10}`=`UTA` (and even `{4,5,6}`=`HEN`) are valid, so it
passes. The gate is a real constraint that happens to be satisfied by the winning
fill, not a tax that costs points.

## The 3-wide kernel (`src/x27.rs`)

- **`Trigrams`** — a 26×26×26 boolean table over the CSW21 length-3 words (17,576
  entries, boxed), the trigram analogue of `Bigrams`. TDD'd as `Bigrams` was.
- **`TripleSlab`** — mirrors `Slab`, branching the budgeted DFS over trigram-valid
  `(x,y,z)` letter triples instead of bigram pairs. `feet_for_top([t0,t1,t2])`
  returns the reachable foot triples (spine-compatibility test); `blocks_for_corners`
  enumerates every interior-varying 3×8 block for fixed corners (closure candidates).
  Toy-slab unit tests parallel the `Slab` ones. Existence is abundant: tops `THO` have
  **3883** distinct reachable foot-triples; `UTA` likewise hosts the winning block.

## Play order — outer-first (committed)

The triple is laid **outer-first**: the two non-adjacent outer columns (8, 10) first
— they form no mutual incidental (gap at col 9) — then the middle column (9) last,
completing all six interior 3-letter rows at once. Only **trigrams** must be valid
(never bigrams), which is exactly what `TripleSlab` guarantees for rows 1..6, plus the
row-0 trigram gate on the fill. The middle descender's turn (P10) scores its vertical
`TEASELED` plus the seven rows-0..6 3-letter incidentals (`UTA`,`MED`,`PAV`,`ISO`,
`REW`,`ALS`,`GEO`). The richer left-to-right order (bigrams *and* trigrams scored) was
**not** taken — it needs both valid and is strictly less feasible; outer-first is the
maximal-feasibility choice and was sufficient to take the record.

## Verification

- **In-spike**: every accepted board passes `board::invalid_runs` (all maximal runs ∈
  CSW21, now including the triple's 3-letter interior rows); 98 tiles; ≤2 blanks
  (score-aware). The transient gates are enforced by construction — the row-0 pair
  bigram (`bg.ok`), the **row-0 triple trigram** (`trigrams.ok` on the fill), the
  triple interior trigrams (the kernel), and the build-window 8-word filter.
- **Independent oracle** (`docs/research/0027.wl`, shares no code — it *parses* the
  board out of the report): 24 maximal runs all ∈ CSW21; 98 tiles; exactly 2 blanks
  vs the standard bag (**S = 4**); the **row-0 triple-top trigram `UTA`** valid; the
  six interior trigrams `MED PAV ISO REW ALS GEO` valid; the row-0 pair top `ON`
  valid; build `JUDICIAL` valid, covering `(14,7)`, corners free; both DLs (cols
  3,11) in the separator set. Verdict: **PASS, sequence-legal**.

## Honest bounds

- **Best-found-within-bounds, not a proven maximum.** The sweep **completed** at the
  committed bounds (`MAX_SPINES=250`, `SOLVE_BUDGET=300k`, `TRIPLE_BUDGET=2M`; B&B
  stopped at fill 133/5921, 26.5M closure attempts). But: the closure is score-greedy
  (`solve_budget`), the per-attempt cover is budgeted, and the outer/inner B&B use a
  **heuristic** `OTHER12_UB = 1250` (an upper bound bumped above 0026's 1150 for the
  triple's incidentals — kept ≥ achievable so it never prunes a reachable game). The
  spine sweep is capped. A wider-budget run could close a high-UB fill higher.
- **Every improvement came from the single top fill** `OXYPHENBUTAZONE` (1508). Lower
  fills (≤1184) cannot beat 2832 — their UB caps the total. So within these bounds
  2832 is robust, and the result is essentially "the top fill, now legal, closes at
  2832."
- This spike sweeps **only triple-bearing layouts** (the new lever); the no-triple
  layouts remain 0026's domain (`spike_x27_layout.rs`). The 2832 game *is* a strict
  improvement on the 2783 record because it is a legal game scoring higher; it does
  not claim to dominate every non-triple layout, only to beat the prior best.

## Consequences and next steps

- The **3-wide block kernel** (ADR-0007's explicitly deferred piece) is implemented
  and the family's record is **2832**; the lead over the four-×9 "H" (2190) is **642**.
- **The binding constraint was never the trigram gate — it was the pair gate on cols
  1,2.** Freeing a separator (which the triple does for free) admits the top fill.
  This suggests a cheaper variant worth a future pass: any layout that puts col 1 *or*
  col 2 on a separator (not only via a triple) would also admit `OXYPHENBUTAZONE` —
  the triple is *one* way to free that separator, perhaps not the only or cheapest.
- **Open levers (deferred):** (1) first-class incidental scoring (ADR-0004 seam) —
  the triple incidentals are scored here but the model still double-counts row 0 in
  sequence; (2) rigour — a proven `OTHER12_UB` and score-optimal closure for a
  provable within-family maximum.
