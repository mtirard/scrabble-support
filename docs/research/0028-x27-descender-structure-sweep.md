# 0028 — A unified descender-structure sweep: **two triples** reach 2837, and the structure lever is exhausted

> **STATUS: FINDING.** Generalises the descender-adjacency search into ONE sweep
> over every separator placement (`{3,11}` + 2 free among 10 columns ⇒ **45 layouts**:
> 9 with no triple, 30 with one, **6 with two**) and 0/1/2 **Descender triples**. The
> best sequence-legal ×27+×9 perfect game rises **2832 → 2837** (+5), using **two
> triples** (`{4,5,6}`=`HEN` and `{8,9,10}`=`UTA`) on the same maxed fill
> `OXYPHENBUTAZONE` (1508) / spine `UNRESERVEDNESS` / finish `CRINGEWORTHIEST`,
> layout `sep {2,3,11,12}`, singles `{1,13}`. Code: `src/bin/spike_x27_struct.rs`.
> Board: `reports/spike_x27_struct.md`. Oracle: `docs/research/0028.wl` (**PASS,
> sequence-legal**). Combined with the completed 0026 (no-triple, 2783) and 0027
> (one-triple, 2832) sweeps — which together cover all 45 layouts — **2837 is the
> best found across every descender structure** at these bounds. The lead over the
> four-×9 "H" (2190) is **647**.

## The result (sequence-legal, 2837)

```
     0  1  2  3  4  5  6  7  8  9 10 11 12 13 14
 0   O  X  Y  P  H  E  N  B  U  T  A  Z  O  N  E   row 0  FILL  OXYPHENBUTAZONE ×27
 1   .  Y  .  .  A  M  I  .  N  E  P  .  .  E  .
 2   .  L  .  .  V  A  h  .  D  A  h  .  .  E  .   blanks: h(2,6) in VAH, h(2,10) in DAH
 3   .  O  .  .  A  C  H  .  O  K  E  .  .  D  .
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
| spine + opener | P1–P2 | `RESERVE` + `UNRESERVEDNESS` = 72 + 107 |
| 2 singles | P3–P4 | cols 1, 13 = 96 78 |
| **triple `{4,5,6}`** | P5–P7 | outer 4,6 (78, 68) + middle 5 **+ 6 trigrams** (116) |
| **triple `{8,9,10}`** | P8–P10 | outer 8,10 (64, 68) + middle 9 **+ 6 trigrams** (106) |
| ×27 fill | — | `OXYPHENBUTAZONE` — **1508** |
| row-14 edge | — | bottom desc + ×3 build `WORTHIES` + ×9 finish `CRINGEWORTHIEST` = 106 + 95 + 275 |

**14-play total = 2837.** Both middle descenders (P7, P10) book triple-rich incidentals
(116, 106) — the second triple's six extra trigrams are what add the +5 over 0027.

## Why the structure lever is now exhausted

The fill term is **already the dictionary maximum** (`OXYPHENBUTAZONE`, generalized UB
1508). No descender structure can raise it — every structure here uses *that same
fill*. So all of 2783 → 2832 → 2837 is the *same fill*, with the rest of the game
re-optimised under progressively freer adjacency layouts. The marginal gains shrink
(+49, then +5): the layout/incidental freedom is nearly spent.

The geometry caps what structures exist (all dictionary-independent, given
`{3,11}⊆sep` to capture both row-0 DLs on fill-new tiles):

- **Exactly 4 separators, 8 descender tops** (15-cell fill = 3 TW + 4 sep + 8 reused
  tops). Cols 3 and 11 are two separators ⇒ **2 free separators** ⇒ C(10,2)=**45**
  placements.
- Cols 3 and 11 split the halves so the **longest run of consecutive tops is 3**. A
  **4-wide kernel is impossible** here; it would require sacrificing a DL (worth
  `27·value` — the `Z`@11 alone is +270), which no 4-letter incidental repays.
- The only 3-runs are left `{4,5,6}` and right `{8,9,10}` ⇒ **at most two triples**,
  one per half (realised here). There is no third triple to add.
- A **second ×27 edge** needs 16 descenders > 14 plays (ADR-0007) — impossible.

So the reachable descender structures are: singles, pairs, and 0/1/2 triples, all 45
swept. **2837 is the ceiling of the structure lever** at these search bounds.

## What's left (deferred levers, in impact order)

1. **Play order — left-to-right instead of outer-first.** A triple laid left-to-right
   scores the embedded column-pair *bigrams* (rows 0–6) **in addition to** the
   trigrams the middle play forms — ~tens more incidental points per triple — but
   requires those bigrams *also* valid (an extra 2×8 constraint inside the 3×8 block).
   This sweep commits to outer-first (trigrams only, maximal feasibility); the
   left-to-right refinement is the most plausible remaining *score* lever and is the
   natural next pass.
2. **First-class incidental scoring** (the ADR-0004 seam) — the model scores row-0
   incidentals transiently *and* in the fill (sequence-legal double count); a cleaner
   scoring model is deferred.
3. **Rigour** — a proven `OTHER12_UB` and score-optimal closure would turn
   "best-found-within-bounds" into a provable within-family maximum.

## Verification

- **In-spike**: every accepted board passes `board::invalid_runs` (all maximal runs,
  including both triples' 3-letter interior rows, ∈ CSW21); 98 tiles; ≤2 blanks. All
  transient gates enforced by construction (each triple's row-0 trigram via
  `trigrams.ok` on the fill; the interiors via `TripleSlab`).
- **Independent oracle** (`docs/research/0028.wl`, parses the report, shares no code):
  24 maximal runs ∈ CSW21; 98 tiles; 2 blanks vs the standard bag (**S=4**); **both**
  row-0 triple tops `HEN`,`UTA` valid; all 12 interior trigrams (`AMI VAG ACH RIT TAJ
  ITA` | `NEP DAH OKE AWL BOI LOO`) valid; build `WORTHIES` covers (14,7), corners
  free; `{3,11}⊆sep`. Verdict: **PASS, sequence-legal**.

## Honest bounds

Best-found-within-bounds, not a proven maximum (score-greedy closure; heuristic
`OTHER12_UB=1250`; `MAX_SPINES=250`; `TRIPLE_BUDGET=2M`). The two-triple sweep
completed (B&B stop at fill 133/5921). Every improvement came from the single top
fill (1508); lower-UB fills cannot beat 2837. The "best across all structures" claim
rests on the union of three completed sweeps (0026 no-triple, 0027 one-triple, this
two-triple run) covering all 45 layouts at comparable bounds. `spike_x27_struct.rs`
runs the full unified sweep by default; pass a 2nd arg `N` to restrict to layouts with
≥N triples (the focused two-triple run that produced this board used `N=2`).
