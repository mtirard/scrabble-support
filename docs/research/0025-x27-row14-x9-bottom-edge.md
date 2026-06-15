# 0025 — A scoring **row-14 ×9 bottom edge** lifts the ×27 perfect game from 2388 to **2660**

> **STATUS: FINDING.** 0024 left the three "free" bottom plays (P12–P14) as three
> independent isolated vertical descenders scoring only ~230 total. Restructuring
> them into a **row-14 ×9 bottom edge** — one descender that seeds the row, an
> 8-letter ×3 **build**, and a 15-letter ×9 **finish** capturing both bottom-corner
> TWs — books **524** on the same 21 tiles / 3 plays, and the whole game still
> **closes the bag**. The score-maximised **sequence-legal** ×27 perfect game is now
> **2660** (`METHOXYBENZENES` ×27 fill / `LEATHERJACKETS` spine / `CYBERSQUATTINGS`
> ×9 finish), up **+272** on 0024's 2388, and the record's margin over the four-×9
> "H" family (2190, 0021) widens from 198 to **470**. The big open risk — whether
> the bag *closes* with TWO pinned 15-letter edges (row 0 ×27 and row 14 ×9) and a
> bottom that drops from 3 free descenders / 21 free tiles to 1 descender / 7 free
> tiles (both its endpoints pinned) — resolves **yes**. Code:
> `src/bin/spike_x27_max2.rs`. Board: `reports/spike_x27_max2.md`. Oracle:
> `docs/research/0025.wl` (PASS).

## The result (sequence-legal, 2660)

```
     0  1  2  3  4  5  6  7  8  9 10 11 12 13 14
 0   M  E  T  H  O  X  Y  B  E  N  Z  E  N  E  S   row 0  FILL   METHOXYBENZENES  ×27
 1   .  U  R  .  V  .  A  .  M  E  .  F  .  N  .
 2   .  L  I  .  E  .  W  .  P  O  .  F  .  V  .
 3   .  O  P  .  R  .  m  .  A  L  .  R  .  I  .   blanks: m(3,6) in YAWMETER, s(6,4) in OVERWASH
 4   .  G  U  .  W  .  E  .  N  O  .  A  .  R  .
 5   .  I  D  .  A  .  T  .  A  G  .  I  .  O  .
 6   .  A  I  .  s  .  E  .  D  I  .  D  .  N  .
 7   L  E  A  T  H  E  R  J  A  C  K  E  T  S  .   row 7  SPINE  LEATHERJACKETS (opener JACKETS)
 8   .  .  .  .  .  .  .  .  .  .  .  .  O  .  .
 9   .  .  .  .  .  .  .  .  .  .  .  .  L  .  .
10   .  .  .  .  .  .  .  .  .  .  .  .  U  .  .   col 12  bottom DESCENDER  TOLUIDIN
11   .  .  .  .  .  .  .  .  .  .  .  .  I  .  .
12   .  .  .  .  .  .  .  .  .  .  .  .  D  .  .
13   .  .  .  .  .  .  .  .  .  .  .  .  I  .  .
14   C  Y  B  E  R  S  Q  U  A  T  T  I  N  G  S   row 14 FINISH CYBERSQUATTINGS ×9 (build QUATTING ×3)
```

| group | plays | words | score |
|---|---|---|---|
| spine + opener | P1–P2 | `JACKETS` (J on centre DW) + `LEATHERJACKETS` (L on col-0 TW) | 92 + 143 |
| 4 singles | P3–P6 | `OVERWASH` (4) `YAWMETER` (6) `EFFRAIDE` (11) `ENVIRONS` (13) | 82 68 82 76 |
| 2 pairs | P7–P10 | `EULOGIAE`/`TRIPUDIA` (1,2), `EMPANADA`/`NEOLOGIC` (8,9); RIGHTs carry the rows-1..6 incidentals | 72 95 68 93 |
| ×27 fill | P11 | `METHOXYBENZENES` — **1265** in one play (base ×27, no row-0 blank) | 1265 |
| **row-14 edge** | **P12–P14** | bottom desc `TOLUIDIN` (col 12) + ×3 build `QUATTING` + ×9 finish `CYBERSQUATTINGS` | **70 + 107 + 347 = 524** |

