# ADR-0006 — The `profile` module: one traversal owns "the scoring & premium profile of a support and its plays"

Status: **Proposed** (refactor RFC). Supersedes the scattered ownership of feature
extraction across `score.rs`, `fill.rs`, and `main.rs::report_one`.

## Problem

The concept *"the scoring & premium profile of a support and its plays"* — premium
counts, word multipliers, reuse, the crossing-graph cyclomatic number, the analytic
ceiling, and the realised per-play score — has **no home**. It is recomputed in four
places, each re-deriving the same per-cell traversal:

| Site | What it walks | Granularity |
|---|---|---|
| `score.rs:68` `word_mult` + `score.rs:127-204` `features` | new-tile premium counts, word-mult stacking, double-dip, reuse-on-premium, crossing-graph degree/cyclomatic | support aggregate (dictionary-free, no Fill) |
| `score.rs:241-269` `upper_bound` | leverage map (`letter_mult·word_mult` per new cell, `+word_mult` per reuse) → rearrangement ceiling | support scalar |
| `fill.rs:36-77` `word_score`/`turn_score` | canonical realised score (premiums on new tiles only, +50 bingo) | per-turn |
| `main.rs:304-348` (inside `report_one`) | per-play `{tw,dw,tl,dl}` + per-play score + overlaps | **per-play, inline in the CLI binary, untested** |

Every site repeats the same load-bearing reuse test
`word.overlaps.iter().any(|o| o.index - 1 == i)` and the same `word_cells` enumerate.
The shared hazards:

- **Drift.** An off-by-one or premium-rule change in any one copy silently disagrees
  with the others. The per-play counts in `report_one` and the aggregate in `features`
  are computed by *separate* walks that are only coincidentally consistent.
- **The index hazard is everywhere.** `Turn.id` is 1-based, `Fill.words[i]`/`blanks[i]`
  are 0-based by position, `Overlap.index` is 1-based. Every caller threads
  `o.index - 1` by hand.
- **The per-play profile — exactly what the 0015 study needs — is trapped in the CLI
  binary and has no tests.** `score::features` only ever produced support-aggregate
  totals; the per-play breakdown lives only in `report_one`'s `format!`.

This blocks the next research step (research/0015: regress realised score against
cyclomatic count and premium-coverage features, per-play and per-support). That study
*is* "profile each support and dump its features"; today there is no profile to dump.

## Proposed Interface

**Backbone: a two-stage builder (the "common caller" design), grafted with a
serialization-first record surface.** New module `src/profile.rs`.

```rust
//! src/profile.rs — the single source of truth for the scoring & premium profile
//! of a support and its plays. ONE traversal of word_cells feeds the support
//! aggregate (Features + analytic ceiling) and the per-play premium-coverage
//! breakdown; they are folds of the same pass and cannot disagree. Realised
//! per-play score is an opt-in overlay that defers to fill::word_score (the
//! canonical rule) — it is never re-derived. Dep-free, hand-rolled JSON.

/// Per-new-tile premium counts (reused/overlap cells never counted).
pub struct PremiumCounts { pub tw: u32, pub dw: u32, pub tl: u32, pub dl: u32 }

/// One play's geometry + premium coverage; `score` populated only after with_fill.
pub struct PlayProfile {
    pub id: usize,            // 1-based turn id, surfaced verbatim
    pub direction: char, pub row: usize, pub col: usize, pub length: usize,
    pub new_tiles: usize,    // length - overlaps.len()
    pub overlaps: Vec<(usize, usize)>,   // (1-based index, 1-based cross_turn)
    pub premiums: PremiumCounts,
    pub word_mult: u32,      // ×1/2/3/4/6/9 this play's new tiles earn
    pub double_dip: u32,     // new tiles on a letter premium inside a word-mult word
    pub leverage_sum: u32,   // diagnostic: multiplier mass this play carries (NOT additive into the ceiling)
    pub score: Option<u32>,  // word_score + 50, only after with_fill
}

pub struct Profile {
    pub features: Features,        // the existing 19-field aggregate (re-exported)
    pub upper_bound: u32,
    pub premium_coverage: f64,     // (tw+dw+tl+dl) / Σ new_tiles  — precomputed for 0015
    pub word_premium_coverage: f64,// (tw+dw) / Σ new_tiles
    pub plays: Vec<PlayProfile>,
    pub realised_total: Option<u32>,  // Σ per-play score; == Fill.score by construction
}

impl Profile {
    /// THE COMMON PATH: geometry + premium aggregate + ceiling for a sampled
    /// support, before any realisation. No Fill, no ceremony.
    pub fn of(prem: &Premiums, topo: &Topology) -> Profile;

    /// Opt-in overlay: stamp realised per-play scores via fill::word_score.
    /// `fill.words[i]`/`blanks[i]` indexed by turn position (0-based).
    pub fn with_fill(self, prem: &Premiums, topo: &Topology, fill: &Fill) -> Profile;

    /// Sugar for drill-down callers that always hold a Fill.
    pub fn realised(prem: &Premiums, topo: &Topology, fill: &Fill) -> Profile;

    /// Hand-rolled JSON, house style (no serde). null for absent realised tier,
    /// so every row is rectangular for the WL Dataset import.
    pub fn to_json(&self) -> String;
    pub fn support_row_json(&self) -> String;  // flat per-support regression row
    pub fn play_rows_json(&self) -> String;    // one row per play
}

/// The versioned column contract the WL side asserts against.
pub const COLUMNS: &[&str] = &[/* ordered support-row keys */];
```

