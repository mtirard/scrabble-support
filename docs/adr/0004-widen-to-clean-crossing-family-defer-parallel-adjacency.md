---
status: accepted (extends ADR-0002)
---

# Widen to the clean crossing family; defer parallel adjacency

ADR-0002 fixed the target at the *clean crossing-tree* family — one overlap per play, every
word length `K+1`, crossings forming a tree — as realizability scaffolding. To **maximise
score** we lift the single-overlap and fixed-length restrictions to the **clean crossing
family** (multi-overlap, length `≥ K+1`, a crossing *graph* that may have cycles), while
keeping ADR-0002's *clean* exclusions so supports still convert to a topology. Parallel
adjacency (incidental cross-words) is deliberately **not** included yet.

## Motivation: the corrected score model

A perfect game's total decomposes as

```
Total = 700                                   (14 × 50 bingo)
      + Σ_new (val × letter-mult) × word-mult  (premium uplift on the ~fixed 98-tile bag)
      + Σ_reuse  face value                    (the reuse term)
      + Σ_unplaced  face value                 (end-game rack bonus; ADR-0009)
```

The 98 *new* tiles are ~the whole bag, so the base tile-value sum is near-constant across
valid games; score differences come from **premium uplift** and the **reuse term**. A reused
tile scores **face value, no letter or word multiplier**, in *each* later word crossing it
(see `fill::word_score` — reused indices `continue` before premium logic). So one physical
tile on a premium, crossed by several later words, is counted once against the bag but paid
out many times. Reuse also begets **longer words** (more new tiles under one word-mult) and
**word-mult stacking** (one word spanning two DW/TW → ×4/×6/×9). ADR-0002's "exactly one
overlap, length `K+1`, tree only" caps precisely these three levers; widening unlocks them.

The **fourth term** is the real end-of-game rack bonus (ADR-0009): laying the 98th tile
empties our rack while the bag is empty, so the out-player adds the face value of the two
tiles still on the opponent's rack — exactly `BAG` minus the placed letters. It is a
*whole-game* term (assembled in `score_and_report`, not in `word_score`), small in practice
(forfeiting a high tile's premium board value dwarfs its ×1 face bonus), and zero for any
blank left unplaced. On the 2916 record the leftovers are one `T` + one `W` ⇒ **+5**, so the
corrected total is **2921**. Vanilla single-count, no doubling (see `words::rack_bonus_from_placed`).

## Decision: the clean crossing family

Generate and realise **clean crossing supports**: an opener of `K` contiguous tiles, then each
later play is `K` new cells forming one word of length `≥ K+1` via **one or more** overlaps with
earlier *perpendicular* words. The `m` words and their `≥ m−1` crossings form a **crossing
graph** (the tree of ADR-0002 is the acyclic special case, now `Family::Tree`).

The two *clean* exclusions of ADR-0002 are retained — they are what keeps a support convertible:

- **no incidental adjacency** — no new cell brushes occupancy perpendicularly (`new.dilate() \
  span ∩ occ = ∅`), so a play forms no incidental second word; and
- **no collinear merge** — no two reused cells are in-line adjacent. A run of `≥ 2` reused cells
  would be a swallowed *same-line* word; excluding it makes every reused cell an isolated
  perpendicular crossing, which is what lets `topology::span_of` recover the word from
  `new.dilate()` and guarantees the word span is one contiguous in-line run.

`movegen::generate_crossing_moves` implements this (windows of `K` consecutive empties, the word
extended outward through contiguous occupied cells so an overlap may sit at a word end);
`generate_clean_moves`' outputs are a subset. `Family::Crossing` (`--crossing`) selects it in the
sampler; `Family::Geometric` remains the unrestricted family that does **not** convert.

## Decision: the schema seam (`Word` + `Vec<Overlap>`)

`Turn` now holds one `Word { direction, row, col, length, overlaps: Vec<Overlap> }` (was a flat
turn with `overlap: Option<Overlap>`). Scoring splits into `word_score` (one word's
`base × word_mult`, reused cells excluded from both multipliers) and `turn_score`
(`word_score + 50` bingo, so the bonus lives at the turn level). `from_played` traces *every*
reused cell; `solve`'s pin/contrib/blank logic iterates `overlaps`.

`Turn.word` (not flat fields, not `Vec<Word>`) is chosen so that **parallel adjacency is additive
later**: a comb play's incidental cross-words drop in as a future `Turn.incidental: Vec<Word>`
summed alongside `word` via the same `word_score` unit — no consumer re-breaks. This is the
explicit reason for the indirection.

## The explicit "no": parallel adjacency is deferred

Parallel adjacency (laying a word alongside an existing one so each new tile hooks a
perpendicular **incidental cross-word**) is the only thing separating this family from fully
general Scrabble. It is deferred deliberately, not overlooked:

- It is **new scoring semantics**, not a lifted restriction: a turn would score *a set* of words
  (main + every incidental), each with its own validity constraint — a rewrite of `turn_score`
  with no V2 reference port, and a markedly harder realizability oracle (many simultaneous
  short-word constraints per comb play).
- The gain is **bounded**: both families place 98 new tiles and earn the 700 floor + shared
  premium base; only the reuse term differs, and combs raise it by an estimated **~10–25% of
  total**, not a multiple.
- The minimal family already exercises **all three named levers** (multi-overlap reuse, variable
  length, word-mult stacking), so it suffices to stand up the data→predict→characterise program;
  incidental-cross-word density becomes a clean second study once the loop is proven.

Reopen this only with the cost re-derived; the `Turn.word` seam keeps the door open at near-zero
standing cost.

## Consequences

- ADR-0002's single-overlap / fixed-length restriction is lifted; its *clean* conditions and its
  tree subfamily survive (as `Family::Tree`).
- `topology::span_of` carries a debug contiguity assertion documenting the no-collinear-merge
  invariant; a collinear merge reaching the converter is a generator bug, not silently mis-scored.
- The crossing family reaches full 14/14 supports far more easily than the tree (one attempt vs
  many — the wider move set), shifting the bottleneck squarely onto **realizability**: early runs
  show dense crossing supports (longest word 12, many crossings) returning UNSAT against CSW21
  where the sparser tree realises (seed 7 → 1220). That tension is the research signal, not a bug.