**14-play total = 2660.** The bottom edge alone is the lever: **524 vs 0024's 230**
(+294); the eight top descenders rebalanced **−22** (658→636) to free the tiles the
finish needs, for a net **+272**. P1/P2/P11 (opener, spine, ×27 fill) are unchanged.
Blanks: 2 (m, s), both on cheap interior cells, score-aware so the ×27 fill and the
×9 finish keep full value.

## The structure: a row-14 ×9 edge (mirrors the four-×9 "H" bottom row)

The three bottom plays are rebuilt exactly as `spike_perfect`'s "row14 build" +
"row14 ×9", but seeded by a single descender rather than the col-7 spine:

- **P12 — one vertical descender** at a *separator* column `c` (here col 12), rows
  7→14: pos 0 is the reused spine foot `(7,c)`, pos 7 **seeds** the interior cell
  `(14,c)`. 7 new tiles, 6 of them free (rows 8–13); pos 7 is pinned to `finish[c]`.
- **P13 — the ×3 build**: the 8-letter word `finish[s..s+8]` laid on row 14 at cols
  `[s,s+8)` with `1 ≤ s ≤ 6` (window inside `[1,13]`), reusing **only** `(14,c)`.
  Any such window includes col 7, so the build covers the **mid-edge TW `(14,7)`**
  with a NEW tile ⇒ the *build itself* scores **×3** (`QUATTING`, cols 6–13, = 107).
- **P14 — the ×9 finish**: the full 15-letter row-14 word, reusing the build's 8
  cells, placing the other 7 incl. **both corner TWs `(14,0)`,`(14,14)`** ⇒ **×9**
  over the whole 15-letter sum (`CYBERSQUATTINGS` = 347).

Tile arithmetic: row-14 new = 1 + 7 + 7 = 15; bottom plays = 3 × 7 = 21
(unchanged); total still 14 plays / 98 tiles.

**Why ×9, not ×27.** Eight contiguous *interior* cells always include col 7, so the
**build** (not the finish) consumes the mid-edge TW; a ×27 finish would need 8
*scattered* interior pre-fills — eight descenders — busting the 14-play budget. The
window must also avoid the corners (`s ≥ 1`, `s+7 ≤ 13`): if the build covered a
corner, that corner would be *reused* by the finish, not new, and the finish would
drop to ×3. So the edge captures all three bottom TWs across two plays — ×3 build +
×9 finish — which is the maximum a 3-play / 21-tile bottom can book.

## The finish is a **second "fill"** — chosen first, then matched

Like the row-0 ×27 fill, the row-14 finish is a 15-letter edge word whose value is
multiplied (×9) over the *whole* letter sum (the engine multiplies the entire base,
including the 8 reused build cells, by the corner TWs' ×9). So it is the dominant
knob of the bottom and is chosen **first**, pinning the 8 build-cell letters + both
corners; a build (an 8-letter substring window covering col 7 and the descender
column) and a descender (`spine[c] … finish[c]`) are then matched to it — mirroring
how the row-0 fill pins the 8 descender tops. The maximiser sweeps finishes in
descending **×9 upper-bound** order (`9·(Σ values + the col-3/11 DLs) − 9·Σ over-bag`)
and branch-and-bounds.

## The closure tightened — and still closes

This is the 0022→0023 "closure is the binding constraint" pattern again, now with
**two** pinned 15-letter edges. The committed (pinned, pool-consuming) tiles rise
from 0024's 21 (spine 14 + fill@{TW∪SEP} 7) to **35** (+ finish-new 7 + build-new
7), and the flexible bottom drops from **3 descenders / 21 free tiles** to **1
descender / 7 free tiles** whose *both* endpoints are pinned (top = spine foot,
bottom = `finish[c]` seed) — leaving only its 6 interior tiles free. Total free
tiles fall 77 → **63** (48 in the 8 top descenders + 6 in the one bottom + the
seed). The eight top descenders' interiors re-solve against this tighter leftover
via the same `fill_closure::solve_budget` exact cover; it closes, at a small
(−22) cost to the tops' own value.

