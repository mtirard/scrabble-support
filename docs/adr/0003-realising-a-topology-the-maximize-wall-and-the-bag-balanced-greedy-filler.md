# Realising a topology into a CSW21 game: the ASP encoding, the `#maximize` wall, and the bag-balanced greedy filler

ADR-0002 fixed the *clean crossing-tree* family and the geometry-only `Topology`,
and left the dictionary fill as "the last and hardest piece." This ADR records
how it was built and what the build measured.

## The ASP encoding (kept, with one improvement over V2)

`solve.rs` builds, per solve, a fresh Clingo program:

- one word per turn: `1 { play(T,C) : cand(T,C) } 1 :- turn(T).`;
- crossing agreement, **projected through the chosen play** so it grounds over
  `edges × 26 × 26` instead of V2's `candidate × candidate` cross-product per edge
  (the latter is part of why V2's monolithic solve blew up):
  `crosschar(T,P,L) :- play(T,C), char(T,C,P,L).` then
  `:- cross(T1,P1,T2,P2), crosschar(T1,P1,L1), crosschar(T2,P2,L2), L1 != L2.`;
- the tile bag with a blank budget the solver spends per letter:
  `{ blanktok(I,L) : letter(L) } 1 :- blankid(I).`, a `blanks_on/2` projection,
  and `:- letter(L), bag(L,B), blanks_on(L,BC), #sum{Cnt,T: play(T,C),contrib(T,C,L,Cnt)} > B + BC.`;
- `char` facts are emitted **only at crossing positions** (the rest never matter),
  keeping grounding small.

Blanks enter the solver purely for *feasibility* (cap relaxation). Their *score*
penalty is applied in a post-step: per-letter overflow over the (remaining) bag
is bounded to the budget by the solver, and those forced blanks are placed on the
lowest-loss tiles (`place_blanks`), then the true score is recomputed with
`fill::turn_score`. This is correct because a blank never changes a word
multiplier — it only zeroes its own tile — so per-tile loss is independent and a
greedy min-loss placement is exact for fixed words.

## Measured: `#maximize` does not scale; grounding does

A single-turn solve over the 7-letter pool, by candidate count:

| pool | with `#maximize` | without `#maximize` |
|-----:|-----------------:|--------------------:|
| 1000 | 0.10 s | 0.036 s |
| 5000 | 1.44 s | 0.18 s |
| 20000 | **68.6 s** | 0.68 s |

Grounding and feasibility are near-linear; Clingo's optimisation branch-and-bound
over a large weighted choice is super-linear (≈quadratic) and is the entire wall.
A 14-turn single-shot solve over full CSW21 pools (34k + 13×42k candidates) never
grounds+optimises in any reasonable time — confirming V2's finding.

## Measured: realizability is a near-exact tile cover

A standard instance places `7 + 13·7 = 98` *new* tiles drawn from a 98-letter bag
plus 2 blanks. So the 14 words' new tiles must form an **anagram of essentially
the entire bag** (±2 wildcard slack). The tail turns have almost no freedom: the
last word must be an exact anagram of whatever tiles remain.

Incrementally solving turn-by-turn (each turn pinned by its committed parent — the
tree gives exactly one parent crossing per turn, so single-turn batches maximise
prefiltering) makes each *solve* fast, but two strategies fail to **close** the
cover:

- **score-`#maximize` per turn** front-loads rare premium letters and *strands*
  awkward letters at the tail;
- score-based pool **capping** (added to dodge the `#maximize` wall) actively
  drops the low-scoring leftover-tile words the tail needs;
- **single-level backtracking** thrashes: the last turn's infeasibility is set by
  the cumulative consumption of all prior turns, which re-solving only its parent
  cannot fix.

On the seed-7 topology both clingo strategies churned thousands of re-solves
without closing.

## Decision: a bag-tracking greedy DFS that spends hard letters first

`solve::realise_greedy` is the practical filler. It is a pure-Rust depth-first
search over turns in tree order that **tracks the remaining bag** and, at each
turn, tries bag-feasible candidate words **hardest-first**, backtracking to the
next-best on a dead end (full DFS, not single-level).

"Hardness" of a word = the sum of its new tiles' point values. Tile value is a
good proxy for how hard a letter is to place later — J/Q/X/Z/K are both
high-value and rare in the dictionary — so preferring hard words **spends the
awkward letters early**, keeping the remaining bag balanced and avoiding a stranded
bad-letter remainder at the unforgiving tail. (Quality is a secondary
score tie-break among equally-hard words.) This is the heuristic a strong human
solver applies when constructing such games by hand.

For a single pinned turn the only constraints are the parent pin and the global
bag, both trivially checkable in Rust; Clingo's `#maximize` neither scales nor
expresses this ordering, so the per-turn choice is done in Rust. Clingo is
retained as the joint *within-batch* solver in `solve::realise` (small batches,
tested), but `realise_greedy` is the default real-instance path.

## Result

On the standard board, seed-7 sparse clean topology, `realise_greedy` closes a
full 14-word CSW21 fill in **~28 ms** (≈24 search steps) — score **1220**, two
blanks (both on the excess Z's of the opener `ZYZZYVA`), every crossing in
agreement and every letter within the bag (independently verified). The hard
letters are all consumed up front (`ZYZZYVA, QUINZHEE, BOMBYXES, TZEDAKAH,
FEIJOADA, JEWELING …`), leaving common-letter words (`OUTLEARN, NITRATOR,
URINATOR`) for the tail.

Realizability is still **not guaranteed** — a geometrically clean topology may
admit no fill, and the greedy DFS reports `None` honestly when it exhausts its
step budget. But the hard-letters-first ordering converts the search from
intractable thrashing into a near-immediate success on realizable topologies.

CLI: `supports 15 7 14 --samples 1 --clean --sparse --seed S --realise [--dict PATH]`.

## Amendment (research/0007): most-constrained-variable visitation order

The Decision above commits turns in **tree/id order**. research/0006 showed the
realiser censors as the bag saturates (m≥12) and that the binding constraints are
*long words* and *crossing hubs* — orthogonal to the value-ordering's tile-value
axis. research/0007 therefore adds a **variable** (which-turn-to-branch-on) lever:
`fail_first_order` is a dependency-respecting topological order taking the most
constrained ready turn first (longest word, then most overlaps). It is now the
**default** (`REALISE_ORDER=tree` restores the old order), lifting the realization
rate 29%→42% over m=12–14 (+10 supports, −1 regression of 72) with *no* change to
achieved scores at m≤8 (where the search never backtracks, the fill is order-
invariant). Hardest-first value ordering is unchanged; the two orderings compose.

