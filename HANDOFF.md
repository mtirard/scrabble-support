# Handoff — MAXIMISE the score of a ×27-edge perfect game

> ⚠️ **THROW-AWAY FILE.** This lives in the repo root only because the originating
> session's `/tmp` will be wiped by a machine restart. It is **untracked and must
> NOT be committed**. The agent who picks this up should **delete it once read**
> (`rm HANDOFF.md`). It duplicates nothing — everything durable is in commits,
> ADRs, and `docs/research/`; this is just the pointer + the next-step framing.

Repo: `/Users/mtirard/Developer/scrabble-support` (Rust + WL, single-dev, stay on
`main`, autonomous commits pre-authorised by `.claude/CLAUDE.md`, **no**
"Co-Authored-By"). `wolframscript` on PATH. CSW21: `/Users/mtirard/Developer/scrabble/CSW21.txt`.
Pre-existing unrelated failure `tests/solve.rs::tail_prop_matches_ground_once`
fails on clean `main` too — not your concern.

## Where things stand (read these — they are the spec, do not re-derive)

The ×27-edge descender-slab family is fully realised as a **feasibility** result.
The decisions and geometry are pinned; **do not re-litigate them**:

- **`docs/adr/0007-*.md`** + **`CONTEXT.md`** (commit `2b1382d`) — the family, its
  glossary (×27 edge, Spine, Descender, Descender pair / 2×8 word-block, Incidental
  word), and the dictionary-independent structural chain. Layout = **2 pairs + 4
  singles**, descenders at cols `{1,2 | 4,6 | 8,9 | 11,13}`, separators `{3,5,10,12}`,
  TW cols `{0,7,14}`, spine row 7 cols 0..=13.
- **`docs/research/0022-*.md`** — the 11-play prefix (bag deferred).
- **`docs/research/0023-*.md`** — **closure achieved**: a full 14-play perfect game
  with a ×27 edge, 98 tiles, 2 blanks, all 25 runs valid CSW21, scoring **2393**
  (above the four-×9 "H" family's 2190 from `0021`). This is **feasibility-first**
  (the first close the scarce-letter sweep reaches), **not** a searched maximum.
  Board: `reports/spike_x27_close.md` (untracked scratch — leave it untracked).

Code already in place (committed):
- `src/x27.rs` (TDD'd) — `Bigrams`; `Slab::blocks_for_top` (foot-bigram discovery);
  `Slab::blocks_for_corners` (ALL interior-varying blocks for fixed corners — the
  bag-balancing freedom); `maximal_runs` / `invalid_runs` (inverted validator).
- `src/bin/spike_x27.rs` — prefix builder (0022). **NB: just migrated to the new
  `board` module** (uses `board::{Board, Play}`); uncommitted working-tree change.
- `src/bin/spike_x27_close.rs` — the closure sweep (0023). Bag-aware, scarce-first,
  multiset exact-cover via `fill_closure::solve_budget` with the two pairs
  pre-resolved into "super-slots". Has an indicative `score()` fn already.

## Your task: MAXIMISE, freeing the layout as a lever

The user's framing (now in effect): closure is proven, so the **ADR-0007 layout may
now be freed** to push the score. This is the agreed next lever — it is NOT
re-litigating the family; it is the maximisation phase the ADR anticipated. Treat
"beat 2393, ideally by a wide margin, with a proven-within-bounds maximum" as the goal.

Levers, roughly in impact order (verify empirically, don't trust this ranking):
1. **The ×27 FILL dominates** (it booked 1319 of 2393 in the feasibility game).
   Row-0 has **DL at cols 3 and 11**; col 3 is a *separator* (a NEW fill tile), so a
   high-value letter there is ×2-letter then ×27-word. Driving fill selection to
   maximise its own play score (Q/Z/J/X on the DL/new cells) is the single biggest
   knob. `QUIZZIFICATIONS` already plants Z on the col-3 DL.
2. **Free the layout**: which separator column is left without a bottom descender;
   pair vs single placement; potentially **descending triplets** / richer incidental
   blocks (ADR-0007 deferred these) for more scored incidentals. Each layout change
   alters the incidental tax and the bag balance — both must still close.
3. **Blank placement**: blanks score 0, so the ≤2 blanks should land on low-value
   cells, never on a premium-multiplied high-value tile. The current `score()` greedy
   blank assignment is *first-seen*, not score-aware — fix this for maximisation.
4. **Premium-aware spine / descender choice** for the 8 interior descenders (where
   points leak — mostly low-premium interior columns).

### Recommended mechanism

Model on **`src/bin/spike_perfect.rs`** (the 0021 maximiser): branch-and-bound over
"frames" (here: fill + spine + layout choice) in **descending score-upper-bound**
order, attempt bag closure on each (reuse the `spike_x27_close.rs` machinery), keep
the best total; prune a frame once `upper_bound ≤ best`. The fill's own score is a
cheap, dominant component of the bound. Convert `spike_x27_close.rs` from
first-match to score-ranked, or write `spike_x27_max.rs` beside it.

**Strongly consider adopting `src/board.rs`** (new module — `Board`, `Play`,
`word_score`/`play_score`/`turn_score`, `place_blanks`, `runs`/`invalid_runs`,
`render`, `score_all`). It abstracts the ad-hoc 15×15 grid + manual `word_score`
bookkeeping that `spike_x27_close.rs` currently open-codes, and `spike_x27.rs` was
just migrated to it. Doing the maximiser on `Board` will be cleaner and less
error-prone than copying the grid plumbing.

## Hard-won correctness notes (heed these)

- **THE BAG: S = 4, not 2.** `words::BAG` is the correct standard distribution
  (98 letters + 2 blanks). A WL verification with a mistyped `S->2` bag burned real
  time chasing a non-existent solver bug in this session — the program was correct.
  Any independent oracle MUST match `words::BAG`.
- **The bag is the binding constraint.** 98 tiles placed, only 2 tiles + 2 blanks of
  slack. Maximisation must still anagram the whole bag; you cannot chase score
  free of closure. ~48 of 98 tiles sit in doubly-pinned descenders.
- **Determinism**: `blocks_for_corners` bucketing is HashMap-ordered; candidate
  lists are sorted before solving so results reproduce. Keep that property.
- **Always re-validate** with the inverted validator (`board::invalid_runs` /
  `x27::invalid_runs`) AND an independent WL run-scan + multiset/blank count.

## Output / housekeeping

- New findings → `docs/research/0024-*.md` in the STATUS/result/method style of 0019–0023.
- Board scratch → `reports/` (untracked; leave it so).
- Commit autonomously as you go.
- **Delete this `HANDOFF.md` once you have read it.**

## Suggested skills

- **grill-with-docs** — once the layout-freeing maximisation strategy crystallises,
  to pin the decisions and record the outcome's implications for the perfect-game
  claim (update ADR-0007 / CONTEXT.md as the score story firms up).
- **tdd** — if descending-triplets / richer incidental blocks need new kernel
  machinery in `x27.rs` (as `blocks_for_corners` was TDD'd this session).
