# 0017 — Long high-multiplier words are a mirage in the clean-crossing family; the length-8 ×9 frame is the premium-capture optimum

> **STATUS: FINDING (handoff).** Evaluates the "center-row long word" proposal (opener =
> 7-letter word through the centre, then extend it into one long row-7 word hitting the two TWs +
> two DLs for a huge multiplier). Conclusion: **it does not beat the ×9 frames** (research/0016),
> for structural reasons that *also* retire the deferred "length-15 edge word at ×27" idea. No code
> change; this records why the direction is closed and where the real headroom is.

## The proposal

Play a 7-letter opener on the centre row (row 7), then extend it to a 15-letter word spanning
cols 0–14, covering the two row-7 TWs `(7,0),(7,14)`, the centre DW `(7,7)`, and the two row-7 DLs
`(7,3),(7,11)` — intuitively a ×3·×3·×2 = ×18 word with juicy letters on the DLs. The attractive
part: it's a tiny, exhaustively-searchable dictionary problem.

## Why it can't be built as imagined — three independent walls

**1. Arithmetic (rack size).** Every play lays exactly K=7 new tiles. `15 − 7 = 8`, so a 7-letter
opener cannot be extended to 15 in one full-rack play. The reachable target is a **14-letter** word
(7 opener + 7 extend). A centred 7-opener (cols 4–10) leaves only 4 empty cells on each side, so a
7-tile extend must add to *both* sides at once (e.g. cols 0–3 + 11–13), giving cols 0–13 — which
covers **one** TW (`(7,0)`), not two. The 15th cell (the second TW) is unreachable with K=7.

**2. Premiums score only on the turn a tile is placed.** On the 14-letter extend, the centre DW was
covered by the opener on the *previous* turn, so it does not re-apply. The extend's word multiplier
is ×3 (the one newly-covered TW), not ×6.

**3. The structural reason long words lose — and why ×27 is also a mirage.** In the clean-crossing
family a play reuses cells only as *isolated, non-adjacent* perpendicular crossings (a run of ≥2
in-line reused cells is a collinear merge, out of family). A length-15 word lays 7 new + 8 reused;
8 pairwise-non-adjacent cells on a 15-cell line is a maximum independent set, achieved **uniquely**
by the 8 *even* columns `{0,2,4,6,8,10,12,14}`. The corner TWs sit at cols 0 and 14 — **even** — so
they are *forced to be reused tiles, and reused tiles score no word multiplier* (`fill::word_score`:
premiums apply to new tiles only). A clean length-15 edge word thus captures at most the col-7 TW
(×3), **never ×27**. The "length-15 edge word hits 3 TWs at ×27" lever carried forward from the
original handoff and research/0016 is therefore void; remove it from consideration.

## The number (exhaustive CSW21 search)

Searching all 9 396 fourteen-letter CSW21 words × all opener offsets `a∈{1..7}` (opener =
`W[a:a+7]`, must itself be a valid word and cover col 7; extend forms `W` over cols 0–13), scored
with the project's rules (`fill::word_score`: new-tile premiums, reused = face value × word mult,
+50 bingo per play):

| total | 14-letter word | opener (infix) | opener | extend |
|---:|---|---|---:|---:|
| **278** | PSYCHOANALYZED | ANALYZE | 108 | 170 |
| 275 | QUAQUAVERSALLY | QUAVERS | 108 | 167 |
| 275 | PSYCHOANALYZES | ANALYZE | 108 | 167 |
| 270 | METHOXYBENZENE | BENZENE | 88 | 182 |
| 265 | PIEZOCHEMISTRY | CHEMIST | 80 | 185 |

The ceiling is **278 over two plays (~139/play)**. (Script: the throwaway in this study;
re-derivable in ~20 lines — load CSW21, tile values `A1 B3 C3 D2 E1 F4 G2 H4 I1 J8 K5 L1 M3 N1 O1
P3 Q10 R1 S1 T1 U1 V4 W4 X8 Y4 Z10`, the formula above.)

## Verdict — dominated by the existing ×9 frames

A single ×9 frame word in the 1658 support (research/0016) scores **239–275 in one play**
(QUIRKILY 275, LIXIVIAL 248, HANDKNIT 239). The center-row combo spends **two** plays and 14 board
cells for 278 — worse per play *and* per cell. It cannot coexist cheaply with the left/right frames
either (its `(7,0)`/`(7,14)` TWs are the same squares those frames claim).

**Why the length-8 frame is the optimum, not a compromise.** The board's TWs are spaced exactly **7
apart** (rows/cols 0→7→14). A length-8 word (= K+1) spans that gap with 7 new + **one** reused
cell, and that single reused cell can sit on an *interior* square — leaving **both** endpoint TWs as
new tiles → ×9. Length 8 is the unique length that both (a) reaches a second collinear TW and (b)
keeps both endpoints new. Anything longer forces extra reused cells onto the even-column endpoints
and loses them. So research/0016's frames already capture the TWs the best the family permits.

## Where the real headroom is (for the next agent)

Beating 1658 is **not** a word-length problem; it is the **lexical tax** on the non-frame plays.
The 1658 support realises a ~2280–2302 ceiling at ~28% tax; the four ×9 frames are already near-
maxed (QUIRKILY 275 ≈ the ×9 ceiling). The ~700-point gap lives in the **6 connector/filler plays**
(~70–90 each) and in blanks forced by the near-exact bag cover. Productive directions:

1. **Richer fillers.** In `sample::sample_frames` / the seeded sampler, bias the *scaffold* plays
   toward DW/TL squares (research/0015: `word_mult_sum` and `tl` are the secondary levers) instead
   of treating them as inert connectors. Re-rank by `upper_bound` and realise.
2. **Tax reduction.** The realiser strands awkward letters at the m=14 tail (forced blanks). Tuning
   the hybrid tail (`REALISE_TAIL`, balance weight) or accepting the `#maximize` uplift (it beat
   greedy by up to +160 here — research/0016) recovers tens of points per support.
3. **Geometric family (large scope, low expected payoff).** The proposal's collinear-extension
   mechanism lives in `Family::Geometric`, which the topology/realiser don't model. Even if built,
   the 278 ceiling shows it is dominated — *not recommended*.

**Bottom line: do not pursue long words (center ×18 or edge ×27). Length-8 ×9 frames are optimal;
the remaining lever is filler quality and lexical tax on the other ten plays.**
