---
status: accepted (adds the 4th term to ADR-0004's score decomposition)
---

# The end-of-game rack bonus: the missing 4th scoring term

Until now the perfect-game maximiser scored **only tiles laid on the board** (ADR-0004's
three terms: the 700 bingo floor, premium uplift, and the reuse term). Real Scrabble has a
**fourth, whole-game term** we were silently dropping: when a player empties their rack with
the bag empty, the game ends and **that player's score is increased by the face value of the
tiles still on the other players' racks**. This ADR records the rule we model, why it is a
non-trivial term *here*, and where it lives.

## Why it is a real, computable term in this project

The standard bag is **100 tiles = 98 letters (`words::BAG`) + 2 blanks (`words::BLANKS`)**. A
perfect game lays exactly **98 tiles** under a ≤2-blank budget, so **2 tiles are always left
unplaced** — they are precisely the opponent's end-of-game rack. We (the out-player) lay the
last tile and empty our rack, so under the end-game rule we add those 2 tiles' face value.

There is a sharp blank interaction: **a blank counts 0** in the rack bonus. To leave two
*letter* tiles unplaced (non-zero bonus) both blanks must be **placed** on the board; a blank
left unplaced contributes 0. The 2916 record places both blanks (rendered `o`, `b`), so its
two leftovers are real letters: exactly `BAG` minus the 96 placed letters.

## Decision: model the **vanilla** rule — single-count, no doubling

Standard tournament Scrabble (WESPA/CSW *and* NASPA/TWL): the out-player adds the opponents'
unplayed tiles **once** (`+Σ unplaced`); each holder separately subtracts their own. We model
a single-number maximisation, so only the out-player's `+Σ unplaced` applies.

We explicitly **reject** the "doubled" reading (`+2·Σ`). That intuition is a conflation with
the score-*margin* swing — out-player `+X`, opponent `−X`, so the gap moves by `2X` — but no
rule grants one player `2X`. (The user raised "doubled", recognised it as a misremembering,
and confirmed vanilla.)

## Where it lives

The rack bonus is a **whole-game** term, not a per-word one, so it is assembled at the total
layer, **not** inside `word_score`:

- `words::rack_bonus_from_placed(placed: &[u8;26]) -> u32` — pure core: `Σ (BAG[L] −
  placed[L]) · VALUES[L]`, where `placed` excludes blanks (a placed blank consumed no bag
  letter; an unplaced blank scores 0).
- `Board::rack_bonus(&blanked)` — extracts the placed multiset from `board.tiles()` (deduped
  by tile id, so a **reused** cell counts its one physical tile once) minus the `blanked` ids,
  then calls the core.
- `score_and_report` (the spikes) adds it as a final reported line and folds it into the total.

## Consequences

- **Correctness, primarily.** Reported perfect-game totals were short by this term. The 2916
  bottom-edge record (`reports/spike_x27_bottom.md`) leaves one `T` (1) + one `W` (4)
  unplaced ⇒ **+5**, so the corrected total is **2921**.
- **A small optimisation lever.** The maximiser may choose *which* 2 tiles to leave behind,
  but the lever is tiny: leaving a high tile (Z/Q) off the board forfeits its ×27/premium
  board value, which dwarfs a ×1–×2 face bonus. The bonus rewards leaving *cheap* letters off
  — and the board already wants the expensive ones on premiums, so in practice the leftovers
  are low-value (here `T`+`W`).
- **Independent check.** The WL oracle now recomputes the full game total *including* this
  term (previously it verified only board legality/tiles/blanks, not the arithmetic).
- Updates ADR-0004's decomposition: `Total = 700 + premium uplift + reuse + Σ_unplaced`.
