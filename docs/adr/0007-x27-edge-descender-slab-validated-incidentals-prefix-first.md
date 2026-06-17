---
status: accepted (partially reopens ADR-0004)
---

# The ×27 edge: a descender-slab family with validated, sequentially-scored incidental words, prefix-first

> **Scoring note (settled, see the research/0029 amendment).** The V1 decision below
> *deferred* incidental scoring; the research line (0027–0030) lifted that deferral.
> Incidentals **score** as ordinary sequential Scrabble plays — each turn scores the word
> laid plus every cross-word the turn's new tiles form, so a descender foot reused by the
> ×27 fill legitimately scores in both its own turn and the fill's. This is settled real
> Scrabble, **not** a deferred "single-count" model or an open ADR-0004 seam.

A **×27 edge** scores word-multiplier ×27 by newly covering all three triple-word squares of an
edge line (both corners + mid-edge) with one 15-letter play. We pursue it as a feasibility
**curiosity** — "realise a ×27 inside a legal perfect game *at all*" — explicitly **not** for
score (it may or may not beat the 2190 of ADR-0004's family; the ×27 word does ride the full word
multiplier over all 15 letters, and the row-0 DLs at cols 3/11 compound to ×54 on a new tile, so
it is *not* obviously score-dominated — but maximisation is deferred regardless).

## Why ×27 forces a new family (the structural chain)

The argument is dictionary-independent:

1. ×27 needs all three edge TWs newly covered by one word ⇒ the word spans the full edge line
   (15 cells). A perfect-game play lays exactly 7 new tiles ⇒ **8 cells are pre-filled/reused**,
   all interior non-TW columns.
2. **No legal horizontal play can supply an interior edge cell.** A 7-new-tile horizontal play
   spans a contiguous interval $\ge 7$; the only TW-free interior windows are cols {1–6} and
   {8–13}, each length 6 < 7. So every pre-filled interior cell is the **top of a vertical
   descender** — one cell per play.
3. A **Descender** reusing the row-7 **Spine** at $(7,c)$ is an **8-letter word** (the maximal-run
   rule absorbs the spine cell), so the build is: spine (opener + extension) → 8 descenders →
   the ×27 fill.
4. Pigeonhole (8 descenders in two length-6 blocks, max independent set 3 each) ⇒ **$\ge 2$
   adjacent descender pairs**, and an adjacent pair forces seven 2-letter **Incidental words**
   (rows 0–6). This is the first family in the project with incidental words at all.

The four-×9 H is *not* a precursor here: it is forbidden, because col-7's through-word consumes
the mid-edge TW that ×27 needs free. At most **one** ×27 edge fits a perfect game (two ⇒ 16
descenders > 14 plays).

## Decisions

- **Take on incidental-word *validation*, defer incidental-word *scoring*.** This partially
  reopens ADR-0004's blanket deferral of parallel adjacency. Feasibility only needs to *exhibit*
  a legal game with a ×27, so every maximal run $\ge 2$ on the board must be in CSW21 — but no
  total is computed. The H's `geometry_ok` (assert *no* incidental run) inverts into a new
  validator: *enumerate every maximal run and dict-check it*. Multi-word turn **scoring**
  (`Turn.incidental: Vec<Word>`, the seam ADR-0004 left open) stays deferred with maximisation.
- **Minimum-adjacency layout: two pairs + four isolated singles.** Pigeonhole forces two
  adjacencies; we take exactly two (e.g. descenders at `{1,2,4,6 | 8,9,11,13}`), so the slab
  carries 14 forced 2-letter incidentals, not the 28 of an all-pairs layout. Singles brush no
  neighbour and form no incidental.
- **Opener is any valid 7-letter infix of the spine covering the centre column** (not just the
  prefix); the extension fills both sides in one split, gapless play.
- **V1 targets a game *prefix*, not a full game.** Spine + 8 descenders + ×27 fill = 11 plays.
  Bag closure (the hard constraint, per research/0020) and the final 3 bottom plays are deferred:
  v1 proves the ×27-bearing core is constructible against the dictionary; closure is a separate
  step. The eventual closure reuses `fill_closure::solve_budget` and three non-adjacent bottom
  descenders in the separator columns (incidental-free).

## Consequences

- The only genuinely new machinery is the **2×8 block kernel** (TDD): given a foot bigram,
  enumerate pairs of 8-letter words with all seven rows 0–6 valid bigrams. Singles, spine, and
  fill reuse `fill::filter_candidates`, `fill::word_score`, the dict/bag/values primitives;
  `topology.rs`/`solve.rs`/`movegen.rs` are not used (Geometric construction, as in 0019–0021).
