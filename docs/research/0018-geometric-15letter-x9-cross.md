# 0018 — Geometric 15-letter ×9 words are real, not a mirage: the "+" cross realises to **1094** over 5 plays; the four-×9 "H" is the next gate

> **STATUS: FINDING (handoff).** Overturns 0017's "long words are a mirage" verdict *outside the
> clean-crossing family*. 0017 was correct for `Family::Crossing`; this evaluates `Family::Geometric`
> (collinear merges + multi-word turns), which 0017 never scored. A single geometric 15-letter ×9
> play scores **446** (vs ~275 for the length-8 ×9 frame); two of them crossing at the centre score
> **1094** over 5 plays, fully bag-legal (0 blanks). Code: `src/bin/spike_cross.rs` (reuses
> `fill::word_score`, `premium.rs`, `words.rs` — no scorer re-implementation). Shareable game boards
> and the WL prototypes are untracked scratch in `reports/`.

## What 0017 actually closed, and what it left open

0017 retired the *centre-row long word* (×18) and *edge word* (×27) ideas with a structural proof —
**but only inside the clean-crossing family.** Its killer argument: a length-15 word lays 7 new + 8
reused, and the clean family forces reused cells to be *isolated, non-adjacent* perpendicular
crossings → 8 non-adjacent cells in 15 → the unique maximum independent set is the **even columns**
{0,2,…,14} → the corner TWs at cols 0/14 are forced *reused*, scoring no word-multiplier.

**A collinear merge destroys that argument.** If reused cells may be *in-line adjacent* (the merge
ADR-0002/0004 excludes), the 8 reused cells can sit as an interior run, freeing the TW columns to be
**new** tiles. The mechanism, on the centre row (TWs at (7,0),(7,14), 14 apart — the only such pair):

1. Opener (7 tiles) through the centre; a perpendicular **merge** adds the 8th in-line cell.
2. The **finishing** play lays the remaining 7 tiles, including *both* end TWs — so on that turn
   both TWs are newly covered, `word_mult = 3×3 = 9`, and (per `fill::word_score`, line 69:
   `base * word_mult`) the ×9 multiplies the **whole** 15-letter base, reused interior included
   (at face value). The fat tile is whatever high-value letter lands on the line's lone DL.

This is real Scrabble and the engine's own scoring; 0017's 278 modelled only the clean 7+7=14-letter
case (one TW), which is a strictly weaker structure.

## The numbers

**Single 15-letter ×9 play** (exhaustive over all 5 925 CSW21 fifteen-letter words × interior
8-block offsets, requiring a valid 8-block substring and a valid 7-opener):

| | word | play score |
|---|---|---:|
| length-8 ×9 frame (clean-family optimum, 0016) | QUIRKILY | ~275 |
| **15-letter ×9, buildable** | **MATHEMATICIZING** | **446** |
| 15-letter ×9, idealised ceiling (ignore buildability) | QUIZZIFICATIONS | 563 |

**The "+" cross — two crossing 15-letter ×9 words, 5 plays** (`reports/spike_cross1094.md`):
`SESQUISULPHIDES` (row 7) × `INDIVIDUALIZING` (col 7), shared centre **U**, each ×9 = **410**, plus
connectors 78 + 132 + 64 = **1094 total, 0 blanks**. Column 7 needs only 2 plays (build + fill) to
row 7's 3, because it inherits the centre tile play 1 already placed.

The search's decisive move is a **non-colliding scarce-tile pair**: the row word banks its ×9 fat
tile on a **Q** (col-3 DL), the column word on a **Z** (row-11 DL). Two different rare letters ⇒
neither word needs a blank. Naively pairing the two highest words (both wanting the single Z) forces
a blank onto a premium tile, losing ~180 — so the merge/scaffold word is chosen on the **global**
5-play total, not its own score.

## How common are these words?

Of 5 925 fifteen-letter CSW21 words:

- **680 (11.5 %)** are *block-capable* — some interior 8-substring is a word — enough to finish an
  **inherited** line (col 7, row 0, row 14, whose crossing tile a perpendicular word supplies).
- **104 (1.8 %)** are *opener-capable* — also have a valid 7-opener — needed for **row 7** (no
  inherited tile).
- **18 / 26** centre letters (word position 7) admit a cross (≥1 opener-capable *and* ≥1
  block-capable word). Centre-letter supply is fat where it matters: T=79, I=71, E=65, O=61, A=59,
  N=59, S=52, … (block-capable counts).

Verdict: **uncommon but not rare.** The cross is comfortable; the constraint that will bind the
larger structures is the *interlocking crossing letters* + the shared bag, not word scarcity.

## Next gate: four interlocking ×9 (the "H" / cross+edges), then 14-play finalisation

Extend the cross to **four** 15-letter ×9 words capturing **all 8 TWs** in **9 plays**:

```
   row 0  : C  ─ TWs (0,0),(0,14) new; (0,7) REUSED from col 7  → ×9
   row 7  : A  ─ TWs (7,0),(7,14)                                → ×9   (3 plays: opener+merge+fill)
   col 7  : B  ─ TWs (0,7),(14,7); centre shared with A          → ×9   (2 plays: build+fill)
   row 14 : D  ─ TWs (14,0),(14,14) new; (14,7) REUSED from col 7→ ×9
```

The edge rows score ×9 **not** ×27 because col 7 *consumes* their middle TW ((0,7)/(14,7)) as its own
new tile — so only the two end TWs remain new on the edge-row finish. Each edge row inherits its
col-7 crossing tile ⇒ 2 plays each. Total **3 + 2 + 2 + 2 = 9 plays**, four ×9 words, all 8 TWs.

Binding feasibility constraints for the build (next session):

- **Interlocking letters:** `B[7]=A[7]` (centre); `C[7]=B[0]` (row-0 crossing = col-7's top letter);
  `D[7]=B[14]` (row-14 crossing = col-7's bottom letter). So the col-7 word fixes the centre letters
  the two edge-row words must carry. (For the 1094 cross's B=INDIVIDUALIZING: C needs centre **I**
  (71 candidates), D needs centre **G** (21) — partners almost certainly exist.)
- **Shared bag, ≤2 blanks over ~63 tiles:** four ×9 words each want a fat DL tile, but there is one
  each of Z/Q/X/J. Premium-tile contention is the real squeeze; the search must allocate the scarce
  high letters across the four DLs and accept face-value DLs (or blanks) on the rest.

If the four-×9 core builds, **finalisation** to a 14-play perfect game (5 more plays, +35 tiles to
M=98) is the step after — **gated on this one**. Defer ×27 (rows 0/14, three-TW lines) as agreed.

## Method note (why Rust, not WL)

The first prototypes were WL (`reports/spike_15letter_x9.wl`, `spike_build_game.wl`) and **re-implemented**
the scorer — a drift risk. The committed search is `src/bin/spike_cross.rs`, which calls the engine's
`fill::word_score` with `Premiums::standard()` and `words::VALUES` directly; it reproduces the WL
single-word ceiling (446) exactly. The clean-family realiser (`topology.rs`/`solve.rs`) is **not**
reused — it models one word per play and cannot represent collinear merges or multi-word turns; the
spike builds those on top of the per-word primitive only. Any eventual finalisation step will need
the geometric turn model scoped explicitly (an ADR), as the handoff for 0017 anticipated.
