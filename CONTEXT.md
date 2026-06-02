# Scrabble Perfect Supports

A research/experimentation project that enumerates the tile-placement patterns
("supports") reachable by a *perfect game* of Scrabble — one where every move plays
the entire rack. Letters and words are ignored; only occupied cells and placement
legality matter. Goal: total enumeration where feasible, otherwise discovery of
high-scoring ("good") supports.

## Language

**Support**:
A set of occupied cells; specifically an edge-connected polyomino containing the centre.
_Avoid_: position, board state (when meaning the cell-set abstractly)

**Cell**:
A single board square at $(r,c)$. Distinct from a *tile* (the physical piece on it).

**Centre**:
The unique board square $(\lfloor N/2\rfloor, \lfloor N/2\rfloor)$; H8 on a 15×15 board.
The fixed point of the $D_4$ symmetry group.

**Play** (a.k.a. **block** $B_i$):
A single move depositing exactly $K$ *new* tiles in one line, satisfying *empty*,
*gapless* (the spanned interval is fully occupied afterward), and *connection* (a new
cell touches an existing one). _Avoid_: move (when ambiguous with the sequence), word.

**Reused tile**:
An already-placed cell lying inside a later play's span; it lengthens the word without
counting against the $K$ new tiles.

**Opener**:
The first play, onto an empty board: $K$ *contiguous* cells covering the centre. The sole
play exempt from the connection rule.

**Perfect support**:
A centred, edge-connected polyomino of $M = m\cdot K$ cells that is the union of $m$ plays,
each legal in sequence with the opener through the centre. Standard: $K{=}7, m{=}14, M{=}98$.

**Parameters** $(N, K, m)$:
Board size, rack size, move count. Toy validation instance $(7,3,\cdot)$; target $(15,7,14)$.

**Reachable support**:
A support for which there exists *some* partition into $m$ plays and *some* legal schedule.
The set the generator is meant to enumerate. Distinct from merely *geometrically connected*.

**Witness-finder**:
An independent oracle that, given a bare cell-set (no partition, no order), searches for
*any* partition + schedule proving reachability. Shares no code with the generator and
discovers its own partition — the external check on false positives. _Avoid_: validator,
replay checker (those trust the generator's move stack).

**Good support** (deferred):
A high-scoring support under a *deferred, tunable structural proxy* — order-independent
features of the final cell-set (premium hits, total maximal-word-length). The order-dependent
"reuse re-scoring" effect is out of scope for the proxy. Filterable by ad-hoc queries
(longest word, max block size, premium counts).

## Relationships

- A **Perfect support** is the disjoint union of exactly $m$ **Plays** (a partition of its cells).
- Each **Play** after the **Opener** must satisfy *connection*; legality of a play depends
  *only* on the current occupancy, never on play history (reachability is memoryless).
- The $D_4$ group (order 8) acts on **Supports**; the **Centre** is its only fixed point.

## Flagged ambiguities

- "good support" — resolved: a deferred, tunable *order-independent structural proxy*; not
  a true score (letters are out of scope). Temporal "reuse re-scoring" excluded.
- **Realizability boundary (out of scope):** a *Reachable support* is only an upper bound on a
  dictionary-fillable one. Dense, high-premium supports are the *least* likely to admit a valid
  crossword filling. The count is of geometric supports, never "playable games."
