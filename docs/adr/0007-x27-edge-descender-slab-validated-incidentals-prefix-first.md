---
status: accepted (partially reopens ADR-0004)
---

# The ×27 edge: a descender-slab family with validated (unscored) incidental words, prefix-first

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
