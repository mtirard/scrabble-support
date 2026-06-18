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

### The ×27 edge family (ADR-0007)

**×27 edge**:
An edge line (row 0/14 or col 0/14) whose *three* triple-word squares — both corners **and**
the mid-edge — are all *newly covered by a single 15-letter play*, scoring word-multiplier
$3\cdot3\cdot3 = $ **×27**. Requires the mid-edge TW to be free at play time (not pre-consumed
by a perpendicular through-word), so it is *incompatible* with the four-×9 H's col-7 spine on
that line. _Avoid_: "triple-triple" (reads as the two-TW ×9).

**Spine**:
In a ×27-edge build, the full word on the edge's *parallel centre line* (row 7 for a row-0
×27), laid as opener + one extension — 14 new tiles, hence a single 14-letter word — that every
**Descender** reuses as its foot. The backbone every other play hangs off. _Avoid_: "frame"
(the four-×9 H's term; a spine is one word, a frame is four).

**Descender**:
A vertical play whose top tile lands on the **×27 edge** and whose foot *reuses* the **Spine**
cell $(7,c)$ — necessarily an **8-letter word** (7 new + the reused foot), since the maximal-run
rule absorbs the spine cell below. Each supplies exactly one of the edge word's eight reused
cells. _Avoid_: "filler" (the H's safe-row horizontals; descenders are vertical and
adjacency-bearing).

**Descender pair** (a.k.a. **2×8 word-block**):
Two *adjacent* **Descenders** whose seven shared rows (0–6) each form a valid 2-letter
**Incidental word** — a 2×8 block of two 8-letter verticals plus seven valid bigrams, feet
pinned to the **Spine**. The unit of the slab's incidental tax. The build *minimises* their
count: the eight descenders are laid as **two pairs + four isolated singles** (pigeonhole forces
$\ge 2$ adjacencies, never fewer; singles brush no neighbour and form no incidental).

**Descender triple** (a.k.a. **3×8 word-block**):
Three *consecutive* **Descenders** whose six shared interior rows (1–6) each form a valid
**3-letter** **Incidental word** — the 3-wide generalisation of the **Descender pair** (kernel
`x27::Trigrams` + `x27::TripleSlab`, ADR-0007's deferred piece, implemented research/0027). Laid
**outer-first** (the two non-adjacent outer columns, then the middle column last): the outer pair
form no mutual incidental (gap between them), and the middle completes all six 3-letter rows at
once, so only **trigrams** must be valid, never bigrams. Its purpose is not mainly the richer
incidentals but **layout freedom**: a triple *absorbs a separator*, freeing one (e.g. on col 1)
that a pair-only layout would spend forcing cols 1,2 to be a pair — which admits high-UB fills
the pair bigram gate would bar (research/0027: `OXYPHENBUTAZONE`, lifting the record to 2832).
Like the pair, its **row 0** is a transient: when the middle descender lands it forms the row-0
3-letter run from the **fill's** letters at the triple columns *before* the fill exists, so those
three fill letters must be a valid CSW21 trigram — the **row-0 triple-top trigram gate**, the
3-letter generalisation of the row-0 pair-top bigram gate.
Given `{3,11}⊆sep`, the only two possible 3-runs are left `{4,5,6}` and right `{8,9,10}`, so a
build admits **at most two triples** (research/0028 takes both, reaching 2837) and **no** 4-wide
run (which would cost a row-0 DL worth 27·value). With the fill already at the dictionary maximum,
this bounds the **descender-structure lever**: the open frontier is play order and incidental
*scoring*, not wider blocks.

**Triple play order** (research/0029):
A **Descender triple**'s three vertical descenders can be laid in three incidental-distinct orders
(the final board, hence all *vertical* scores, is identical across them — only the *horizontal*
incidentals differ): **outer-first** (the two non-adjacent outer columns then the middle ⇒ the
middle forms all seven rows-0..6 **trigrams**, the outer columns none — what 0026–0028 assumed),
**left-to-right** (c0, c1, c2 ⇒ when c1 lands it forms the seven **(c0,c1) bigrams**, scored that
turn, then c2 forms the trigrams), and the symmetric **right-to-left** (the (c1,c2) bigrams). A
bigram order scores *7 bigrams + 7 trigrams* vs outer-first's *7 trigrams* — strictly more where
the (c0,c1) [or (c1,c2)] column pair is a valid CSW21 bigram at every row 0..6, **including row 0**
(the descender tops = the fill's letters there, a transient played word before the fill). It is a
*scoring* refinement, not a search-space one: the feasible boards are unchanged, each is re-scored
in its best feasible order per triple (outer-first stays the fallback). research/0029 takes the
right triple `{8,9,10}` left-to-right (`(8,9)` reads `UT NE DA OK AW BO LO`), lifting the record
**2837 → 2867** (kernel gate `x27::pair_rows_ok`).

**×27 bottom edge** (research/0030):
The ×27 fill can sit on the **bottom** edge (row 14) instead of the top (row 0). The board's D4
premium symmetry makes a vertical flip premium-identical, but **descenders are directional** (a
vertical word reads top-to-bottom), so a flip *reverses* every descender's letter order: a
top-×27 descender needs `W[0]=fill, W[7]=spine`; a bottom-×27 descender needs `W[0]=spine,
W[7]=fill` — a **different dictionary slice** (CSW21 ≠ reverse(CSW21)), hence a different — here
**better** — optimum. The horizontal fill/spine/finish are unchanged by the flip; only the
descenders flip, so flipping a top-edge board makes its descenders non-words (the two edges are
*not* isomorphic). The bottom slice reaches a richer row-0 ×9 finish (`BRACHYPINAKOIDS` ×9 = 365)
with spine `QUARTERMASTERS` and the same maxed fill `OXYPHENBUTAZONE`, lifting the record **2867 →
2916** (the winning triple is outer-first — the gain is the slice, not play order). Reuses the
`Slab`/`TripleSlab` kernels unchanged via the **reversed-word-slice trick** (feed them
`rev8={reverse(w)}`, place `D=rev(R)`); only the board geometry flips (fill→row 14, finish→row 0,
descenders→rows 7..14, incidental rows→8..14). Kernel gate `x27::pair_rows_ok_bottom` (positions
1..=7). Incidental *scoring* is settled real Scrabble, not an open model question. The **wider-run**
incidental lever is now closed (research/0031): a width-4 run scores a tetragram per row but forces
freeing a row-14 DL (cost 81 / 270), and the freed-DL sweep beats nothing — **2916 stands**, the
incidental-structure lever bottoms out there (`x27::QuadSlab`/`Tetragrams`/`quad_rows_ok_bottom`
TDD'd; `src/bin/spike_x27_quad.rs`; oracle `docs/research/0031.wl`). Remaining open levers: the
**end-game rack bonus** (above) and closure rigour.
The board score is **2916**; with the **end-game rack bonus** (below) the corrected total is **2921**.

**End-game rack bonus** (ADR-0009):
A perfect game lays 98 of the bag's 100 tiles, so **2 tiles are always left unplaced** — the
opponent's end-game rack. Laying the 98th tile empties our rack (bag empty), so under real
Scrabble the out-player (us) adds the **face value** of those 2 leftover tiles: vanilla
**single-count** `+Σ unplaced`, *not* doubled (the "doubling" intuition is the score-margin
swing, not a rule). The leftovers are exactly `BAG` minus the placed letters; a **blank** scores
0, so a non-zero bonus needs both blanks *placed*. It is a **whole-game** term — `Board::rack_bonus`
fed by `words::rack_bonus_from_placed`, added in `score_and_report`, never inside `word_score`.
Small as a *lever* (forfeiting a high tile's premium board value dwarfs its ×1 face bonus), but a
**correctness** term: on the 2916 board the leftovers are one `T` + one `W` ⇒ **+5 ⇒ 2921 total**.

**Incidental word**:
A word formed *perpendicular to a play by adjacency*, not the play's main word — the thing
ADR-0004 deferred *generating* in the clean-crossing family. The ×27 family is the first to admit
them, and it both **validates** every incidental (each maximal run $\ge 2$ must be in CSW21) **and
scores** it. Scoring is ordinary sequential Scrabble: each turn scores the word laid plus every
cross-word its new tiles form, so a tile contributes face value to every word it helps form, on
the turn that word is laid (a descender foot scores both in its incidental and again when the ×27
fill reuses it). This is settled — *not* a double-count and *not* a deferred ADR-0004 seam (the V1
"validate-but-don't-score" stance was lifted in research/0029; see ADR-0007). _Avoid_:
"cross-word" (ambiguous with a clean **Overlap**).
A **Descender pair**'s incidentals span rows **0–6**: rows 1–6 are gated by the 2×8 block
kernel, but **row 0** (the two adjacent tops) is *not* a final-board maximal run (the ×27 fill
absorbs it into the 15-letter edge word) — yet it **is** a played word *in sequence*, formed by
the second pair-descender *before* the fill (which is necessarily last, reusing all 8 tops). So
the **row-0 pair-top bigram must itself be a valid CSW21 word**; a builder that gates only rows
1–6 produces a *sequence-illegal* game (research/0024: 0023's `UI`/`CA` tops). This transient is
invisible to a final-board run-scan and must be checked separately (a fill-level gate).

**×9 bottom edge** (the scoring bottom of a ×27 perfect game, research/0025):
The *opposite* edge from the ×27 fill, finished as three plays that capture all three of its
TWs — mirroring the four-×9 H's bottom row but seeded by one **Descender** instead of the
col-7 spine. A single bottom descender at a *separator* column $c$ seeds the interior cell
$(14,c)$; an 8-letter **build** $\text{finish}[s..s{+}8]$ ($1\le s\le 6$) laid on row 14 reuses
only that seed and covers the **mid-edge TW** $(14,7)$ with a new tile (build scores **×3**); the
full 15-letter **finish** reuses the build's 8 cells and places both corner TWs anew (finish
scores **×9** over the whole sum). _Why ×9 not ×27_: 8 contiguous interior cells always include
col 7, so the build (not the finish) consumes the mid-edge TW; a ×27 bottom would need 8
scattered descenders, busting the play budget. The finish is a *second "fill"* — chosen first, it
pins the 8 build cells + corners, then build + descender are matched to it.
A second **transient** word lives here (cf. the row-0 pair tops): play order is forced
descender → build → finish, and when the build lands, row 14's maximal run **is** the 8-letter
build, so it must be a valid CSW21 word — yet the finish then subsumes it into one 15-run, hiding
it from the final board. Gate it exactly as the row-0 pair tops are gated.

### Two-player draw games (the new direction, ADR-0010)

**Player**:
One of the two alternating sides of a vanilla 2-player game. Strict alternation maps onto the
existing 14-play schedule: **P1** plays the odd plays (1,3,…,13), **P2** the even (2,4,…,14). A
**Player**'s score is the sum of *their own* plays — main word plus the **Incidental words** they
personally lay that turn (so it inherits the play-order dependence of research/0029). Not a new
geometry; the colouring lives entirely in the **Schedule**.

**Out-player**:
The player who lays the 98th (final) tile and empties their rack with the bag empty — always
**P2**, since play 14 is even. Per ADR-0009 the out-player banks the **face value of the other
player's 2 rack-leftover tiles** (P1 draws the bag's last 2 on play 13 and never plays them).
This is the sole source of score *asymmetry* between otherwise-symmetric sides.

**Play-sum**:
A **Player**'s score *from their own plays* on the single shared board — the sum of the
seven turn-scores (main word + that turn's **Incidental words**) that player laid. Not a
separate board; just the partition of the 14 turn-scores by parity. `final(P1) = playSum(P1)`;
`final(P2) = playSum(P2) + rackBonus`.

**Draw**:
A perfect game whose **final** scores are equal: `final(P1) = final(P2)`. Because the
**Out-player** (P2) collects the rack bonus, equal finals means P1's **Play-sum** must exceed
P2's by exactly that bonus: `playSum(P1) = playSum(P2) + rackBonus`. _Avoid_: "tie",
"balanced game".

**Drawn-game score** (the new objective):
The common final score of a **Draw**. The new search **maximises** it over *perfect* games
(ADR-0010 keeps `m=14, K=7` — a draw is an *added* constraint, never a relaxation) subject to
the draw being satisfiable by an *alternating* **Schedule** of a **Reachable support** — a
*constrained* maximum, strictly no easier than the unconstrained total-score record (2921).
**Current record: 829** (pinwheel #5, total 1658, research/0032) — the first drawn game found.

**Drawability gate hierarchy** (research/0032; each strictly stronger than the last):
1. **Dominance** — `max_single_play ≤ total/2`. One play over half the total is unbalanceable;
   this excludes the ×27/×9 **concentration** geometries outright (ADR-0010 addendum), steering
   the search to the **balanced** family (pinwheel / clean-crossing-tree).
2. **Parity** — `(Σ turn-scores) + rackBonus` **even**, else no even split exists; the geometry
   is *parity-locked out*.
3. **Schedulability** — there must exist a *legal alternating* **Schedule** whose 7/7 split
   actually reaches `total/2`. Parity-feasible boards can still fail this (seed2_0, seed5_0 are
   even yet draw NONE across millions of schedules). _Avoid_: conflating "even total" with
   "drawable".

Empirically, on the balanced family a board that draws at all draws at **exactly `total/2`**
(zero **balance tax**) — balance is free there; the binding question is *which* balanced board
is even **and** schedulable, not how much total a draw sacrifices.

**Schedule legality (the lay-exactly-7 rule)**:
A play order is legal iff every play lays exactly `K=7` new tiles — so a word spanning `L`
cells is playable only when `L−7` of its cells are already covered (the **Opener**, `L=7`,
goes first). This single invariant enforces connection, the per-play tile count, and the
**crossing-ownership** orientation (the earlier of two crossing words owns the shared cell's
premium — the lone order-dependence on a support with no **Incidental words**).

## Relationships

- A **Perfect support** is the disjoint union of exactly $m$ **Plays** (a partition of its cells).
- Each **Play** after the **Opener** must satisfy *connection*; legality of a play depends
  *only* on the current occupancy, never on play history (reachability is memoryless).
- The $D_4$ group (order 8) acts on **Supports**; the **Centre** is its only fixed point.
- In a **Clean crossing support** the $m$ plays and their **Overlaps** form a **Crossing graph**
  with $\ge m{-}1$ edges; the **Clean crossing-tree support** is the minimal-edge ($m{-}1$, acyclic) case.
- A **×27 edge** requires a **Spine** on its parallel centre line and eight **Descenders** reusing
  it; the edge word reuses the eight descender tops as its eight pre-filled cells.
- A col-7 (or mid-edge) through-word and a **×27 edge** are *mutually exclusive* on the same line —
  both want the mid-edge TW. **At most one ×27 edge per perfect game** (two would need 16
  descenders, exceeding the 14-play budget).
- The **×9 bottom edge** sits on the edge *opposite* the **×27 edge** (row 14 to the fill's row 0);
  they share no cells and do not compete for premiums. The ×27 fill dominates value (×27 over the
  full sum), the ×9 finish is the next-largest lever (×9 over the full sum) — so the fill is fixed
  at its dictionary ceiling and the finish maximised subject to bag closure (research/0025).

## Flagged ambiguities

- "good support" — re-resolved (ADR-0005): no longer a hand-tuned order-independent proxy but a
  *predicted* realizability + score, fit from features. The reuse term is now in scope (ADR-0004).
- **Realizability boundary (out of scope):** a *Reachable support* is only an upper bound on a
  dictionary-fillable one. Dense, high-premium supports are the *least* likely to admit a valid
  crossword filling. The count is of geometric supports, never "playable games."
- **"frame" vs "spine":** the four-×9 H has a four-word **frame** (rows 0/7/14 + col 7); the
  ×27 family has a single-word **Spine** (row 7 only). Distinct objects — do not conflate.
