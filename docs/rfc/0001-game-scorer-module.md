# RFC 0001 — Extract a `game` scoring module (deepen the whole-game scorer)

> **Status: implemented (0033).** `src/game.rs` ships `score_game` + `analyse_draw`
> with boundary tests (tracer, score-aware blank ⇒ 0, draw split + parity gate) and a
> **2921 regression** that reconstructs the bottom-edge record board and matches every
> per-turn line of `reports/spike_x27_bottom.md`. All 8 `spike_x27_*` bins now call
> `game::score_game`; `score_aware_blanks` moved into the module. The 7 previously
> bonus-less bins now apply the ADR-0009 rack bonus — their **next run** will report
> totals raised by the unplaced-tile face value; the stale numbers in `reports/` for
> those bins must be regenerated deliberately (a separate step, needs the dictionary).

> Filed as a local doc (this repo has no GitHub remote; `docs/` is its issue
> tracker). Architectural RFC produced by the improve-codebase-architecture pass
> of 2026-06-17, ahead of the perfect-drawn-game direction (ADR-0010).

## Problem

The function that scores a **complete sequenced perfect game** — turn-by-turn word
scores + the per-turn `+50` bingo + score-aware blank resolution + the ADR-0009
end-game rack bonus — exists **nowhere in the library**. It is copy-pasted as
`score_and_report` + `all_words` across **8 binaries** (`src/bin/spike_x27_*.rs`,
~9,600 LoC of bins, **zero tests**).

The pieces *underneath* are individually well-tested — `fill::word_score`,
`board::word_score`/`Board::rack_bonus`, `words::rack_bonus_from_placed` all have
unit tests — but their **composition into a final game score**, the project's actual
output (the record numbers), is tested nowhere and has already **drifted**:

- **Only `spike_x27_bottom.rs` applies the rack bonus.** ADR-0009's `+5 ⇒ 2921`
  correction lives in exactly **one of the eight** copies; the other seven score
  complete 98-tile games *without* the documented end-game term — silently wrong.
- Each new experiment (and the upcoming draw work) starts a **9th copy**.

This is the highest-severity friction found and sits directly on the path of the
ADR-0010 draw direction, which needs per-turn, per-player score attribution and the
asymmetric rack bonus — i.e. it will extend *exactly this code*.

## Proposed interface

A new in-process library module (working name `game`), returning **data, not
strings** — report formatting stays in each binary (the headers are genuinely
bin-specific: layout/fill/spine/finish dumps).

```rust
pub struct GameScore {
    pub lines: Vec<(String, u32)>,   // per-turn (label, score): Σ word_scores + 50
    pub total: u32,                  // Σ lines + rack_bonus  (bonus ALWAYS included)
    pub rack_bonus: u32,             // ADR-0009, unconditional for a completed game
    pub blanked: HashSet<TileId>,    // resolved ≤2 blanks (for render + validation)
}

pub struct DrawStatus {              // ADR-0010
    pub is_draw: bool,               // p1_sum == p2_sum + rack_bonus
    pub p1_sum: u32,                 // odd plays (1,3,…,13)
    pub p2_sum: u32,                 // even plays (2,4,…,14)
    pub parity_feasible: bool,       // (total) even ⇒ an even split can exist
}

/// Score a completed perfect game. Rack bonus is ALWAYS applied — there is no
/// opt-out, by design (see Decision below).
pub fn score_game(board: &Board, turns: &[(String, Vec<Play>)]) -> GameScore;

/// Split a scored game by schedule parity (P1=odd, P2=even) for the draw search.
pub fn analyse_draw(score: &GameScore) -> DrawStatus;
```

Usage (a spike binary, after migration):

```rust
let turns = all_words(prem, bg, &board, op, c, s_off, lay); // geometry stays per-bin
let g = game::score_game(&board, &turns);
// ...binary formats its own report from g.lines / g.total / g.rack_bonus / g.blanked...
```

Usage (the new draw search):

```rust
let g = game::score_game(&board, &turns);
let d = game::analyse_draw(&g);
if d.parity_feasible && d.is_draw { /* record common score d.p1_sum */ }
```

What it hides: the per-turn accumulation loop, the `+50` bingo, **score-aware blank
resolution** (`score_aware_blanks` moves in as a private helper), the rack-bonus
arithmetic, and the parity split.

## Decision: the rack bonus is **unconditional** (no `bool`, no policy enum)

Three interfaces were designed (minimal / maximally-flexible / common-caller). The
chosen shape is the common-caller structure **minus** any rack-bonus switch:

- **Rejected** a `with_rack_bonus: bool` parameter and a `RackBonusPolicy::None`
  variant. Making "score a completed game without the end-game bonus" a blessed
  configuration would re-legitimize the exact drift this module exists to kill. The
  7 bins that skip the bonus are **stale bugs**, not a policy. Always-on makes the
  bug *unrepresentable* — the single behavioural decision that justifies the refactor.
- **Rejected** the maximally-flexible design (builder + `BlankResolver` trait +
  N-player `PlayerSplit` closure). Over-engineered for a solo research codebase;
  YAGNI. Add a knob when a third caller actually needs one.
- **Rejected** putting draw data as `Option` fields on `GameScore` (the minimal
  design). A scored game and a scored *draw* are distinct; `analyse_draw` returns a
  separate `DrawStatus` rather than half-populating one struct.

## Dependency strategy

**In-process / category-1** (pure computation, no I/O). `Board`, `Play`, `Premiums`,
`words::{BAG, BLANKS, rack_bonus_from_placed}` are all existing library types/consts,
passed by reference. `score_aware_blanks` (currently a free fn duplicated in the bins)
moves into the module. Merge and test directly — no ports, adapters, or mocks.

## Testing strategy

- **New boundary tests (the first ever for the record-scoring path):**
  - A hand-built small sequenced game scores to a known total, with the rack bonus
    included — and a regression test pinning the **2921** bottom-edge record.
  - Rack bonus correctness: leftovers = `BAG − placed`; a placed blank contributes 0.
  - `analyse_draw`: parity gate (odd total ⇒ `parity_feasible == false`); a
    constructed equal split ⇒ `is_draw`, with the bonus landing on P2.
- **Old tests to delete:** none — this path had no tests; this is net-new coverage.
  (Underlying `fill`/`board`/`words` unit tests stay.)
- **Migration is its own regression check:** each of the 8 bins must reproduce its
  current reported total *except* the 7 that gain the previously-missing rack bonus —
  those deltas are expected and must be reconciled against ADR-0009 (some published
  record numbers in older reports may move).

## Implementation recommendations (durable, not path-coupled)

- The module **owns**: per-turn accumulation, the bingo bonus, blank resolution, the
  unconditional rack bonus, and the parity/player split.
- It **hides**: all of the above mechanics behind `score_game` / `analyse_draw`.
- It **exposes**: a data result (`GameScore` / `DrawStatus`), never formatted strings.
- Callers **keep**: geometry generation (`all_words` is layout-specific) and report
  formatting (headers are bin-specific).
- **Migration order:** land the module + tests + the 2921 regression first; migrate
  `spike_x27_bottom.rs` (already correct) to prove parity; then migrate the other 7,
  reconciling each total delta against ADR-0009; build the draw search on top.