## Transient legality — a new gate, analogous to the row-0 pair tops

0024's lesson: a played word must be legal *in play sequence*, not just on the final
board. The row-14 edge adds one transient run the final-board scan cannot see. The
play order is forced — **P12 descender** (seeds `(14,c)`) → **P13 build** (reuses the
seed) → **P14 finish** (reuses the build) — and when the build lands, row 14's
maximal run is the **8-letter build**, so it must be a valid CSW21 word
(`QUATTING` ✓). The finish then subsumes it into a single 15-run, hiding it from the
final board (exactly as the ×27 fill hides the row-0 pair tops). The spike enforces
this by only choosing finishes whose build window is itself an 8-letter word; the
descender forms no incidentals (rows 8–13 occupy a single column; the build's new
tiles each have an empty cell above except the reused seed), and the existing row-0
pair-top gate (tops `ET`, `EN` here) is unchanged.

## How the maximum is searched

`spike_x27_max2.rs` holds the **fill fixed** at `METHOXYBENZENES`: 0024 proves the
legal ×27 fill term is **≤ 1265** over the whole dictionary, uniquely achieved by
that fill (highest blank-aware UB among fills passing the row-0 pair-top gate,
realised exactly). Trading fill value for finish value is a losing exchange (×27 lost
> ×9 gained), so the fill is not worth varying. The only lever swept is the **spine**
(it sets the descender feet and the leftover the finish competes for): all **707**
spines compatible with the fixed fill (carrying a centre opener, pair feet
block-reachable, single feet present), ranked by value. For each spine the finishes
are swept by ×9 UB with branch-and-bound. **`LEATHERJACKETS` — the 0024 spine —
remains optimal**, so the row-0 half is unchanged and only the bottom is rebuilt.

## Verification

- **In-spike**: every accepted board passes `board::invalid_runs` (all 24 maximal
  runs ∈ CSW21); 98 tiles; ≤2 blanks (score-aware).
- **Independent oracle** (`docs/research/0025.wl`, shares no code — it *parses* the
  board out of the spike report, no hand-transcription): 24 maximal runs all ∈
  CSW21; 98 tiles; exactly 2 blanks against the standard bag (**S = 4**); and the
  transient checks — row-0 pair tops `ET`,`EN` valid, and the row-14 **build
  `QUATTING` valid, matching the board, covering `(14,7)`, corners free**. Verdict:
  **PASS, sequence-legal**.

## Consequences and next steps

- The score-maximised **sequence-legal** ×27 perfect game is **2660**; the ×27
  family's lead over the four-×9 "H" (2190) widens to **470**.
- **Honest bounds** (cf. 0024/0021): this is *best-found-within-bounds*, not a proven
  global maximum. The **fill** term (1265) is a true dictionary ceiling. The spine
  sweep is exhaustive over the 707 fill-compatible spines; the finish B&B uses a
  heuristic `REST_UB` (a confirmation run with the finish prune disabled reproduced
  2660), and closure is score-*greedy* (`solve_budget`), not score-optimal, so the
  rest could in principle be a few points higher.
- **Open levers (deferred), in rough impact order.** (1) *Free the layout* — moving
  the separator columns changes the pair/incidental structure and bag balance, and
  changes which separators can host the bottom descender. (2) *Descending triplets /
  richer incidental blocks* (ADR-0007 deferred; needs a 3-wide block kernel, TDD).
  (3) *First-class incidental scoring* (the ADR-0004 `Turn.incidental` seam; today
  incidentals are scored via per-play `word_score`). (4) *Rigour* — tighten the
  finish B&B `REST_UB` to a proven bound and make closure score-optimal for a
  provable within-family maximum; `spike_x27_close` still lacks the row-0 gate (the
  documented illegal-2393 artifact).
