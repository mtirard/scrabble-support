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

**Clean crossing support**:
The realizable family the filler targets (ADR-0004): opener of $K$ contiguous tiles, then
each later play is $K$ new tiles forming *one* word of length $\ge K{+}1$ via *one or more*
**Overlaps** with earlier *perpendicular* words, with *no incidental adjacency* and *no
collinear merge*. Every play forms exactly one word; the $m$ words and their ($\ge m{-}1$)
crossings form a **Crossing graph** rooted at the opener. The widest family that still
converts to a **Topology**. _Avoid_: "crossing support" unqualified ("clean" is load-bearing);
"clean support" (ambiguous with the legality predicate).

**Clean crossing-tree support**:
The *acyclic* special case (ADR-0002): every later play has **exactly one** overlap and length
exactly $K{+}1$, so the crossings form a **tree** ($m{-}1$ edges) rooted at the opener. The
original target family; `Family::Tree`. The general clean crossing family is `Family::Crossing`.

**Crossing graph**:
The graph whose nodes are a support's plays and whose edges are its **Overlaps**. A tree for a
clean crossing-tree support; a clean crossing support may add edges (cycles). Its *cyclomatic
number* ($\text{edges} - (m{-}1)$) measures distance from a tree.

**Overlap**:
An already-occupied cell a later play reuses — a *perpendicular* crossing point with an earlier
word. Reused, so it costs no new tile and lengthens the word by one. A clean crossing-tree play
has exactly one; a general clean crossing play may have several (but never two **in-line**
adjacent — that would be a *collinear merge*, out of family). Distinct from a general *reused
tile*.

**Collinear merge** (excluded):
A later play extending or absorbing an earlier *same-line* word — equivalently, a run of $\ge 2$
in-line-adjacent reused cells in one word. Excluded from the clean crossing family: every reused
cell must be an isolated perpendicular crossing. (Distinct from *incidental adjacency*, which is
perpendicular brushing; both are excluded, for different reasons.)

**Topology**:
The geometry-only skeleton a dictionary filler solves over: per turn `{id, word{direction, row,
col, length, overlaps[{index, cross{turn, index}}]}}`, letters unknown. Emitted by `topology.rs`
from a clean crossing support's play order. _Avoid_: game (a topology has no words yet).

**Realisation** (a.k.a. **Fill**):
An assignment of an actual CSW21 word to every turn of a **Topology** such that
crossing letters agree and the new tiles fit the tile bag (with ≤2 blanks),
carrying a real Scrabble score. Produced by `solve::realise_greedy` (ADR-0003).
_Avoid_: "solution" (ambiguous with the geometric enumeration).

**Hardest-first** (the bag-balance heuristic):
The realiser's *value* ordering (ADR-0003): the 98 new tiles must nearly *anagram
the whole bag*, so within a turn the search tries the awkward letters (high tile-
value: J/Q/X/Z/K…) *early*, keeping the remaining bag balanced and avoiding a
stranded bad-letter remainder at the tail. The opposite of score-maximising, which
strands them. Distinct from **Fail-first**, the *variable* ordering.

**Fail-first** (most-constrained-variable ordering):
The realiser's *variable* ordering — which turn to branch on next (research/0007,
ADR-0003 amendment; the default since). Among turns whose overlap parents are all
committed, branch on the most constrained — *longest word, then most overlaps* (the
domain-shrinking features research/0006 found bind realizability) — so dead ends
surface before the easy, high-freedom turns are spent. Tree/id order does the
reverse (unconstrained opener first); fail-first lifts the m=12–14 realization rate
29%→42%. Orthogonal to and composes with **Hardest-first** (value ordering).

**Randomized restarts** (the realiser's third lever):
A *value*-ordering randomization (research/0009; `REALISE_ORDER=restart`). The variable
order stays **Fail-first**; within it each turn draws a *Gumbel-perturbed* **Hardest-first**
order (a Plackett-Luce sample at temperature `temp`) rather than the deterministic one, and
the greedy DFS is re-seeded to a per-restart step cap until the budget is spent. Lifts the
m=12–14 realization rate 41.7%→54.2%; a `temp=0` control (randomization off) falls *below*
fail-first, pinning the win on the randomization, not the restart loop. Each realised support
is a **feasibility witness**; restarts are *not* a completeness oracle (still 0 `Exhausted` at
m≥12). Opt-in probe; the default realiser is unchanged.

**Good support**:
A support predicted to admit a high-scoring **Realisation**. Direction sharpened (ADR-0005):
instead of one hand-tuned order-independent proxy, fit predictors of *realizability* and *score*
from a wide feature set. The **reuse term** — once excluded from the proxy — is now a *primary*
score lever (ADR-0004), not out of scope. The old order-independent proxy is **replaced**:
`score::features` now reads the **Topology** (premiums count new tiles only, word-multipliers
stack per word, reuse and the crossing-graph cyclomatic number are first class), and
`score::upper_bound` is the analytic, solver-independent score ceiling (ADR-0005's primary
target) — best tiles paired with each cell's fixed multiplier *leverage*. The gap from this
ceiling to a realised score is the **lexical tax**.

**Greedy calibration** (ADR-0005 Decision 3; `calibrate`, CLI `--calibrate`):
Two numbers that say how solver-tuned the dataset's labels are, measured against an exact
clingo oracle (`docs/research/0001`). The **false-UNSAT rate** is the fraction of greedy
`Exhausted` verdicts that a *complete* clingo feasibility search proves fillable — **0%**, and
structurally so (overlaps only ever point to earlier turns, so greedy's DFS is complete). The
**score gap-to-optimal** is the **blank-free ceiling** (clingo's `#maximize` objective over each
turn's top-`cap` words, greedy's own words unioned in — *not* the post-blank `Fill::score`, which
can dip below greedy) minus greedy's achieved score: an upper bound on greedy's suboptimality,
measured at **~12–15%**. Conclusion: realizability is trustworthy; achievable-score is a biased
proxy and stays a *secondary* target.

## Relationships

- A **Perfect support** is the disjoint union of exactly $m$ **Plays** (a partition of its cells).
- Each **Play** after the **Opener** must satisfy *connection*; legality of a play depends
  *only* on the current occupancy, never on play history (reachability is memoryless).
- The $D_4$ group (order 8) acts on **Supports**; the **Centre** is its only fixed point.
- In a **Clean crossing support** the $m$ plays and their **Overlaps** form a **Crossing graph**
  with $\ge m{-}1$ edges; the **Clean crossing-tree support** is the minimal-edge ($m{-}1$, acyclic) case.

## Flagged ambiguities

- "good support" — re-resolved (ADR-0005): no longer a hand-tuned order-independent proxy but a
  *predicted* realizability + score, fit from features. The reuse term is now in scope (ADR-0004).
- **Realizability boundary (out of scope):** a *Reachable support* is only an upper bound on a
  dictionary-fillable one. Dense, high-premium supports are the *least* likely to admit a valid
  crossword filling. The count is of geometric supports, never "playable games."