`Premiums` is **not** `Option`: `Premiums::for_board(n)` already returns empty masks
off the 15×15 board, so "no premiums" collapses to zero counts / ×1 multipliers
naturally — no special path, no unwrap tax on the dominant caller.

### Usage

```rust
// Common ranking path (thousands of supports, no Fill) — one line:
let prof = Profile::of(prem, &topo);
rank_key(prof.upper_bound, prof.features.cyclomatic);

// report_one / the 0015 drill-down — opt into the Fill overlay:
let prof = Profile::realised(prem, &topo, &best);
for pp in &prof.plays { /* pp.premiums, pp.score.unwrap(), pp.overlaps … */ }

// 0015 study — emit the regression design matrix straight to JSON for WL:
let rows: Vec<String> = profiles.iter().map(Profile::support_row_json).collect();
fs::write("docs/research/0015/supports.json", format!("[{}]", rows.join(",")))?;
```

### What complexity it hides

One pass over `topo.turns` absorbs all four walks: the reuse test and the
`word_cells` enumerate exist once; `word_mult`/`features`/`upper_bound`'s leverage
map are accumulated together; the per-play `PremiumCounts` *is* the term that sums
into the aggregate (constraint: they cannot disagree). Realised scoring calls
`fill::word_score` rather than reimplementing it. The 1-based-id / 0-based-array /
1-based-overlap-index reconciliation happens exactly once, inside the walk; callers
read named fields and never touch `o.index - 1` again.

## Dependency Strategy

**In-process — merged directly.** Pure computation over already-loaded `&Topology`,
`&Premiums`, `&Fill`. No I/O, no new crates (the codebase is deliberately serde-free;
JSON stays hand-rolled, matching `harness.rs`/`topology.rs`). `profile.rs` depends on
`topology`, `premium`, `fill`, `solve` (for `Fill`), `words` (bag values). `score.rs`
and `fill.rs` keep their public names as delegating shims so no import path churns.

Optionality is modeled by the **builder stage**, not sentinels: `Profile::of` never
sees a `Fill` (the `score`/`realised_total` fields stay `None`); `with_fill` is the
only thing that touches one. The common caller literally cannot depend on a `Fill` it
doesn't have.

## Testing Strategy

**New boundary tests (at `Profile`'s interface):**
- `Profile::of` aggregate equals the legacy `features`/`upper_bound` on a fixed corpus
  (characterization test — assert old == new *before* deleting the inline walks).
- Per-play `PremiumCounts` sum to the support aggregate (the can't-disagree invariant).
- `realised_total == Some(fill.score)` for every realised fixture (scoring not forked).
- Premium attribution on a hand-built topology with a known TW/DW/TL/DL layout,
  including a reused overlap on a premium cell (must score face value, no multiplier).
- `premium_coverage` / `word_premium_coverage` against hand-computed ratios.
- `to_json` round-trips the `COLUMNS` contract (rectangular, null for absent tier).

**Old tests to delete / replace:** the `score.rs` feature tests that assert on the
private-walk internals become boundary tests on `Profile`; `report_one`'s per-play
block — currently untested — gains its first coverage here.

**Test environment:** none beyond the existing in-memory topology fixtures. No
dictionary needed for the geometry/premium tiers; the realised-tier tests reuse the
tiny hand-crafted pools already in `tests/`.

## Implementation Recommendations

Durable guidance, decoupled from current line numbers:

- **The module owns:** the single cell-traversal of a support's words; premium
  attribution (new-tiles-only rule); the crossing-graph degree/cyclomatic/reuse terms;
  the analytic leverage ceiling; the per-play breakdown; and the serialization to the
  regression-dataset schema.
- **It hides:** the `word_cells` enumerate, the `o.index - 1` reuse test, the
  id/array/overlap index reconciliation, and the leverage-map → rearrangement pairing.
- **It must NOT own:** the realised scoring *rule* (stays in `fill::word_score`; the
  profile calls it) nor the move/topology construction.
- **Spatial features** (`board_spatial`: bbox/centroid/D4 residual) are support-global,
  not per-cell — they stay a second internal pass feeding `Features`. Honest seam, not
  a flaw.
- **Migration:** keep `score::features`/`upper_bound` as thin wrappers over
  `Profile::of`, add `From<&Profile> for Features`, repoint `harness::record_for` and
  `main::report_one` last. Each step is a reviewable diff against golden output; delete
  the inline walks only after the characterization test is green.
- **Footgun to document:** `leverage_sum` is surfaced as a named column but is **not**
  additive into the ceiling (the ceiling pairs *pooled* leverages against the *shared*
  bag). Flag it in the doc comment and `schema()`.

## Considered alternatives

- **Minimal `profile(topo, prem: Option, fill: Option)`** — rejected: double-`Option`
  args and an unguarded "read a meaningless 0" footgun.
- **`Accumulator`/`CellEvent` visitor stream** — rejected as over-built: a trait +
  tuple-arity macro + awkward `&mut (&mut a, &mut b)` call shape, for a stable set of
  ~5 consumers. Its one durable lesson (the reuse test lives in exactly one place) is
  kept without the machinery.
- **Pure serialization-first tiered `Option`-block record** — its serialization surface
  and precomputed coverage ratios are adopted; its nested per-tier `Option` blocks are
  not (the two-stage builder models the rank-before-realise flow more cleanly).
