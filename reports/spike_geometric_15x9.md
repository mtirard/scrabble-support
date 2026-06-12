<!-- Spike (not a full m=14 game): a 3-play GEOMETRIC-family prefix whose third play is a
15-letter word scored x9. Drops the clean-crossing one-word-per-play restriction to allow a
collinear merge. Scored by reports/spike_build_game.wl against CSW21 with the standard premium
map (src/premium.rs) and tile values; bag-checked to 0 blanks. Search: spike_15letter_x9.wl. -->

## 3-play geometric prefix — a 15-letter ×9 finisher (MATHEMATICIZING)

A spike, **not** a 14-play perfect game. It tests one question: build a long word over several
plays, leaving the two triple-word squares **empty until the final play**, so that on that play
*both* TWs are newly covered and the **entire** 15-letter word is multiplied ×9. This needs a
**collinear merge** (extending an in-line word), which the clean-crossing family forbids — so it
lives in `Family::Geometric`, not the family the engine currently models.

- **Headline: play 3 scores 446** — a 15-letter word at ×9. Compare a length-8 ×9 frame
  (the clean-family optimum, e.g. QUIRKILY) at **~275**. The full-row word clears it by ~170.
- **3-play prefix total: 651** (86 + 119 + 446), all real tiles, **0 blanks**.
- Why it beats 0017's "long words are a mirage": that result was the *clean* 7+7=14-letter case,
  which reaches **one** TW (278 over two plays). Allowing a collinear merge reaches a **15-letter**
  word covering **both** row-7 TWs at ×9, evaluated here for the first time.

### Final board (after 3 plays)

```
    0  1  2  3  4  5  6  7  8  9 10 11 12 13 14
 0  .  .  .  .  .  .  .  .  .  .  .  .  .  .  .
 1  .  .  B  .  .  .  .  .  .  .  .  .  .  .  .
 2  .  .  E  .  .  .  .  .  .  .  .  .  .  .  .
 3  .  .  T  .  .  .  .  .  .  .  .  .  .  .  .
 4  .  .  W  .  .  .  .  .  .  .  .  .  .  .  .
 5  .  .  I  .  .  .  .  .  .  .  .  .  .  .  .
 6  .  .  X  .  .  .  .  .  .  .  .  .  .  .  .
 7  M  A  T  H  E  M  A  T  I  C  I  Z  I  N  G
 8  .  .  .  .  .  .  .  .  .  .  .  .  .  .  .
 9  .  .  .  .  .  .  .  .  .  .  .  .  .  .  .
10  .  .  .  .  .  .  .  .  .  .  .  .  .  .  .
11  .  .  .  .  .  .  .  .  .  .  .  .  .  .  .
12  .  .  .  .  .  .  .  .  .  .  .  .  .  .  .
13  .  .  .  .  .  .  .  .  .  .  .  .  .  .  .
14  .  .  .  .  .  .  .  .  .  .  .  .  .  .  .
```
_'.' = empty cell; no blanks used._

### Plays (in turn order)

| # | word | dir | origin (r,c) | new | crossings | premiums | score |
|--:|------|:---:|:---:|--:|:--|:--|--:|
| 1 | **HEMATIC** | H | (7,3) | 7 | — (opener, covers centre) | DW×1 DL×1 | 86 |
| 2 | **BETWIXT** | V | (1,2) | 7 | merge @7→T1 | DW×1 DL×1 | 119 |
|   | ↳ THEMATIC | H | (7,2) | (0) | extends T1 via the new T at (7,2) | — | _incl. (15)_ |
| 3 | **MATHEMATICIZING** | H | (7,0) | 7 | @3→T2  @4–10→T1 | **TW×2** DL×1 | **446** |
|   |      |     |     |     |    | **3-play total** | **651** |

_crossings `@i→Tj` = this word's position i (1-indexed) reuses turn j's tile._

### How the three plays compose

1. **Opener `HEMATIC`** (cols 3–9, through the centre DW). A normal 7-tile bingo, ×2: **86**.
2. **`BETWIXT`** played *vertically* up column 2. Its bottom tile, the new **T** at (7,2), is
   in-line adjacent to `HEMATIC` — a **collinear merge** — so the row-7 word grows to `THEMATIC`
   (cols 2–9). The turn scores two words: `BETWIXT` (54) + the extended `THEMATIC` (15, all face
   value — its premiums were already taken on turn 1) + 50 bingo = **119**.
3. **`MATHEMATICIZING`** completes row 7. Its 7 new tiles are cols {0,1,10,11,12,13,14}; cols 2–9
   are reused (face value). Crucially the two TW squares (7,0) and (7,14) are filled **now**, so
   `word_mult = 3×3 = 9` and it multiplies the **whole** word — all 15 letters, reused included.
   The new **Z** on the col-11 DL contributes `10×2×9 = 180` by itself. Word base 44 → `44×9+50 =`
   **446**.

### What the gain is — and is not

The ×9 lands on 15 tiles instead of a frame's 8, but the 8 reused interior tiles ride at **face
value only** (no letter premium), so the structural length is the *cheap* part. The real levers
are (a) covering **both** TWs on the final play and (b) parking a high-value new tile (the Z) on
the col-11 DL. This is play-3-in-isolation: it borrows 8 tiles paid for by the low-multiplier
plays 1–2, so whether the prefix beats three independent frame-plays is the separate 14-play
question, deliberately out of scope for this spike.