- `geometry_ok`'s no-incidental run-scan does **not** transfer; the ×27 validator must collect and
  dict-check incidental runs instead. A run that is not a CSW21 word is a rejection, not a bug.
- If the prefix is constructible but never closes the bag, the finding is "the ×27 core exists but
  does not finalise into a perfect game" — a real, publishable negative on the perfect-game claim.

## Amendment (research/0027): the 3-wide kernel, and adjacency as a *lever* not a cost

The "minimum-adjacency" decision above (two pairs + four singles) treated descender adjacency as
a pure tax to minimise. research/0027 shows it is also a **layout lever**. A **Descender triple**
— three consecutive top columns whose six interior rows are valid 3-letter incidentals — is the
3-wide generalisation of the 2×8 pair kernel, and was the explicitly out-of-scope piece of the
minimum-adjacency stance. It is now **implemented**: `x27::Trigrams` (the 26×26×26 analogue of
`Bigrams`) and `x27::TripleSlab` (`feet_for_top` / `blocks_for_corners`, same budgeted DFS shape
as `Slab`, branching over trigram-valid letter triples). The new transient gate is the **row-0
triple trigram**: outer-first play order lays the two outer columns then the middle one, which
forms the row-0 run from the fill's three letters at the triple columns before the fill exists —
so those three fill letters must be a valid CSW21 trigram (the 3-letter generalisation of the
0024 row-0 pair-top bigram gate).

Crucially, the triple's value was *not* its incidentals. A triple **absorbs a freed separator**:
it lets one half carry only one separator, freeing a separator for col 1 or col 2 — columns the
0026 layouts forced to be a descender pair (and thus a fill bigram gate). That admits the
dictionary's top fill `OXYPHENBUTAZONE` (UB 1508), barred by 0026's `XY` bigram gate, lifting the
sequence-legal ×27+×9 record **2783 → 2832**. Code: `src/bin/spike_x27_triple.rs`; oracle
`docs/research/0027.wl` (PASS). So adjacency layout is now a search dimension, not a fixed minimum.

research/0028 then swept the *whole* adjacency space at once — all C(10,2)=45 separator placements
({3,11}⊆sep + 2 free), with 0, 1, or 2 triples — in `src/bin/spike_x27_struct.rs`. **Two triples**
(`{4,5,6}` and `{8,9,10}`, the only two 3-runs) reach **2837** (oracle `docs/research/0028.wl`,
PASS). This also bounds the *structure* lever: given `{3,11}⊆sep`, the longest run is 3, so no
4-wide kernel is reachable (it would cost a DL worth 27·value, unrepayable), and at most two triples
exist. The fill is already the dictionary maximum (1508), so 2837 is the ceiling of the
descender-structure lever at these bounds.

## Amendment (research/0029): play order is a score lever, 2837 → 2867

The outer-first play order 0026–0028 committed to is not the only one. A **Descender triple** can
also be laid **left-to-right** (c0, c1, c2): when the middle column lands it forms the seven (c0,c1)
2-letter incidentals (scored that turn, and required valid — including the **row-0** transient = the
fill letters there), and the last column forms the seven trigrams. So left-to-right scores *7
bigrams + 7 trigrams* where outer-first scores *7 trigrams* — strictly more where that column pair
is a valid CSW21 bigram at every row 0..6 (new kernel helper `x27::pair_rows_ok`, TDD'd; the 3-wide
analogue of laying a 2×8 pair-block). The symmetric right-to-left scores the (c1,c2) bigrams. This
is a *scoring* refinement, not a search-space one — the feasible boards are 0028's (the final board
is order-independent), re-scored in the best feasible order per triple, outer-first the fallback —
so the record can only rise. `src/bin/spike_x27_order.rs` sweeps the 36 triple-bearing layouts
(0-triple layouts are unaffected, ≤2783) seeded at 2837 and takes the right triple `{8,9,10}`
left-to-right (`(8,9)` = `UT NE DA OK AW BO LO`), lifting the sequence-legal record to **2867**
(oracle `docs/research/0029.wl`, PASS). This amendment also *settles* incidental scoring: the
left-to-right bigrams are real played words and score, exactly as the fill later scores the same
tops — sequential Scrabble, not a double-count and not a deferred ADR-0004 seam. The remaining
open levers are the **×27 bottom edge** (the directional-word asymmetry of a vertical flip — a
different descender dictionary slice) and closure rigour.

