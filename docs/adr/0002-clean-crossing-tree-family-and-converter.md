# Target the clean crossing-tree family; convert supports to a topology for an incremental dictionary fill

The enumerator (ADR-0001) counts *geometric* supports and scores them by a structural
proxy. To turn a support into an actual CSW21 game with a real score we restrict to the
only subclass with a hope of a valid dictionary filling, and build a converter that hands
that geometry to a filler.

## Decision: the "clean crossing-tree" support family

We generate and realise **only** clean crossing-tree supports:

- the **opener** is `K` contiguous tiles through the centre (one word, length `K`);
- every later play is `K` new tiles that, together with **exactly one** already-occupied
  **overlap** cell, form one word of length `K+1` in a single line, crossing **exactly one**
  earlier (perpendicular) word at that overlap, with **no incidental adjacency**.

So each turn forms exactly one word, the `m` words and `m-1` crossings form a **tree** rooted
at the opener, and the cell budget still closes: `K + (m-1)·K = m·K = 98` for the standard
instance. This matches the existing `scrabble` V2 model and is the only family for which a
valid crossword fill is plausible (dense blobs form many incidental words and almost never
admit one). Realizability remains out of scope as a *guarantee* — it is the central risk —
but this family is where the odds live; mitigate further by preferring sparse topologies,
few crossings, and `K+1`-letter words (no 15-letter words).

The bitboard characterisation of a clean play onto occupancy `occ`, over each window of
`K+1` consecutive in-line cells (`span`):

1. `popcount(span ∩ occ) == 1` — exactly one crossing cell;
2. the two **in-line** cells flanking the span are empty — the word is exactly `K+1` long,
   never a collinear *extension* of an existing word;
3. `(new.dilate() \ span) ∩ occ == ∅` — no new cell brushes occupancy perpendicularly
   (no incidental second word).

Condition 2 is not subsumed by 3: when the overlap sits at a word **end**, the far flank
touches the overlap (not a new cell), so 3 alone would admit a 15-letter run. (`tests/clean.rs`
caught exactly this — a "crossing" that was actually parallel.)

`generate_clean_moves` (in `movegen.rs`) implements this; `--clean` switches the sampler to it.

## Decision: a geometry-only topology + incremental fill (filler built — see ADR-0003)

`topology.rs` replays a sampled support's play order and emits, per turn:
`{id, direction, row, col, length, overlap{index, cross{turn, index}}}`. Letters are unknown
(all turns free), so unlike V2 we do **not** pin overlap *tile letters*; the `cross` pointer
gives the perpendicular crossing as an `intersect`-style letter-agreement edge, and `index`
gives the reused position for tile-bag accounting. The plan (not yet implemented) is an
**incremental** Clingo fill — a few turns at a time, committing solved turns — reusing V2's
`rules.lp` formulation (intersection agreement + `tile-bag ≤ cap` + `#maximize`) with
aggressive per-turn candidate pre-filtering. A monolithic 14-word solve is infeasible; the
global optimum is not required, only a good valid fill.

## Measured: clean-tree supports are reachable but markedly harder to sample

Sparse-biased randomised DFS reaches a full 14/14 clean support on essentially every seed,
but a single successful attempt costs ~30 ms–15 s and a *failed* attempt can burn the whole
200k-node budget before restart — versus the dense regime's uniform sub-millisecond
completion (ADR-0001 §existence). The clean constraint prunes the move set hard, so the DFS
backtracks heavily near full depth. Consequence: tests pin a fast seed and a small attempt
cap; the realisation pipeline should hand-pick a few topologies rather than mass-sample.
