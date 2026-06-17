# 0030 — The ×27 belongs on the BOTTOM edge: the directional-word asymmetry lifts the perfect game to **2916**

> **STATUS: FINDING.** The board has full D4 premium symmetry, so flipping the ×27 fill
> from the top edge (row 0) to the bottom edge (row 14) keeps the premium *geometry*
> identical — but **words are directional**. A vertical descender reads top-to-bottom, so
> a vertical flip reverses every descender's letter order, drawing them from a **different
> dictionary slice** (a word's reversal is rarely a word). That different option set has a
> **better optimum**: the bottom-edge sweep lifts the sequence-legal ×27+×9 record
> **2867 → 2916** (+49). The win rides the same maxed fill `OXYPHENBUTAZONE` (1508) but a
> genuinely different slice — spine `QUARTERMASTERS`, finish `BRACHYPINAKOIDS` (×9 = 365,
> vs 0029's `CRINGEWORTHIEST` 275), build `PINAKOID`, layout `sep {1,3,8,11}` / one triple
> `{4,5,6}` (outer-first) / pairs `(9,10)+(12,13)` / single `{2}`. Code:
> `src/bin/spike_x27_bottom.rs`, kernel helper `x27::pair_rows_ok_bottom` (TDD'd). Board:
> `reports/spike_x27_bottom.md`. Oracle: `docs/research/0030.wl` (**PASS,
> sequence-legal**). The lead over the four-×9 "H" (2190) is now **726**.

## The result (sequence-legal, 2916)

```
     0  1  2  3  4  5  6  7  8  9 10 11 12 13 14
 0   B  R  A  C  H  Y  P  I  N  A  K  O  I  D  S   row 0  FINISH BRACHYPINAKOIDS ×9 (build PINAKOID ×3)
 1   .  .  .  .  .  .  .  .  .  .  .  V  .  .  .
 2   .  .  .  .  .  .  .  .  .  .  .  E  .  .  .   col 11 top-seed DESCENDER  OVERFINE (finish O→spine E)
 3   .  .  .  .  .  .  .  .  .  .  .  R  .  .  .
 4   .  .  .  .  .  .  .  .  .  .  .  F  .  .  .
 5   .  .  .  .  .  .  .  .  .  .  .  I  .  .  .
 6   .  .  .  .  .  .  .  .  .  .  .  N  .  .  .
 7   Q  U  A  R  T  E  R  M  A  S  T  E  R  S  .   row 7  SPINE  QUARTERMASTERS (opener MASTERS)
 8   .  .  N  .  A  J  I  .  .  o  R  .  E  E  .   blanks: o(8,9), b(9,4)
 9   .  .  T  .  b  E  G  .  .  L  I  .  N  A  .
10   .  .  I  .  O  C  A  .  .  I  F  .  E  W  .
11   .  .  L  .  U  T  U  .  .  D  O  .  G  O  .
12   .  .  O  .  L  I  D  .  .  E  L  .  A  M  .
13   .  .  G  .  E  V  O  .  .  S  I  .  D  E  .
14   O  X  Y  P  H  E  N  B  U  T  A  Z  O  N  E   row 14 FILL  OXYPHENBUTAZONE ×27
```

| group | plays | score |
|---|---|---|
| spine + opener | P1–P2 | `MASTERS` 70 + `QUARTERMASTERS` 128 |
| single col 2 | P3 | `ANTILOGY` desc 76 |
| pair `(9,10)` | P4–P5 | left 62 + right **+7 incidentals** 94 |
| pair `(12,13)` | P6–P7 | left 72 + right **+7 incidentals** 106 |
| triple `{4,5,6}` (**outer-first**) | P8–P10 | outer 4,6 (70, 63) + middle 5 **+7 trigrams** (127) = 260 |
| ×27 fill | — | `OXYPHENBUTAZONE` — **1508** |
| top edge (row 0) | — | top-seed desc col 11 (80) + ×3 build `PINAKOID` (95) + ×9 finish `BRACHYPINAKOIDS` (**365**) |

**14-play total = 2916.** Note the triple here is **outer-first** — the +49 over 2867 is
*not* a play-order gain (Lever 1) but the **different bottom-edge slice** itself: a
higher-scoring spine/finish/descender combination that the top-edge orientation cannot
reach. Lever 1's per-triple play-order machinery is carried (and still available), but the
winning board doesn't need it.

## Why the bottom edge is a different problem (not an isomorphic flip)

The premium grid has full D4 symmetry, so a vertical flip (row r ↔ 14−r) maps premium
squares onto premium squares — the *arithmetic* of any board equals its flip's. The naive
conclusion "so the bottom edge is isomorphic, nothing new" is **wrong**, because a vertical
word is read top-to-bottom and a flip **reverses its letters**:

- **Top-×27** (0026–0029): a column-`c` descender reads `[fill@row0 … spine@row7]`, so it
  needs an 8-letter word with `W[0]=fill letter`, `W[7]=spine letter`.
- **Bottom-×27** (here): the descender hangs spine(row7)→fill(row14), still read
  top-to-bottom, so it needs `W[0]=spine letter`, `W[7]=fill letter` — the *opposite*
  endpoint assignment. Since CSW21 ≠ reverse(CSW21), which `(fill, spine)` endpoint pairs
  are reachable by real words — and which descender pairs/triples are bigram/trigram
  compatible, and which fills/spines/finishes pass the gates — all **differ**. The
  horizontal fill/spine/finish words are unchanged by a V-flip; only the vertical
  descenders flip. Flip the 2867 board and almost every descender becomes a non-word, so
  the flipped board is illegal: the two edges explore genuinely different board sets.

That different set has a higher optimum here. Concretely: the bottom slice admits the spine
`QUARTERMASTERS` with a `BRACHYPINAKOIDS` finish (×9 = 365), a far richer row-0 edge than
the top slice's best (`UNRESERVEDNESS`/`CRINGEWORTHIEST`, ×9 = 275), while still carrying
the maxed `OXYPHENBUTAZONE` fill and eight bottom descenders that pass every gate.

## The reversed-word-slice trick (how the kernels are reused unchanged)

The existing `Slab` / `TripleSlab` block kernels (and almost all of the 0029 spike) are
reused verbatim by feeding them the **reversed** 8-letter word list `rev8 = {reverse(w)}`.
A bottom descender `D` (reads spine→fill, `D[0]=spine`, `D[7]=fill`) has reverse `R=rev(D)`
with `R[0]=fill`, `R[7]=spine` — exactly the *top-×27* shape the kernels expect. For `R` to
be a legal placement, `D=rev(R)` must be a real CSW21 word ⇒ feeding the kernels `rev8`
makes `R` range over reverses of words, so `D=rev(R)` ranges over words. The guarantees
carry over (proven, not assumed):

- **Interior validity preserved.** Reversing both columns of an adjacent pair maps row
  r↔7−r, so the *set* of interior incidental rows {1..6} is unchanged ⇒ the kernel's
  per-row bigram/trigram interior validation is identical.
- **Fill gate identical.** Fill letters = `D[7]` = `R[0]` = the kernel's "tops" ⇒ the
  `trigrams.ok(f[t0],f[t1],f[t2])` top-trigram gate and the `bg.ok(f[cl],f[cr])` pair
  bigram gate are byte-for-byte correct, now read at row 14 instead of row 0.
- **Foot = spine.** `R[7]=D[0]=spine` ⇒ the existing feet-vs-spine compatibility matching
  is correct.
- **Free histogram.** `hist_excl(D,0)` (exclude the spine endpoint) = `hist_excl(R,7)` as
  multisets ⇒ the free-tile bag bookkeeping is unchanged in magnitude.

So the enumeration/closure is the existing code over `rev8`. What changes is purely the
**board geometry** (`close_from_prep` / `all_words` / `score_and_report`): the fill lays at
row 14, the ×9 finish at row 0, the eight descenders at rows 7..=14 (`board.lay('V',7,col,
D)`, reused position 0 = spine), and the ×9 **seed** is now a TOP descender at rows 0..=7
(reused position 7 = spine). The horizontal incidental rows mirror from 0..=6 to **8..=14**
(row 14 = the new fill transient, the analogue of the old row-0 transient). Singles and the
seed bucket re-key to the mirrored endpoints (singles by `(fill, spine)` storing the
board-oriented word directly — a single has no interior gate, so no reversal; the seed by
`(finish, spine)`).

## Play order on the bottom edge (Lever 1, carried)

Lever 1 (research/0029) is preserved: each Descender triple is scored in its best *feasible*
play order — outer-first (7 trigrams), left-to-right (the seven (c0,c1) bigrams + the
trigrams), right-to-left (the (c1,c2) bigrams) — now asserted at board rows **8..=14** via
the new kernel helper `x27::pair_rows_ok_bottom` (positions 1..=7 of the board-oriented
descender, i.e. interior rows 8..13 plus the **row-14 fill transient** at position 7; the
spine endpoint at position 0 is excluded). `pair_rows_ok_bottom(D_a, D_b)` equals
`pair_rows_ok(rev(D_a), rev(D_b))`, the bottom mirror checked directly on the board words.
The 2916 winner's triple is outer-first, so play order contributes nothing here — but the
machinery is in place for any bottom layout where a bigram order is both legal and richer.

## Why every incidental legitimately scores (it's real Scrabble)

This is ordinary sequential Scrabble scoring, not a double-count to apologise for. Each
*turn* scores the word laid plus every cross-word the turn's new tiles form with tiles
already on the board, so one physical tile contributes its face value to every word it
helps form, on the turn that word is laid. The row-14 incidentals are real played words —
formed by the descenders' feet before the fill exists — so they score; the fill then
scores those same feet again inside its 15-letter ×27 word when it is laid across them.
Counting a foot in both turns is exactly what Scrabble does. There is no deferred
"single-count" model and nothing to net out — the scoring is settled and correct.

## Verification

- **In-spike**: the accepted board passes `board::invalid_runs` (all 30 maximal runs ∈
  CSW21); 98 tiles; 2 blanks. Each triple's chosen order's transients are enforced by
  construction (outer-first ⇒ `TripleSlab`-over-`rev8` trigrams + the row-14 trigram gate;
  a bigram order ⇒ additionally `x27::pair_rows_ok_bottom`).
- **Independent oracle** (`docs/research/0030.wl`, parses the report, shares no code): 30
  runs ∈ CSW21; 98 tiles; 2 blanks vs the standard bag (**S=4**); the row-14 triple-top
  trigram `HEN` valid; the 6 interior trigrams `AJI BEG OCA UTU LID EVO` valid; the pair
  row-14 transient bigrams `TA`,`ON` valid; build `PINAKOID` covers (0,7) with corners
  free; the fill `OXYPHENBUTAZONE` sits on **row 14** and the finish `BRACHYPINAKOIDS` on
  **row 0** (the directional flip confirmed); `{3,11}⊆sep`. Verdict: **PASS,
  sequence-legal**.

## Honest bounds

Best-found-within-bounds, not a proven maximum (score-greedy closure; heuristic
`OTHER12_UB=1350`; `MAX_SPINES=250`; `TRIPLE_BUDGET=2M`; same constants as 0029). The full
sweep ran — all 45 separator layouts (0/1/2 triples), B&B-stopped at fill 171/5921 once the
fill UB dropped below the running best; ~29.6M closure attempts, 408 closures. Unlike 0029,
0-triple layouts were **not** assumed below the seed (the bottom edge is a different slice);
they were swept and none beat 2916. As before every improvement rides the single top fill
(1508). Compare against the top-edge record **2867**.

## What's left (deferred levers, in impact order)

1. **More incidental cross-words** — under the settled sequential scoring model, build
   boards + play orders that form *more* valid incidentals (e.g. a width-*k* descender run
   laid left-to-right scores a bigram + trigram + … + *k*-gram per row). This is the live
   scoring lever; incidental scoring itself is settled, not a deferred model question.
2. **Rigour** — a proven `OTHER12_UB` and score-optimal closure (out of scope per the
   project's stated priorities).
3. **Other edge/orientation flips** — the four D4 images of the bottom-×27 are isomorphic
   to it (a horizontal flip / 180° rotation reverses the *horizontal* fill/finish/spine,
   which are themselves directional, but the analysis is symmetric); the top vs bottom split
   is the only one that changes the *descender* slice, and it is now resolved in the bottom's
   favour.