## Amendment (research/0030): the ×27 belongs on the BOTTOM edge, 2867 → 2916

The descenders are **directional**. The board's D4 premium symmetry means flipping the ×27 fill
from the top edge (row 0) to the bottom edge (row 14) preserves the premium *geometry* — but a
vertical word reads top-to-bottom, so a vertical flip *reverses* every descender's letter order.
A top-×27 descender needs a word with `W[0]=fill`, `W[7]=spine`; a bottom-×27 descender needs
`W[0]=spine`, `W[7]=fill` — the opposite endpoint assignment, hence a **different dictionary
slice** (CSW21 ≠ reverse(CSW21), and which `(fill,spine)` endpoint pairs are reachable by real,
interior-compatible words differs). The horizontal fill/spine/finish words are unchanged by the
flip; only the descenders flip — so flipping the 2867 board makes its descenders non-words, and
the two edges explore genuinely different board sets. **The bottom set wins**: a richer row-0 ×9
finish (`BRACHYPINAKOIDS`, ×9 = 365, vs the top slice's `CRINGEWORTHIEST` 275) with spine
`QUARTERMASTERS` and the same maxed fill `OXYPHENBUTAZONE` (1508), lifting the sequence-legal
record **2867 → 2916** (+49). Notably the winning triple is **outer-first** — the gain is the
slice itself, not Lever 1's play order (which is carried but unused here).

Implementation reuses the `Slab`/`TripleSlab` kernels **unchanged** via the *reversed-word-slice
trick*: feed them `rev8 = {reverse(w)}`, so a kernel word `R` (with `R[0]=fill`, `R[7]=spine`)
has `D=rev(R)` as the placed descender (`D[0]=spine`, `D[7]=fill`); `D` is a real word iff
`R∈rev8`. The interior-validity, fill-gate, foot-vs-spine, and free-histogram guarantees all
carry over (reversing both columns maps row r↔7−r, fixing the constraint *set*). Only the board
geometry changes: fill at row 14, ×9 finish at row 0, descenders at rows 7..=14 (reused position
0 = spine), the ×9 seed a TOP descender at rows 0..=7, and the incidental rows mirrored to
**8..=14** (row 14 = the new fill transient). New kernel helper `x27::pair_rows_ok_bottom` (TDD'd)
asserts a bigram play order at positions 1..=7 (the bottom mirror of `pair_rows_ok`).
`src/bin/spike_x27_bottom.rs` sweeps all 45 layouts seeded at 2867; oracle `docs/research/0030.wl`
(PASS). With the top vs bottom split resolved in the bottom's favour, the remaining open levers
are **more incidental cross-words** (under the settled sequential model — e.g. wider left-to-right
runs that score a bigram + trigram + … per row) and closure rigour. Incidental *scoring* itself is
settled (see the scoring note up top), not an open model question.

## Amendment (research/0031): the width-4 run is a clean negative, 2916 stands

The "wider left-to-right runs" lever above is now **resolved negatively**. A width-4 descender
run forms a **tetragram** incidental per row on top of the width-3 bigram+trigram, but 4
consecutive descender columns force **freeing** one of the two row-14 DLs (cols 3, 11) — the
fill then reuses that foot and forfeits its DL premium (cost `27·val(P)=81` for col 3,
`27·val(Z)=270` for col 11 on the maxed fill). The freed-DL sweep `src/bin/spike_x27_quad.rs`
(70 width-4 layouts, exactly one of {3,11} freed, seeded at 2916) finds **no** width-4 game
beating 2916: 234,352 closure attempts, **1** width-4 board closes at all (≤2916). The
tetragram constraint is brutal — a 4-letter CSW21 word stacked validly down 6 interior rows of
four adjacent descenders with spine-matching feet that also balances the bag is vanishingly
rare — and the forfeited DL is never repaid. New machinery (TDD'd, 21 `x27` tests): `Tetragrams`,
`QuadSlab`, `quad_rows_ok_bottom`, `trigram_rows_ok_bottom`, and `best_run_order` (simulates all
play-order permutations, picks the highest-scoring sequence-legal one). Oracle
`docs/research/0031.wl` (PASS) confirms the freed-DL costs and that the negative is driven
downstream, not by the (permissive) fill quad-gate. **The incidental-structure lever bottoms out
at 2916.** The remaining open levers are the **end-of-game rack-tile bonus** (a genuinely
missing scoring term — a perfect game leaves 2 of the bag's 100 tiles unplaced, which add to the
out-player's score; handed off separately) and closure rigour.
