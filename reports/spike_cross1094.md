<!-- Spike (not a full m=14 game): a 5-play GEOMETRIC-family prefix forming a "+" of TWO
crossing 15-letter words, each scored x9. Drops the clean-crossing one-word-per-play
restriction (collinear merges + multi-word turns). Searched & scored by `cargo run --release
--bin spike_cross`, which reuses the engine scorer (src/fill.rs word_score, src/premium.rs,
src/words.rs) — no re-implementation. Bag-checked to 0 blanks over all 35 tiles. -->

## 5-play geometric prefix — a "+" of two crossing 15-letter ×9 words

A spike, **not** a 14-play perfect game. It builds two perpendicular 15-letter words that cross at
the centre, **each** scored ×9, by leaving the four triple-word squares on row 7 / column 7 empty
until the play that finishes each word. This needs **collinear merges** (extending an in-line word)
— forbidden in the clean-crossing family — so it lives in `Family::Geometric`.

- **5-play total: 1094**, all real tiles, **0 blanks**.
- **Two 15-letter ×9 words at 410 each** — `SESQUISULPHIDES` (row 7) and `INDIVIDUALIZING` (col 7),
  crossing at the shared centre **U**. Compare the clean-family length-8 ×9 frame at ~275.
- The search's key move: a **non-colliding scarce-tile pair**. The row word banks its ×9 on a **Q**
  (col-3 DL); the column word banks its ×9 on a **Z** (row-11 DL). Different rare letters ⇒ neither
  needs a blank. Picking the two highest words naively (both wanting the single Z) would force a
  blank onto a premium tile and lose ~180.
- Why this isn't 0017's "mirage": 0017 was the *clean* 7+7=14-letter case (one TW, 278/2 plays).
  Allowing merges reaches **two** 15-letter words, each covering both of its line's TWs at ×9.

### Final board (after 5 plays)

```
     0  1  2  3  4  5  6  7  8  9 10 11 12 13 14
 0   .  .  .  .  .  .  .  I  .  .  .  .  .  .  .
 1   .  .  .  .  .  .  .  N  .  .  .  .  .  .  .
 2   .  .  .  .  .  .  .  D  .  .  .  .  .  .  .
 3   .  .  .  .  .  .  .  I  .  .  .  .  .  .  .
 4   .  .  .  .  .  .  .  V  .  .  .  .  .  .  .
 5   .  .  .  .  .  .  .  I  .  .  .  .  .  .  .
 6   .  .  .  .  .  .  .  D  .  .  .  .  .  .  .
 7   S  E  S  Q  U  I  S  U  L  P  H  I  D  E  S
 8   .  .  .  .  .  .  .  A  .  .  .  .  .  N  .
 9   .  .  .  .  .  .  .  L  .  .  .  .  .  J  .
10   .  .  .  .  .  .  .  I  .  .  .  .  .  O  .
11   .  .  .  .  .  .  .  Z  .  .  .  .  .  Y  .
12   .  .  .  .  .  .  .  I  .  .  .  .  .  E  .
13   .  .  .  .  .  .  .  N  .  .  .  .  .  D  .
14   .  .  .  .  .  .  .  G  .  .  .  .  .  .  .
```
_'.' = empty cell; no blanks used. The two long words cross only at the centre (7,7) = U._

### Plays (in turn order)

| # | word | dir | origin (r,c) | new | crossings | premiums | score |
|--:|------|:---:|:---:|--:|:--|:--|--:|
| 1 | **SULPHID** | H | (7,6) | 7 | — (opener, covers centre) | DW×1 DL×1 | 78 |
| 2 | **ENJOYED** | V | (7,13) | 7 | merge @1→T1 | TL×1 DW×1 | 132 |
|   | ↳ SULPHIDE | H | (7,6) | (1) | the new E at (7,13) extends T1 | — | _incl._ |
| 3 | **SESQUISULPHIDES** | H | (7,0) | 7 | @7–14 reuse T1/T2 | **TW×2** DL×1 | **410** |
| 4 | **DIVIDUAL** | V | (2,7) | 7 | merge @6→T1 (centre U) | DL×1 | 64 |
| 5 | **INDIVIDUALIZING** | V | (0,7) | 7 | @3–10 reuse T4/T1 | **TW×2** DL×1 | **410** |
|   |      |     |     |     |    | **5-play total** | **1094** |

_crossings `@i→Tj` = this word's position i (1-indexed) reuses a tile from turn j._

### How the five plays compose

1. **`SULPHID`** (cols 6–12, through the centre DW). A normal 7-tile bingo, ×2: **78**.
2. **`ENJOYED`** played *vertically* down column 13. Its top tile, the new **E** at (7,13), is
   in-line adjacent to `SULPHID` — a **collinear merge** — extending the row word to `SULPHIDE`
   (cols 6–13). The turn scores two words: `ENJOYED` (J on the (9,13) TL) + the extended `SULPHIDE`
   (face value) + 50 = **132**.
3. **`SESQUISULPHIDES`** completes row 7. The two row-7 TWs (7,0) and (7,14) are filled **now**, so
   `word_mult = 9` over the whole word; the new **Q** on the col-3 DL is the fat tile. **410**.
4. **`DIVIDUAL`** built *vertically* up/down column 7, reusing the existing centre **U** at (7,7)
   (the row word already placed it). 7 new tiles + 1 reused → the column's 8-cell core: **64**.
5. **`INDIVIDUALIZING`** completes column 7. Both column-7 TWs (0,7) and (14,7) are filled **now** →
   ×9 over the whole word; the new **Z** on the row-11 DL is the fat tile. **410**.

Column 7 needs only **two** plays (4 & 5) where row 7 needed three, because it inherits the centre
tile already placed by play 1 — the elegant part of the cross.

### What the gain is — and is not

Each ×9 multiplies all 15 of its letters, but the 8 reused interior tiles ride at **face value**, so
length is the cheap part; the levers are (a) covering **both** TWs of a line on its finishing play
and (b) a high-value new tile on that line's lone DL (the Q and the Z). This is a 5-play *prefix*:
the two finishers borrow tiles paid for by the low-multiplier connectors (plays 1, 2, 4), so whether
this beats five independent frame-plays is the separate 14-play question, out of scope here.

_Method note: the merge word (play 2) is chosen to maximise the **global** 5-play total, not its own
score, so a merge whose rare letters collide with the two finishers' premium tiles is penalised. The
two finishers + their structural sub-words are bag-coupled over all 35 tiles; the (A,B) word pair is
taken as the coupled-search optimum, then the merge is fitted — a mild greedy step, but the merge
(~130) is small against the ~960 core._
