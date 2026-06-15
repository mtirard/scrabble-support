# 0024 — Maximising the ×27 edge: a legality correction, and the score-maximised **sequence-legal** perfect game scores **2388**

> **STATUS: FINDING (with a correctness correction to 0023).** Pushing the score of
> the ×27-edge perfect game (0023 closed it feasibility-first at 2393) surfaced a
> **latent legality gap** in the family: a descender **pair**'s two tops sit
> *adjacent on row 0*, and the second pair-descender is laid **before** the ×27
> fill (the fill reuses all 8 tops, so it is necessarily last), so it forms the
> horizontal **row-0 pair-top bigram** as a played word — which must be a valid
> CSW21 word. The kernel only constrains pair rows **1–6** ("row 0 is absorbed by
> the fill"), but that absorption holds only on the *final* board, not in play
> sequence. 0023's `QUIZZIFICATIONS` has `UI` (cols 1–2) and `CA` (cols 8–9) at its
> pair tops — **neither is a CSW21 word**, so the 2393 game is **sequence-illegal**.
> Enforcing the row-0 pair-top gate (which `CONTEXT` already requires — the pair is
> defined over rows **0–6**), the score-maximised **sequence-legal** ×27 perfect
> game scores **2388** (`METHOXYBENZENES` fill, `LEATHERJACKETS` spine). Still above
> the four-×9 "H" family's **2190** (0021), so ×27 remains the record — but 2393 was
> never a legal witness, and the legal maximum is *below* it. Code:
> `src/bin/spike_x27_max.rs`. Board: `reports/spike_x27_max.md`. Oracle:
> `docs/research/0024.wl`.

## The result (sequence-legal, 2388)

```
     0  1  2  3  4  5  6  7  8  9 10 11 12 13 14
 0   M  E  T  H  O  X  Y  B  E  N  Z  E  N  E  S   row 0  FILL  METHOXYBENZENES  ×27
 1   .  Q  I  .  U  .  A  .  M  E  .  F  .  A  .
 2   .  U  T  .  T  .  W  .  P  O  .  F  .  R  .
 3   .  A  h  .  P  .  m  .  A  L  .  R  .  L  .   blanks: h(3,2) in TITHONIA, m(3,6) in YAWMETER
 4   .  L  O  .  S  .  E  .  N  O  .  A  .  O  .
 5   .  I  N  .  Y  .  T  .  A  G  .  I  .  B  .
 6   .  S  I  .  C  .  E  .  D  I  .  D  .  E  .
 7   L  E  A  T  H  E  R  J  A  C  K  E  T  S  .   row 7  SPINE  LEATHERJACKETS (opener JACKETS)
 8   .  .  .  R  .  .  .  .  .  .  I  .  I  .  .
 9   .  .  .  O  .  .  .  .  .  .  N  .  G  .  .
10   .  .  .  U  .  .  .  .  .  .  G  .  R  .  .
11   .  .  .  V  .  .  .  .  .  .  W  .  I  .  .
12   .  .  .  E  .  .  .  .  .  .  O  .  D  .  .
13   .  .  .  U  .  .  .  .  .  .  O  .  I  .  .
14   .  .  .  R  .  .  .  .  .  .  D  .  A  .  .
```

| group | plays | words | score |
|---|---|---|---|
| spine + opener | P1–P2 | `JACKETS` (J on the centre DW) + `LEATHERJACKETS` (L on the col-0 TW) | 92 + 143 |
| 4 singles | P3–P6 | `OUTPSYCH` (4) `YAWMETER` (6) `EFFRAIDE` (11) `EARLOBES` (13) | 86 68 82 82 |
| 2 pairs | P7–P10 | `EQUALISE`/`TITHONIA` (1–2), `EMPANADA`/`NEOLOGIC` (8–9); RIGHTs carry incidentals | 88 91 68 93 |
| ×27 fill | P11 | `METHOXYBENZENES` — **1265** in one play (base ×27, no row-0 blank) | 1265 |
| 3 bottoms | P12–P14 | `TROUVEUR` (3), `KINGWOOD` (10), `TIGRIDIA` (12) | 74 84 72 |

Pair incidentals, all valid 2-letter words (rows **0–6**, the row-0 ones now gated):
pair (1,2) `ET QI UT AH LO IN SI` · pair (8,9) `EN ME PO AL NO AG DI`. Blanks: 2 (H, M),
both on cheap interior cells — score-aware placement keeps them **off row 0**.

## The legality correction (the heart of this finding)

A perfect-game **Play** lays 7 new tiles at once. A **Descender pair** is therefore
*two* plays (14 new tiles), laid in sequence. When the second of the pair lands, its
**row-0 top** is a newly-placed tile whose horizontal maximal run is the bigram
`(fill[cl], fill[cr])` — a word formed by that play, which must be legal *at that
moment*. The ×27 fill cannot pre-empt it: the fill reuses all eight descender tops,
so it is the last row-0 play. Hence **every descender pair's row-0 top bigram must
be a valid CSW21 word.**

- This is what `CONTEXT` already states (the pair's "seven shared rows (0–6) each
  form a valid 2-letter Incidental word"). The **kernel** (`x27::Slab::blocks_for_*`)
  relaxed it to rows 1–6, reasoning row 0 is "absorbed by the ×27 fill" — true on the
  *final* board, false *in sequence*. The relaxation is the gap.
- `spike_x27_close` (0023) inherited the gap and never gated row 0, so its 2393 game
  plays `UI`/`CA` (invalid) — **sequence-illegal**. The inverted validator did not
  catch it because it scans the *final* board, where row 0 is one 15-letter run.
- The fix is a **fill-level gate**, not a kernel change: the pair tops are *fill*
  letters, so `spike_x27_max` simply rejects any fill with an invalid pair-top
  bigram (`bg.ok(f[1],f[2]) && bg.ok(f[8],f[9])`). Singles never neighbour another
  tile on row 0; the feet (row 7) reuse the already-laid spine (no new run); the
  bottoms are isolated on rows 8–14 — so the two pair tops are the *only* transient
  row-0/7 bigrams, and gating them makes the whole game sequence-legal.
- The four-×9 "H" family is **unaffected**: it is incidental-word-free by
  construction (`geometry_ok` asserts *no* incidental run), so 0019–0021 stand.

## How the maximum is searched

The fill **dominates** (1265 of 2388 here; 1319 of 2393 in 0023). Every fill letter
sits on row 0, so the fill word score is
`27 · (Σ values + value@col3) − 27 · Σ(over-bag fill letters)` (the col-3 DL is the
only row-0 letter premium on a *new* fill tile; col-11's DL sits on a descender top,
placed earlier). `spike_x27_max` ranks fills by this **blank-aware upper bound**
(the naive `27·(Σ+v3)` over-ranks `ZZ`/`QQ` words whose duplicate singleton is dead
weight) and sweeps them in descending order, branch-and-bounding: a fill is dropped
once `fill_UB + REST_UB ≤ best`. Two further levers, both realised:

1. **Score-aware blanks.** The ≤2 blanks score 0, so they must land on the lowest
   *marginal-score-loss* tiles. `spike_x27_close::score` blanked greedily in
   row-major order (row 0 **first** — the worst cells); here `board::place_blanks`
   is driven by each tile's true loss summed across every word it joins, so blanks
   fall on cheap interior cells (here H, M on row 3) and the fill keeps full value.
2. **Score-greedy closure.** The bag closure (`fill_closure::solve_budget`) returns
   one exact cover; sorting each slot's candidates by premium-aware word score biases
   the first cover found toward high-scoring descenders/bottoms (exploiting the
   interior TL at (5,9)/(5,13), the DW diagonal, etc.). This lifted the "rest" — every
   play but the fill — from 1074 (0023) toward its ceiling.

**Fill ceiling.** Among the 5921 length-15 fills, the blank-aware UB tops out at
**1319** (`QUIZZIFICATIONS`) — but that fill is **gated out** (`UI`/`CA`). The
highest UB among *legal* fills is `METHOXYBENZENES`'s **1265**, which it achieves
exactly (no forced row-0 blank). So the legal fill term is provably ≤ 1265 over the
dictionary, and the maximum total is fill-bound: `1265 + max(rest)`.

## Verification

- **In-spike**: every accepted board passes `board::invalid_runs` (every final-board
  maximal run ∈ CSW21); 98 tiles; the score-aware blank guard enforces ≤2 blanks.
- **Independent oracle** (`docs/research/0024.wl`, shares no code): 25 maximal runs
  all ∈ CSW21; 98 tiles; exactly 2 blanks (H, M) against the standard bag (**S = 4**,
  per 0023's hard-won note); and — the check the final-board scan cannot do — the two
  **transient row-0 pair-top bigrams `ET`, `EN` are valid**. The same oracle rejects
  0023's tops (`UI`, `CA` ∉ CSW21). Verdict: **PASS, sequence-legal**.

## Consequences and next steps

- **0023's 2393 is not a legal perfect game**; the score-maximised **sequence-legal**
  ×27 perfect game scores **2388**. The ×27 family still beats the four-×9 "H" (2190),
  so the perfect-game record stands with ×27 — but by a slimmer margin (198, not 203),
  and the legal maximum is *below* 0023's feasibility figure, not above it.
- **Honest bounds.** This is *best-found-within-bounds* (cf. `spike_perfect`/0021),
  not a proven global maximum: the B&B uses a heuristic `REST_UB = 1300` (the observed
  rest never exceeded 1123, so the prune is safe in practice but not proven), the spine
  sweep is capped (saturated at 2000/fill — raising it did not improve 2388), and
  closure is score-*greedy*, not score-optimal. The **fill** term, however, is a true
  dictionary ceiling (1265 for legal fills).
- **Open levers (deferred).** (a) *Free the layout* — moving the separator columns
  changes which descenders are adjacent, hence the pair/incidental structure and bag
  balance; the present geometry (separators {3,5,10,12}) forces the only adjacencies
  to be {1,2} and {8,9}. (b) *Descending triplets / richer incidental blocks* — more
  *scored* incidentals, but ADR-0007 deferred them and they need new kernel machinery
  (a 3-wide block kernel, TDD). Both must still close the bag **and** now pass the
  row-0 (and any new transient) bigram gate.
- **Codebase note.** `spike_x27_close` still lacks the row-0 gate (it reproduces the
  illegal 2393 as the documented 0023 artifact); any future ×27 builder must apply the
  gate `spike_x27_max` adds. Incidental-word *scoring* remains the deferred ADR-0004
  seam (`Turn.incidental`); here incidentals are scored via the engine's per-play
  `word_score`, comparably to 0023, not yet first-class.
