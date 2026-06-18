# Research 0033 — the YouTube "perfect tie" board: reconstruction + score audit

> **⚠️ SUPERSEDED (score audit only — see 0040–0042).** The bottom-line below —
> "995/995, 2020 provably unreachable" — was **WRONG**, defeated by two independent
> bugs now fixed and verified against the external truth:
> 1. **Decomposition.** The board is *not* 14 maximal-word bingos. The opener is the
>    7-tile **YOHIMBE** (deferring its trailing S); **CALOTTES** later lays that S and
>    scores the completed **YOHIMBES** as a perpendicular cross-word. The "every shared
>    cell's perpendicular line is a whole main word" assumption below is false.
> 2. **End-game rack ×2.** The out-player banks **twice** the opponent's leftover rack
>    (vanilla going-out rule), not ×1. P2 = 998 + 2×6 = **1010** = P1.
>
> With the **actual** blanks (both in CALOTTES: A and the shared S), the board scores
> **2020, split 1010/1010** — CALOTTES = 83 (not 66), matching the video panel. This is
> now reproduced by the real engine and pinned by the golden test
> `draw::tests::youtube_board_scores_2020_split_1010_1010` (and the standalone
> `bin/youtube_score`). The **reconstruction** (14 words, geometry, blanks, K=7) below
> is still correct; only the score-audit conclusion is obsolete.

A user supplied a YouTube screenshot (Woogles annotated viewer, *Classic · NWL20*,
final tally shown as **1010–1010**) of a perfect all-bingo **drawn** game and asked us
to (1) reproduce it in our formats and (2) validate the 1010-each score. Source image:
`examples/board.png`; extractor `examples/extract_board.wl`; witness
`reports/youtube_1010.json`; full scorer `docs/research/0033.wl`.

## Reconstruction (certain)

OCR'd cell-by-cell from a contrast-boosted per-cell render (the raw `TextRecognize`
only caught the 4 high-contrast edge words). The 14 words and their 1-indexed geometry:

| # | word | dir | at (r,c) | len | | # | word | dir | at (r,c) | len |
|--|--|--|--|--|--|--|--|--|--|--|
|1|HALFBEAK|H|1,1|8| |8|LIFTGATES|V|3,13|9|
|2|AEPYORNIS|V|1,7|9| |9|ADENOSINE|V|4,5|9|
|3|CALOTTES|V|1,11|8| |10|OLDSQUAW|V|8,1|8|
|4|OXAZEPAM|V|1,15|8| |11|LIGASES|H|9,1|7|
|5|ANERGIA|H|7,9|7| |12|TROUVEUR|H|10,8|8|
|6|YOHIMBES|H|8,4|8| |13|REDINGOTE|H|12,4|9|
|7|ABORIGINE|V|7,9|9| |14|VERJUICE|H|15,8|8|

Confidence is near-certain: the 14 words interlock at **17 shared cells with zero
contradictions**, Σlen − 98 = 17 reuses ⇒ exactly **K = 7** (a perfect 14-bingo, 98-tile
game), and the 98-tile multiset is **single-set-legal needing exactly 2 blanks — one
extra A and one extra S** — matching the screenshot's two blank tiles (`a`, `s`, both in
CALOTTES / the shared YOHIMBES S).

## This is a NEW structural family

Unlike the pinwheel supports (research 0032), this board has **two 7-letter words**
(ANERGIA, LIGASES) ⇒ **no unique opener**, and it has **incidental cross-words** (HE, NE,
YA — formed by the YOHIMBES/LIGASES/ANERGIA adjacency). The pinwheel family was
constructed to have *neither*. `draw::Support::opener()` asserts a unique 7-cell word, so
this board needs `bin/draw_probe` (sizes the space + runs the draw search) rather than the
opener-assuming path.

## Score audit — it is **995 / 995**, not 1010 / 1010

| scorer | per player | total | what it counts |
|--|--|--|--|
| `game::score_game` (repo, via `draw_probe`) | 989 | 1978 | 14 main words only; its own score-aware blanks |
| full standard scoring (`0033.wl`, real blanks) | **995** | **1990** | main + **cross-words** + premiums + bingo |
| screenshot claim | 1010 | 2020 | — |

The full scorer reproduces the two panel play-scores I could read off the image exactly —
**TROUVEUR +65** and **LIFTGATES +78** — confirming the geometry. Over 6000 legal
alternating orders the full total ranges only **1990–1993**; the best even split is
**995/995**. **2020 is provably unreachable.**

Why so tightly bounded: at every *shared* cell the perpendicular line is one of the 14
main words (scored once, as its own play), so no partial main-word cross-words ever fire.
The only incidental perpendicular runs on the final board are HE/NE/YA (~12 pts), scored
once regardless of order. Order-variance is just ±2 (the G on the (7,13) DL inside the
double-word LIFTGATES) plus which order the incidentals fall.

**Conclusion:** the reconstructed board is a genuine perfect drawn game at **995/995** —
which still beats our prior record (829) by 166 — but it does **not** score 1010 each. The
screenshot's "1010" cannot be the standard NWL/Classic score of this exact board; it is
most likely a misread of the fuzzy final tally (I also misread CALOTTES as "+83" when it
scores 66), or the video's board differs in a spot the crossings don't pin. Needs the
video's per-play breakdown to settle.

## Engine gap surfaced — NOW CLOSED (0043)

This section correctly identified the gap: `game::score_game` did **not** score
incidental cross-words, nor a deferred opener. Both are now in the engine:
`Board::cross_word` derives a tile's perpendicular run; `draw::Support::lay_deferred`
lays an order with a deferred opener and auto-collects cross-words; and the new
`game::score_game_with_blanks` scores them with explicit (actual) blanks and the ×2
going-out rack bonus. The YouTube board reproduces **2020/1010-1010** through this path.
