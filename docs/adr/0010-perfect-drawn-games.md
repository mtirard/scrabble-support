---
status: accepted (opens a new research direction layered on the perfect-game maximiser)
---

# Perfect drawn games: maximise the common final score of a tied 2-player game

Until now the project maximised the **total** score of a single notional 14-play perfect game,
with no notion of *whose* turn each play is. The new direction adds a second player and asks for
the **highest-scoring draw**: a vanilla 2-player perfect game whose two final scores are *equal*,
maximising that common score. This ADR records what we model and the two consequences that make a
draw more than "half the total".

## Decision: a draw is an **added constraint** on a perfect game, never a relaxation

We keep the existing world unchanged — `m=14`, `K=7`, every rack fully played, a **Reachable
support**, all the ×27/descender machinery — and *layer on*:

- **Strict alternation.** Real Scrabble alternates turns, so the 14-play **Schedule** induces a
  2-colouring: **P1** plays the odd plays (1,3,…,13), **P2** the even (2,4,…,14). A player's
  **Play-sum** is the sum of their own seven turn-scores (main word + the **Incidental words**
  they personally lay that turn — inheriting the play-order dependence of research/0029).
- **Equal finals.** A **Draw** is `final(P1) = final(P2)`. The objective is to **maximise** that
  common value.

We explicitly **reject** relaxing to non-perfect games (passes, exchanges, short plays) even
though they might buy a higher balanced score — the user's goal is *perfect* drawn games, and a
relaxation would be a different project. Considered and dismissed: relaxation only as a
technique-development detour, judged not worth it.

## The two consequences that make this non-trivial

**1. The out-player bonus breaks symmetry (ADR-0009).** Play 14 is even, so **P2 always goes
out** — lays the 98th tile, empties its rack with the bag empty — and banks the face value of
P1's 2 rack-leftover tiles (P1 draws the bag's last 2 on play 13 and never plays them). So a draw
is **not** equal play-sums:

```
final(P1) = playSum(P1)              =  final(P2) = playSum(P2) + rackBonus
⇒  playSum(P1) = playSum(P2) + rackBonus
```

P1 must lead *from its own plays* by exactly the bonus P2 collects at the end.

**2. A parity feasibility gate.** Summing the two finals, the common score is
`(Σ all 14 turn-scores + rackBonus) / 2`, which must be an **integer** — so a board can be drawn
only if `Σ turn-scores + rackBonus` is **even**. A geometry whose total-and-bonus parity clashes
is *parity-locked out*: no schedule can split it evenly. This prunes boards before any scheduling
search — and may exclude the current max-total record (2921), in which case the drawn-game
optimum lives on a **different** geometry. Which geometry wins is the open empirical question.

## Consequences

- The drawn-game maximum is a **constrained** maximum — a subset of perfect games — so it is
  bounded above by, and almost certainly strictly below, the unconstrained record (2921).
- **Play order gains a third role.** It already drove legality (reachability) and incidental
  scoring (research/0029); now the same schedule also fixes the P1/P2 split, so reordering a
  legal schedule is the natural lever for *hitting* a draw on a fixed geometry.
- No change to geometry, reachability, the witness-finder, or the fill machinery — the new
  constraint lives entirely in the **Schedule** and its induced 2-colouring.
