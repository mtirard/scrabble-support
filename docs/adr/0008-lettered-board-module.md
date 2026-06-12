---
status: accepted
---

# A shared `board` module: a deep board-mechanics layer for the construction spikes

> **Implemented.** `src/board.rs` landed with 14 boundary tests; all 5 spikes
> migrated in the order below. Acceptance was each spike's **stdout** score/board
> (byte-identical to pre-refactor HEAD). Notes from the implementation:
>
> - The boardless `Play` keeps the spikes' hand-built tile-id schemes in the hot
>   loop (cross / four_x9 / perfect): those schemes fix the deterministic blank
>   tie-break (equal-cost same-letter tiles resolved by `tiles`-vector order),
>   so they were preserved rather than replaced by `Board` auto-ids — exactly the
>   "keep `Play` boardless so the hot loop doesn't regress" watch item. `Board`'s
>   auto-ids are used for the ×27 family's assembly/validation/render, where they
>   are the big deletion.
> - `Board` is backed by a 15×15 grid (`n ≤ 15`) so it can reuse `x27::maximal_runs`
>   directly. A small `letter_at` accessor (mirror of `id_at`) was added for the
>   ×27 scorers to read letters back through the board.
> - Step 5 (`WordList`) drops 11 unplaceable words (`fits_in_bag`); this shifts a
>   few **diagnostic** word counts on stderr but not the winning board/total.
> - `spike_x27` is inherently nondeterministic (HashMap-ordered kernel
>   representatives); equivalence was shown by matching its full output on every
>   run where the migrated and HEAD binaries select the same descender words.

> Refactor RFC. No GitHub remote on this repo; ADRs are the decision log, so this
> proposal lives here with `status: proposed` until accepted/implemented. It is a
> *refactor* RFC (an architecture/testability improvement), not a research result.

## Problem

The codebase has two worlds that barely touch. The **enumeration engine**
(`main.rs` → `engine_a`, `sample`, `movegen`, `bitboard::Bb`, `legality`,
`topology`, `solve`, `witness`, `render`) is occupancy-only — letters do not
exist there. The **construction spikes** (`src/bin/spike_*.rs`, 5 binaries,
~2900 LOC) work with a *lettered* `[[u8;15];15]` grid: they place real CSW21
words, validate them, score them, and print them.

The spikes reuse almost nothing from the engine except `fill::word_score` and the
`premium`/`words` constants — because the engine's primitives were built for
occupancy enumeration and don't fit lettered construction. So each spike
independently reimplemented the *same* missing board-mechanics layer. Six
mechanisms are duplicated 3–5 ways:

| Mechanism | Where it's duplicated |
| --- | --- |
| Lettered grid + per-cell physical **tile identity** (a blank zeroes one tile everywhere it appears) | bespoke `a_id/b_id/c_id/d_id` schemes + a parallel `tiles: Vec<u32>` per play, in every spike |
| `WordInst` struct + `.score()` (builds `topology::Word`/`Overlap`, derives blank positions, calls `fill::word_score`, adds +50) | `spike_cross.rs:24–53`, `spike_four_x9.rs`, `spike_perfect.rs` (3 identical copies) |
| `place_blanks` (≤2 blanks over the placed multiset, lowest-cost-occurrence per a cost fn) | `spike_cross.rs:76–101`, `spike_four_x9.rs` (2 identical copies) |
| Maximal-run extraction for validation | `x27::maximal_runs`, `spike_perfect::actual_runs` (forked return types) |
| `load_words` / `load_by_len` (CSW21 → by-length buckets) | 5 copies — despite `words::WordList` already existing |
| ASCII board renderer (blanks lowercase, coordinate ruler) | 5 hand-rolled copies; `render.rs` is used only by `main.rs` |

**Integration risk in the seams.** The duplicated tile-identity bookkeeping is the
sharpest hazard: each spike hand-maintains an integer id scheme *and* a parallel
`tiles` vector that must agree with the geometry, plus hand-built
`Overlap { index: p + 1, .. }` vectors and `7 - b.s`-style overlap arithmetic.
These are off-by-one minefields, and a desync silently mis-scores rather than
failing loudly. This is the class of "code-reuse issue prior agents hit."

