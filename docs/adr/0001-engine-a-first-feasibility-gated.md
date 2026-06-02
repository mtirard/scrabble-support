# Build only the simple engine first; gate the scalable one on a measured feasibility test

We implement **only Engine A** (DFS + global canonical-form "seen" set) and do **not** build
Engine B (McKay orderly generation) up front. The toy board ($7\times7,K{=}3$) is used purely as
a **correctness oracle** — run to completion, cross-checked against an independent witness-finder
and a brute-force polyomino count — *not* as a predictor of target-board scale. Whether full
enumeration of $15\times15$ is feasible is decided **empirically**, by running Engine A forward
3–4 plies on the real board and reading the per-ply frontier growth ratio.

- If growth is tame → build Engine B for the full count.
- If it explodes (expected) → full enumeration is abandoned; pivot to constrained
  branch-and-bound (existence/extremal "good" supports) and/or Monte-Carlo random playouts.
  Both reuse Engine A's `is_legal_play` + move-gen core, so nothing is wasted.

**Outcome (measured 2026-06-02).** Engine A run forward on the target board ($15\times7$):
depths 1–5 give 4 / 160 / 12,378 / 871,326 / 55,114,639 canonical supports — a stable
~60–77× per-ply growth (depth 5 took 300 s and ~2.6 GB). Extrapolated to depth 14 this is
~$10^{23}$; depth 6 alone (~3×10⁹) exceeds RAM. **Verdict: full exhaustive enumeration is
abandoned.** Engine B is *not* built (it would only push the wall out one or two plies, not
change the verdict). Work pivots to (a) Monte-Carlo random playouts for a wide sample of
supports and (b) constrained branch-and-bound for existence/extremal "good"-support queries.
Engine A is retained as the validated core (move-gen + legality + canon) those reuse, and as
the toy-board oracle. Depth-1 = 4 independently confirms the spec's 4 inequivalent openers.

The §12 existence question is settled in the affirmative and abundantly: a randomised
playout (sampler) reaches a full 14-bingo / 98-cell support on essentially every attempt
(5/5, sub-millisecond). Perfect supports are not rare — they are everywhere; the interesting
questions are therefore *extremal* ("which ones are good?"), not existential.

**Why record this:** a future reader will reasonably ask "why is there no scalable engine?" and
"why wasn't the toy board used to extrapolate the real count?" The answer is deliberate — Engine B
is fiddly and may be unnecessary, the two boards are in unrelated growth classes so toy counts do
not extrapolate, and committing to B speculatively is exactly the over-engineering we chose to
avoid. The decision is reversible but the sequencing (measure before building B) is the point.
