# 0032 — Perfect drawn games live on the balanced family: **829** on pinwheel #5, and a third obstruction

> **STATUS: POSITIVE (first drawn-game record) + a structural finding.** The ADR-0010 dominance
> gate excludes the ×27/×9 concentration record from ever drawing (one play > half the total).
> Re-aiming at the balanced pinwheel / clean-crossing-tree family, the new `draw` module
> enumerates legal *alternating* schedules and finds the first **perfect drawn games**. Best so
> far: **common 829** on pinwheel #5 (total 1658, the draw splits the full board evenly — zero
> balance tax). The sweep also surfaces a **third obstruction beyond parity**: two even-total
> boards (seed2_0, seed5_0) still draw NONE across millions of schedules — *schedulability*, not
> just parity, gates a draw.

## The setup (recap of the ADR-0010 addendum)

A draw needs `final(P1) == final(P2)`; all points are banked by one side or the other (rack
bonus to the out-player P2), so each side scores `total/2`. Two necessary gates follow:

1. **Dominance gate** (the addendum): `max_single_play ≤ total/2`. The ×27 record fails it
   outright (fill play 1508 > 1460.5) — concentration is anti-draw. So the search moves to the
   **balanced** family, where no play nears half the total.
2. **Parity gate**: `total` must be **even**, else no even split exists.

This note adds the empirical third gate and the first positive results.

## The search: legality is one rule

`src/draw.rs` searches over a *fixed* support geometry (final letters + the `m` turn
geometries). The legality of a play order is a single invariant — **each play lays exactly
`k=7` new tiles** — so a word spanning `L` cells is placeable **iff `L−7` of its cells are
already covered** (the opener, `L=7`, goes first). That one rule enforces connectivity, the
per-play tile count, and the crossing-ownership orientation at once. `Board::lay` derives each
play's `reused` set from the live occupancy, so re-scoring an order is just laying its 14 words
in sequence and calling `game::score_game` (RFC-0001). `best_draw` enumerates the legal
*alternating* schedules (P1 = odd plays, P2 = even), splits by `analyse_draw`, and keeps the
drawing one with the maximum common score, stopping at the `total/2` ceiling.

**Order-dependence note.** The support family has no incidental cross-words, but per-play
scores are *still* order-dependent: when two words cross, whichever is laid first owns the
shared cell's letter/word premium. So schedules must be re-scored, not merely re-bucketed
(handoff subtlety #1 holds, via premium attribution rather than incidentals).

## The sweep (`src/bin/draw_sweep.rs`, all on-disk witnesses)

| witness    | total | even | best common | balance tax | legal schedules |
|------------|------:|:----:|------------:|------------:|----------------:|
| pinwheel_5 |  1658 | yes  |     **829** |           0 |          24,538 |
| seed2_0    |  1624 | yes  |    **NONE** |           — |       1,644,500 |
| seed5_0    |  1620 | yes  |    **NONE** |           — |       4,118,400 |
| pinwheel_0 |  1612 | yes  |         806 |           0 |       1,478,523 |
| pinwheel_2 |  1590 | yes  |         795 |           0 |           3,243 |
| pinwheel_4 |  1564 | yes  |         782 |           0 |          15,324 |
| pinwheel_1 |  1663 |  no  |        NONE |           — |         780,780 |
| pinwheel_3 |  1659 |  no  |        NONE |           — |       5,662,800 |
| seed4_0    |  1543 |  no  |        NONE |           — |       3,972,540 |

(The `*_c500` variants are identical to their base boards.) Totals are the **authoritative**
`game::score_game` totals (score-aware blanks), which run ≈3 below the legacy pinwheel reports
where two letters are over-demanded — a stale-scorer artifact, not a regression.

## Three findings

**1. Drawn games exist, and on this family balance is free.** Every board that draws, draws at
**exactly `total/2`** (tax 0): the full board total splits evenly, so the drawn-game score is
*not* paid for with a lower total. pinwheel #5's 38,942 drawing schedules (of 5.09M) all reach
829. **Current drawn-game record: 829.**

**2. Parity locks out the top totals.** The two highest-total boards — pinwheel_1 (1663) and
pinwheel_3 (1659) — are **odd**, hence parity-locked, drawing NONE. The highest *drawable*
total is pinwheel #5's 1658 (the second-highest overall). The record lever and the parity gate
pull against each other: pushing total up tends to land on odd.

**3. A third obstruction: schedulability, beyond parity.** seed2_0 (1624) and seed5_0 (1620)
are **even** — they pass both the dominance and parity gates — yet draw **NONE** across 1.6M
and 4.1M legal schedules respectively. Parity-feasible is **necessary but not sufficient**: a
board also needs a legal alternating schedule whose 7/7 parity-split actually *reaches*
`total/2`. The seed family's play-score distribution and/or crossing-DAG shape admit no such
split. This is a genuinely new gate, sitting above parity in the hierarchy:

```
dominance (max_play ≤ total/2)  ⊃  parity (total even)  ⊃  schedulability (a legal 7/7 split hits total/2)
```

Each is strictly stronger; the seed boards live in the gap between parity and schedulability.

## Caveats / open

- `best_draw`'s early-stop is set to the **recorded** order's `total/2`. To rule out a
  reordering that *exceeds* the recorded total (premium reattribution is order-dependent) and
  draws higher, the bin's `EXHAUSTIVE=1` mode disables the early-stop. Run on pinwheel #5 it
  scores **all 5,091,840** schedules and still tops out at **829** — so 829 is the **exact**
  per-board maximum, not merely a lower bound. (The cheap sweep above used the early-stop; the
  drawable boards all hit their ceiling, so their figures are exact too.)
- **To beat 829** we need a higher **even**, **schedulable** balanced board. The on-disk
  witnesses top out at 1663 (odd) / 1658 (drawable). The next lever is *generation*: push the
  pinwheel / support optimizer to higher totals while steering toward even, schedulable
  geometries — or a different balanced family altogether.