**Testability.** The spikes are `main()` scripts that print. The shared mechanics
have **zero tests** today — there is nowhere to attach one. A board module gives
the mechanics a boundary that can be tested once, in the library test suite.

**Non-goals.** This module owns board *mechanics* only. Each spike's **search**
— frame enumeration, scarce-letter-first ordering, the `x27::Slab`/`Bigrams`
kernel, `fill_closure` multiset cover, candidate ranking — stays in the spike.
The `solve.rs` decomposition, the `mask_of` dup, and the scattered `letter_mult`
copies are separate efforts, out of scope here.

## Proposed Interface

A single `src/board.rs` module with **two cooperating pieces**, chosen so each
caller pays only for the part it touches. (Hybrid of three explored designs:
the auto-identity `Board` from the "optimize-common-caller" design as the
assembly/validation/render spine, plus a *boardless* `Play` scored value from the
"maximal-flexibility" design for the hot enumeration loop. Validation is a plain
closure, not a trait; dictionary loading and blank *policy* are deliberately left
as free functions / caller code — no speculative traits.)

### Piece 1 — `Play`: a boardless scored value (serves the search loop)

The spikes' inner loop ranks hundreds of thousands of *hypothetical* candidates
before committing anything. The natural unit there is a pure scored value (≈
today's `WordInst`) that needs **no board** — so ranking stays zero-allocation.

```rust
pub type TileId = u32;

/// One word placement, scored in isolation: geometry + the physical tile id
/// behind each position. Reused positions score face value (no premium, no word
/// multiplier). This replaces the per-spike `WordInst`.
pub struct Play {
    pub dir: char,            // 'H' | 'V'
    pub row: usize,
    pub col: usize,
    pub letters: Vec<u8>,
    pub reused: Vec<usize>,   // 0-based positions reused (face value)
    pub tiles:  Vec<TileId>,  // physical tile id per position
}

impl Play {
    /// Premium-aware word score; blanks are the tile ids in `blanked`, so a
    /// blanked tile reads 0 in EVERY play that reuses it. Delegates to
    /// `fill::word_score` — the single source of truth, never reimplemented.
    pub fn word_score(&self, prem: &Premiums, blanked: &HashSet<TileId>) -> u32;

    /// `word_score` + the +50 bingo bonus (one per play).
    pub fn play_score(&self, prem: &Premiums, blanked: &HashSet<TileId>) -> u32;
}

/// A turn that lays several words at once (a merge turn; a descender plus its
/// incidental cross-words): one +50 for the turn, each word scored once.
pub fn turn_score(prem: &Premiums, words: &[Play], blanked: &HashSet<TileId>) -> u32;

/// ≤`max_blanks` blanks over the placed `(tile_id, letter)` multiset so every
/// letter's distinct-id demand fits `words::BAG`; blanks the lowest-`cost`
/// occurrence of each deficit letter. `None` if the deficit exceeds the budget.
/// Free function — `place_blanks(tiles, words::BLANKS, &cost)` is the common call.
pub fn place_blanks(
    tiles: &[(TileId, u8)],
    max_blanks: u32,
    cost: &dyn Fn(TileId) -> u32,
) -> Option<HashSet<TileId>>;
```

### Piece 2 — `Board`: the auto-identity board (assembly, validation, render)

For the *winning* candidate (and for the ×27 family's incremental builds), a
board that **mints and inherits tile ids automatically** — the single biggest
deletion. `lay` returns a `Play`, so final assembly never hand-builds tile
vectors or id schemes.

```rust
pub struct Board { /* n, letter grid, tile-id grid, owned Premiums, next_id */ }

impl Board {
    pub fn standard() -> Board;        // 15×15 + Premiums::standard()
    pub fn new(n: usize) -> Board;     // N×N + Premiums::for_board(n)

    /// Lay `word` along a line from (row,col). Each NEW cell gets a fresh
    /// TileId; each already-occupied cell REUSES the id already there (so a
    /// crossing word shares the physical tile automatically, and the reused
    /// position is recorded). Returns the `Play` to score/report. Errors on a
    /// letter conflict at an occupied cell — a loud failure, never a silent
    /// mis-score. Partial boards are fine (unfilled cells read as empty).
    pub fn lay(&mut self, dir: char, row: usize, col: usize, word: &[u8])
        -> Result<Play, Conflict>;

    pub fn id_at(&self, row: usize, col: usize) -> Option<TileId>;

    /// The placed (tile_id, letter) multiset, deduped by id (a reused tile is
    /// counted once). The input to `place_blanks`.
    pub fn tiles(&self) -> Vec<(TileId, u8)>;

    /// Every maximal occupancy run of length ≥2, both axes. The geometric
    /// family compares this set to its expected runs; the lexical family uses
    /// `invalid_runs`. (Reuses `x27::Run`/`maximal_runs`.)
    pub fn runs(&self) -> Vec<x27::Run>;

    /// Runs whose letters fail `in_dict` — empty ⇒ every run (played +
    /// incidental) is dictionary-legal. The ×27 family's validation gate; the
    /// predicate is a plain closure the caller owns (length-dispatch, bigram
    /// table, palindrome rule, …). Returns rejections; never panics.
    pub fn invalid_runs(&self, in_dict: &dyn Fn(&[u8]) -> bool) -> Vec<x27::Run>;

    /// ASCII grid; tiles in `blanked` lowercased, empties `.`, coordinate ruler.
    pub fn render(&self, blanked: &HashSet<TileId>) -> String;

    pub fn score_all(&self, plays: &[Play], blanked: &HashSet<TileId>) -> u32;
}

pub struct Conflict { pub r: usize, pub c: usize, pub had: u8, pub got: u8 }
```

### Usage

Search loop (boardless, zero-alloc — hand-built `Play`, ranked under candidate
blank sets):

```rust
let cost = |id: TileId| { /* spike's x9-leverage proxy, unchanged */ };
let blanked = place_blanks(&tiles, words::BLANKS, &cost)?;     // was: local place_blanks
let p3 = Play { dir:'H', row:7, col:0, letters:a.w.clone(),
                reused:(a.s..=a.s+7).collect(), tiles:row_ids.clone() }
         .play_score(&prem, &blanked);                          // was: WordInst::score + 50
```

Final assembly of the winner (auto-ids — no `a_id/b_id/c_id/d_id`, no parallel
`tiles` vectors, crossing tiles shared by inheritance):

```rust
let mut b = Board::standard();
let p_row  = b.lay('H', 7, 0, &a.w)?;                 // row-7 ×9
let p_col  = b.lay('V', 0, 7, &b_word.w)?;            // col-7 ×9; centre tile inherited → reused
let p_open = b.lay('H', 7, a.opener_col, &a.w[a.opener_col..a.opener_col+7])?;
let blanked = place_blanks(&b.tiles(), words::BLANKS, &cost).expect("coupled");
println!("TOTAL = {}", b.score_all(&[p_open, p_row, p_col], &blanked));
println!("{}", b.render(&blanked));
```

×27 lexical caller — partial board + the one validation gate the H-family skips:

```rust
let bad = b.invalid_runs(&in_dict);
if !bad.is_empty() { return; }   // reject this candidate, not a panic
```

### What complexity it hides

- **Tile-identity allocation and inheritance** — the bespoke id schemes, the
  centre-sharing `if r == 7 { 7 }`, and the parallel `tiles` vector that must
  stay in sync all become *unrepresentable*. `lay` owns it.
- **`Overlap`/`Word` construction and blank-position derivation** — the
  `index: p + 1` off-by-one, the `(0..len).filter(|i| blanked.contains(&tiles[i]))`
  boilerplate, the UTF-8 round-trip into `fill::word_score`.
- **The deficit→blank assignment** (bucket-by-letter, sort-by-cost, budget check).
- **Maximal-run extraction** and the validate dispatch (one extractor, caller
  picks the predicate). Partial boards need no special case — empty cells read as
  unoccupied.
- **The +50 bingo bonus** and **rendering** (blanks-lowercase + ruler).

## Dependency Strategy

**In-process** — pure computation, in-memory state, no I/O. The module is a
sibling library module (`src/board.rs`) that `use`s `premium`, `fill`,
`topology`, `words`, `x27`. Nothing depends back on it; no cycles.

- `Premiums` — owned by `Board` (constructed once); passed by `&Premiums` to the
  boardless `Play` scorers. Removed from every call site that currently threads
  `&prem`.
- `fill::word_score` — the **only** hard dependency, called from exactly one place
  (`Play::word_score`). The "delegate, never reimplement" constraint is
  structurally enforced: there is no other scoring path in the module.
- `words::{BAG, BLANKS, li, VALUES}` — used directly in `place_blanks`/identity
  logic; the spikes' local `const BAG` copies are deleted.
- `x27::{Run, maximal_runs}` — reused as-is. `Slab`/`Bigrams` stay in `x27` (they
  are ×27 *search* machinery, not board mechanics).
- **Validation** is a plain `Fn(&[u8]) -> bool` closure parameter, **not** a
  trait. **Dictionary loading** stays in the caller (collapse the 5 `load_words`
  copies onto the existing `words::WordList` as a separate small cleanup). **Blank
  placement** is a free function, not a `BlankPolicy` trait — no second blank rule
  exists yet; add the trait only when one does.

No ports/adapters/mocks: nothing crosses a process or network boundary.

## Testing Strategy

**New boundary tests to write** (library tests on `board`, the first tests this
layer has ever had):

- *Tile identity / blanks*: a tile shared by two crossing plays, blanked once,
  reads 0 in both `word_score` calls; a non-shared tile blanked in one play does
  not affect another.
- *Scoring parity*: `Play::play_score` reproduces a known hand-computed turn score
  (premiums on new tiles only, reused = face value, +50 bingo) — and matches
  `fill::word_score` on the same `Word` (guards against drift).
- *Blank coupling*: `place_blanks` returns `None` when the deficit exceeds the
  budget; blanks the lowest-cost occurrence; respects per-letter `BAG` caps.
- *Auto-id inheritance*: `lay` of a crossing word reuses the existing id at the
  crossing and records the reused position; a letter conflict returns `Conflict`.
- *Runs / validation*: `runs()` finds every maximal run ≥2 on a partial board;
  `invalid_runs` returns exactly the runs failing the predicate; an all-legal
  board returns empty.
- *Render*: blanks lowercased, ruler present, empties `.`.

**Old tests to delete**: none exist — these spikes are untested `main()`s. The
"replace, don't layer" principle applies as the spikes migrate: any incidental
assertions inside spike `main()`s get replaced by the boundary tests above.

**Test environment**: none — pure in-process; tests use `Premiums::standard()`
and small hand-built boards, no CSW21 file needed (pass `Fn(&[u8]) -> bool`
closures and literal words).

## Implementation Recommendations

Durable guidance, not coupled to current line numbers:

- **The module owns** board mechanics: the lettered grid, physical tile identity
  (allocation + inheritance + blank semantics), premium-aware scoring (by
  delegation), maximal-run extraction, validation *dispatch*, bag/blank coupling,
  and rendering.
- **It hides** the id schemes, the `topology::Word`/`Overlap` construction, the
  blank-position derivation, the run-scan, and the +50/render boilerplate.
- **It exposes** a boardless `Play` value (for the search loop) and a mutable
  auto-identity `Board` (for assembly/validation/render), a free `place_blanks`,
  and validation via a caller closure.
- **It must not absorb** search: frame/descender enumeration, ordering
  heuristics, `Slab`/`Bigrams`, `fill_closure`, candidate ranking, cost functions,
  and the `in_dict` predicate all stay in the callers.
- **Migration order**: (1) land `board.rs` + tests; (2) migrate `spike_cross`
  (the canonical caller) and confirm its reported total is byte-identical to
  today's output (the score is the regression oracle — it must not move);
  (3) migrate `spike_four_x9`, `spike_perfect` (drop `WordInst`/`place_blanks`/id
  schemes); (4) migrate `spike_x27`, `spike_x27_close` onto `Board` +
  `invalid_runs`; (5) separately, replace the 5 `load_words`/`load_by_len` copies
  with `words::WordList`. Each spike's final score/board output is the
  per-step acceptance check — refactor must be behaviour-preserving.
- **Watch items**: keep `Play` scoring pure and boardless (do not let `Board`
  become the only way to score, or the hot loop regresses to per-candidate
  clones); resist promoting the validation closure or `place_blanks` into traits
  until a second concrete caller-rule actually exists.
