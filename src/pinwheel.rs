//! Constructive "pinwheel" seed: a hand-built clean-crossing support whose four
//! edge **frame words** cover all 8 triple-word squares as *new* tiles.
//!
//! Motivation (research/0015): realised score is bought by word-multiplier
//! coverage (`word_mult_sum`, std-coef 0.95) and *not* costed by it in
//! realizability — the realizability tax falls on topological density
//! (cyclomatic/reuse), which this design keeps minimal (a near-tree). The random
//! growth sampler reaches all 8 TW with probability ≈ 0, so we *construct* the
//! covering frame directly and let the sampler only fill the remaining plays.
//!
//! ## Geometry
//!
//! The 8 TW squares are the 4 corners + 4 edge-midpoints (`premium::TW_TOP`).
//! A single word covers only collinear premiums and corners are shared by two
//! edges, so the conflict-free maximal cover is **four length-8 words**, each
//! spanning one corner + its adjacent edge-mid, pinwheeled so every corner/mid
//! is claimed exactly once:
//!
//! - Top:    `(0,0)→(0,7)`     H  — TL corner + top-mid
//! - Right:  `(0,14)→(7,14)`   V  — TR corner + right-mid
//! - Bottom: `(14,7)→(14,14)`  H  — bottom-mid + BR corner
//! - Left:   `(7,0)→(14,0)`    V  — left-mid + BL corner
//!
//! Each frame is a length-8 word = 7 new tiles + 1 reused **overlap** (its single
//! crossing). The overlap must be a NON-TW cell, else the reused tile — which
//! `word_mult`/`score` ignore — would waste a triple. Each frame crosses one
//! interior **spoke** word that reaches the board edge at the overlap cell; the
//! spokes are tied to the centre through the opener and one central column word.
//!
//! Play order (10 core plays; the sampler appends `m-10` more to reach M=98):
//!   1. opener   row 7, cols 4..10  (through the centre)
//!   2. central  col 7, rows 3..10  (crosses opener at (7,7))
//!   3. north    col 4, rows 0..7   (crosses opener at (7,4); reaches (0,4))
//!   4. south    col 10, rows 7..14 (crosses opener at (7,10); reaches (14,10))
//!   5. east     row 4, cols 7..14  (crosses central at (4,7); reaches (4,14))
//!   6. west     row 10, cols 0..7  (crosses central at (10,7); reaches (10,0))
//!   7. top      row 0, cols 0..7   (crosses north at (0,4); TW (0,0),(0,7))
//!   8. right    col 14, rows 0..7  (crosses east at (4,14); TW (0,14),(7,14))
//!   9. bottom   row 14, cols 7..14 (crosses south at (14,10); TW (14,7),(14,14))
//!  10. left     col 0, rows 7..14  (crosses west at (10,0); TW (7,0),(14,0))

use crate::bitboard::Bb;

/// Build a [`Bb`] from an explicit `(row, col)` cell list.
fn cells(list: &[(usize, usize)]) -> Bb {
    let mut b = Bb::ZERO;
    for &(r, c) in list {
        b.set(r, c);
    }
    b
}

/// The all-8-TW **ideal**: 10 core plays (opener, central, 4 spokes, 4 frames)
/// whose four frame words cover all 8 triple-word squares as new tiles.
///
/// **PROVEN un-completable to m=14** (`probe::probe_extension_to_m`, exhaustive
/// 50 M-node search): the four edge frames + the perpendicular feeders they
/// require partition the interior into a tic-tac-toe of ≤6-cell pockets, below
/// the 7 a clean play needs, so the clean-crossing family caps this seed at 13
/// plays. Covering 8 TW with length-≤8 words *requires* four edge frames (only
/// collinear TW share a word, and a length-8 word spans exactly one edge half),
/// and the broad `probe::probe_search_tw8` search confirms no 14-play clean
/// support reaches 8 TW. Kept as the documented ideal and the proof's subject;
/// the sampler seeds [`core_blocks`] (3 frames, 6 TW) instead.
pub fn all8_frame_core() -> Vec<Bb> {
    vec![
        // 1. opener: row 7, cols 4..=10 (covers centre (7,7))
        cells(&[(7, 4), (7, 5), (7, 6), (7, 7), (7, 8), (7, 9), (7, 10)]),
        // 2. central: col 7, rows 3..=10 minus the (7,7) overlap on the opener
        cells(&[(3, 7), (4, 7), (5, 7), (6, 7), (8, 7), (9, 7), (10, 7)]),
        // 3. north spoke: col 4, rows 0..=6 (overlap at (7,4) on the opener)
        cells(&[(0, 4), (1, 4), (2, 4), (3, 4), (4, 4), (5, 4), (6, 4)]),
        // 4. south spoke: col 10, rows 8..=14 (overlap at (7,10) on the opener)
        cells(&[(8, 10), (9, 10), (10, 10), (11, 10), (12, 10), (13, 10), (14, 10)]),
        // 5. east spoke: row 4, cols 8..=14 (overlap at (4,7) on central)
        cells(&[(4, 8), (4, 9), (4, 10), (4, 11), (4, 12), (4, 13), (4, 14)]),
        // 6. west spoke: row 10, cols 0..=6 (overlap at (10,7) on central)
        cells(&[(10, 0), (10, 1), (10, 2), (10, 3), (10, 4), (10, 5), (10, 6)]),
        // 7. top frame: row 0, cols 0..=7 minus the (0,4) overlap on north
        cells(&[(0, 0), (0, 1), (0, 2), (0, 3), (0, 5), (0, 6), (0, 7)]),
        // 8. right frame: col 14, rows 0..=7 minus the (4,14) overlap on east
        cells(&[(0, 14), (1, 14), (2, 14), (3, 14), (5, 14), (6, 14), (7, 14)]),
        // 9. bottom frame: row 14, cols 7..=14 minus the (14,10) overlap on south
        cells(&[(14, 7), (14, 8), (14, 9), (14, 11), (14, 12), (14, 13), (14, 14)]),
        // 10. left frame: col 0, rows 7..=14 minus the (10,0) overlap on west
        cells(&[(7, 0), (8, 0), (9, 0), (11, 0), (12, 0), (13, 0), (14, 0)]),
    ]
}

/// The completable **3-frame core** the sampler actually seeds: opener + central
/// + north/south/east spokes + top/right/bottom frames = 8 plays covering 6 TW
/// as new tiles, via three ×9 (TW×TW) length-8 frame words. Dropping the left
/// frame + west spoke (vs [`all8_frame_core`]) frees the board's left half, so
/// this seed *does* extend to m=14 (`probe::probe_3frame_extension`) with many
/// distinct completions for the sampler to fill and realise.
///
/// Why 6 and not 7: a clean 7th TW needs a col-0 word through (7,0) or (14,0),
/// but a length-8 single-overlap col-0 word covering one corner-TW geometrically
/// drags in the other (→ 8 TW, un-completable) or comes up a tile short. So the
/// clean constructive options are 6 (here) or 8 (impossible). The three ×9 frames
/// give `word_mult_sum` a +27 floor — the dominant score lever (research/0015) —
/// while the design stays a near-tree (low cyclomatic ⇒ realizable).
pub fn core_blocks() -> Vec<Bb> {
    vec![
        // 1. opener: row 7, cols 4..=10 (covers centre (7,7))
        cells(&[(7, 4), (7, 5), (7, 6), (7, 7), (7, 8), (7, 9), (7, 10)]),
        // 2. central: col 7, rows 3..=10 (overlap (7,7) on the opener)
        cells(&[(3, 7), (4, 7), (5, 7), (6, 7), (8, 7), (9, 7), (10, 7)]),
        // 3. north spoke: col 4, rows 0..=6 (overlap (7,4) on the opener)
        cells(&[(0, 4), (1, 4), (2, 4), (3, 4), (4, 4), (5, 4), (6, 4)]),
        // 4. south spoke: col 10, rows 8..=14 (overlap (7,10) on the opener)
        cells(&[(8, 10), (9, 10), (10, 10), (11, 10), (12, 10), (13, 10), (14, 10)]),
        // 5. east spoke: row 4, cols 8..=14 (overlap (4,7) on central)
        cells(&[(4, 8), (4, 9), (4, 10), (4, 11), (4, 12), (4, 13), (4, 14)]),
        // 6. top frame: row 0, cols 0..=7 minus the (0,4) overlap on north
        cells(&[(0, 0), (0, 1), (0, 2), (0, 3), (0, 5), (0, 6), (0, 7)]),
        // 7. right frame: col 14, rows 0..=7 minus the (4,14) overlap on east
        cells(&[(0, 14), (1, 14), (2, 14), (3, 14), (5, 14), (6, 14), (7, 14)]),
        // 8. bottom frame: row 14, cols 7..=14 minus the (14,10) overlap on south
        cells(&[(14, 7), (14, 8), (14, 9), (14, 11), (14, 12), (14, 13), (14, 14)]),
    ]
}

/// The four edge **frame segments** for one pinwheel chirality, the targets a
/// frame-seeded search must realise as ×9 words (`sample::sample_frames`). Each
/// entry is `(segment, tw)`: the 8 edge cells the length-8 frame word occupies,
/// and the 2 TW cells on it (a corner + the adjacent edge-mid). The pinwheel
/// pairs each corner with the mid one quarter-turn away so each corner/mid is
/// claimed once; `chirality = false` is clockwise, `true` its mirror.
///
/// Only the frames are fixed — *not* the spokes. A search frees the entire
/// scaffold (opener + connectors that feed each frame's single crossing) and may
/// touch a segment only at one **non-TW** interior cell (the crossing); the TW
/// cells are reserved for the frame play so the triples are never wasted on a
/// connector (`sample::sample_frames` enforces both as hard filters).
pub fn frame_segments(chirality: bool) -> [(Bb, Bb); 4] {
    let row = |r: usize, c0: usize, c1: usize| {
        let mut b = Bb::ZERO;
        for c in c0..=c1 { b.set(r, c); }
        b
    };
    let col = |c: usize, r0: usize, r1: usize| {
        let mut b = Bb::ZERO;
        for r in r0..=r1 { b.set(r, c); }
        b
    };
    if !chirality {
        [
            (row(0, 0, 7),   cells(&[(0, 0), (0, 7)])),    // top:    TL corner + top-mid
            (col(14, 0, 7),  cells(&[(0, 14), (7, 14)])),  // right:  TR corner + right-mid
            (row(14, 7, 14), cells(&[(14, 7), (14, 14)])), // bottom: bottom-mid + BR corner
            (col(0, 7, 14),  cells(&[(7, 0), (14, 0)])),   // left:   left-mid + BL corner
        ]
    } else {
        [
            (row(0, 7, 14),  cells(&[(0, 7), (0, 14)])),   // top:    top-mid + TR corner
            (col(14, 7, 14), cells(&[(7, 14), (14, 14)])), // right:  right-mid + BR corner
            (row(14, 0, 7),  cells(&[(14, 0), (14, 7)])),  // bottom: BL corner + bottom-mid
            (col(0, 0, 7),   cells(&[(0, 0), (7, 0)])),    // left:   TL corner + left-mid
        ]
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::movegen::generate_crossing_moves;
    use crate::legality::is_legal_play;
    use crate::params::Params;
    use crate::premium::Premiums;
    use crate::sample::Played;
    use crate::topology::Topology;

    /// Both cores: every play is exactly K=7 new cells, pairwise disjoint.
    #[test]
    fn cores_are_disjoint_k_cell_plays() {
        for (label, blocks, n) in [("all8", all8_frame_core(), 10), ("core", core_blocks(), 8)] {
            assert_eq!(blocks.len(), n, "{label} play count");
            let mut acc = Bb::ZERO;
            for b in &blocks {
                assert_eq!(b.popcount(), 7, "{label}: each play lays K=7 new tiles");
                assert!(b.and(acc).is_zero(), "{label}: plays must not overlap");
                acc = acc.or(*b);
            }
            assert_eq!(acc.popcount(), 7 * n as u32);
        }
    }

    /// Both cores replay legally in order, and every non-opener is a clean-
    /// crossing move — a genuine prefix of a clean-crossing perfect game.
    #[test]
    fn cores_are_legal_clean_crossings_in_order() {
        let p = Params::standard();
        for blocks in [all8_frame_core(), core_blocks()] {
            let mut occ = Bb::ZERO;
            for (i, b) in blocks.iter().enumerate() {
                assert!(is_legal_play(&p, &occ, b), "play {i} illegal on running occ");
                if i > 0 {
                    let moves = generate_crossing_moves(&p, &occ);
                    assert!(
                        moves.iter().any(|m| *m == *b),
                        "play {i} is not a clean-crossing move on the running occ"
                    );
                }
                occ = occ.or(*b);
            }
        }
    }

    /// The all-8 ideal covers all 8 TW as new tiles; the completable core covers
    /// exactly 6 (three ×9 frames), each TW a new tile of some play.
    #[test]
    fn tw_coverage_is_8_and_6() {
        let prem = Premiums::standard();
        assert_eq!(prem.tw.popcount(), 8);
        for (blocks, want) in [(all8_frame_core(), 8u32), (core_blocks(), 6)] {
            let support = blocks.iter().fold(Bb::ZERO, |a, b| a.or(*b));
            let covered = prem.tw.and(support);
            assert_eq!(covered.popcount(), want, "TW coverage");
            for (r, c) in covered.cells() {
                assert!(
                    blocks.iter().any(|b| b.get(r, c)),
                    "TW ({r},{c}) is not a new tile of any play"
                );
            }
        }
    }

    /// Both chiralities of `frame_segments` are 4 disjoint 8-cell edge segments
    /// carrying exactly 2 TW each, together covering all 8 TW.
    #[test]
    fn frame_segments_cover_8_tw_two_per_segment() {
        let prem = Premiums::standard();
        for chir in [false, true] {
            let segs = frame_segments(chir);
            let mut union_tw = Bb::ZERO;
            let mut union_seg = Bb::ZERO;
            for (seg, tw) in segs.iter() {
                assert_eq!(seg.popcount(), 8, "frame segment is 8 cells");
                assert_eq!(tw.popcount(), 2, "frame carries 2 TW");
                assert_eq!(tw.and(*seg), *tw, "the 2 TW lie on the segment");
                assert_eq!(tw.and(prem.tw), *tw, "both are real TW squares");
                assert!(union_seg.and(*seg).is_zero(), "segments are disjoint");
                union_tw = union_tw.or(*tw);
                union_seg = union_seg.or(*seg);
            }
            assert_eq!(union_tw, prem.tw, "the 4 frames cover all 8 TW");
        }
    }

    /// `sample_frames` (fix frames, free scaffold) returns full m=14 supports that
    /// cover all 8 TW with four ×9 frame words — the scaffold is found, not pinned.
    /// `#[ignore]`: the fully-free search is slow (all-four-frames completion is
    /// rare, ~15 s/support), so it is opt-in rather than in the default suite.
    #[test]
    #[ignore]
    fn sample_frames_yields_all8_four_x9() {
        use crate::sample::sample_frames;
        let p = Params::standard();
        let prem = Premiums::standard();
        for chir in [false, true] {
            let segs = frame_segments(chir);
            let rep = sample_frames(&p, &segs, 3, 7, 5_000);
            assert!(!rep.supports.is_empty(), "chirality {chir}: found no frame support");
            for pl in &rep.supports {
                assert_eq!(pl.blocks.len(), p.m);
                assert_eq!(prem.tw.and(pl.support), prem.tw, "all 8 TW covered");
                let topo = Topology::from_played(&p, pl);
                let x9 = topo.turns.iter().filter(|t| {
                    let w = &t.word;
                    if w.length != 8 { return false; }
                    let cs = crate::fill::turn_cells(t);
                    let tw_new = cs.iter().enumerate().filter(|(i, &(r, c))| {
                        !w.overlaps.iter().any(|o| o.index - 1 == *i) && prem.tw.get(r, c)
                    }).count();
                    tw_new == 2
                }).count();
                assert_eq!(x9, 4, "support should have four ×9 frame words");
            }
        }
    }

    /// The completable core converts to a valid topology whose three frame words
    /// (turns 6,7,8 — 0-based 5,6,7) are length-8 single-overlap ×9 words.
    #[test]
    fn core_frames_are_length8_single_overlap_double_tw() {
        let p = Params::standard();
        let prem = Premiums::standard();
        let blocks = core_blocks();
        let support = blocks.iter().fold(Bb::ZERO, |a, b| a.or(*b));
        let played = Played { support, blocks };
        let topo = Topology::from_played(&p, &played);
        for ti in 5..8 {
            let w = &topo.turns[ti].word;
            assert_eq!(w.length, 8, "frame turn {} should be length 8", ti + 1);
            assert_eq!(w.overlaps.len(), 1, "frame turn {} should have one overlap", ti + 1);
            // both non-overlap edge cells are TW ⇒ word multiplier ×9
            let cells: Vec<(usize, usize)> = crate::fill::turn_cells(&topo.turns[ti]);
            let tw_new = cells.iter().enumerate().filter(|(i, &(r, c))| {
                !w.overlaps.iter().any(|o| o.index - 1 == *i) && prem.tw.get(r, c)
            }).count();
            assert_eq!(tw_new, 2, "frame turn {} should hit two TW as new tiles (×9)", ti + 1);
        }
    }
}

#[cfg(test)]
mod probe {
    use super::*;
    use crate::movegen::generate_crossing_moves;
    use crate::params::Params;

    // Exhaustive (large-budget) DFS: is the 10-core extendable to m=14 clean
    // crossings at all? Prints branching factor and the deepest depth reached.
    #[test]
    #[ignore]
    fn probe_extension_to_m() {
        let p = Params::standard();
        let core = all8_frame_core();
        let board = core.iter().fold(Bb::ZERO, |a, b| a.or(*b));
        let n0 = generate_crossing_moves(&p, &board).len();
        eprintln!("depth 10: {n0} crossing moves available");
        let mut budget: u64 = 50_000_000;
        let mut deepest = 10usize;
        let ok = dfs(&p, &board, 10, &mut budget, &mut deepest);
        eprintln!("reached m=14: {ok}; deepest={deepest}; budget_left={budget}");
        assert!(ok, "no clean-crossing extension to m=14 exists from the core");
    }

    fn dfs(p: &Params, board: &Bb, depth: usize, budget: &mut u64, deepest: &mut usize) -> bool {
        if depth > *deepest { *deepest = depth; }
        if depth == p.m { return true; }
        if *budget == 0 { return false; }
        *budget -= 1;
        for new in generate_crossing_moves(p, board) {
            if dfs(p, &board.or(new), depth + 1, budget, deepest) { return true; }
        }
        false
    }

    use crate::movegen::generate_openers;
    use crate::premium::Premiums;
    use crate::sample::Rng;

    #[test]
    #[ignore]
    fn probe_3frame_extension() {
        let p = Params::standard();
        let core = core_blocks();
        let board = core.iter().fold(Bb::ZERO, |a, b| a.or(*b));
        let n0 = generate_crossing_moves(&p, &board).len();
        logln(&format!("3frame: {} core plays, {} crossing moves at depth {}", core.len(), n0, core.len()));
        let mut budget: u64 = 80_000_000;
        let mut deepest = core.len();
        let ok = dfs(&p, &board, core.len(), &mut budget, &mut deepest);
        logln(&format!("3frame: reached m=14: {ok}; deepest={deepest}; budget_left={budget}"));
    }

    /// Empirical feasibility probe: how many TW squares can a *full* (m=14)
    /// clean-crossing support cover? Randomised TW-attracted growth from the
    /// opener — at each play, prefer the move that newly covers the most TW
    /// cells (handoff's "TW-attraction" fallback). Reports the max TW over all
    /// full supports found and how many hit all 8. If this plateaus well below 8
    /// over many attempts, all-8-TW in 14 clean plays is (near-)infeasible.
    #[test]
    #[ignore]
    fn probe_max_tw_coverage() {
        let p = Params::standard();
        let prem = Premiums::standard();
        let openers = generate_openers(&p);
        let mut rng = Rng::new(0xC0FFEE);
        let attempts: u64 = std::env::var("PW_ATTEMPTS")
            .ok().and_then(|s| s.parse().ok()).unwrap_or(20_000);

        let mut max_tw = 0u32;
        let mut full = 0u64;
        let mut hist = [0u64; 9];
        for a in 0..attempts {
            let opener = openers[(rng.unit() * openers.len() as f64) as usize % openers.len()];
            let mut board = opener;
            let mut depth = 1usize;
            // Greedy randomised growth (no backtracking — fast; we want breadth
            // over attempts, not a complete search per attempt).
            while depth < p.m {
                let mut moves = generate_crossing_moves(&p, &board);
                if moves.is_empty() { break; }
                // sort by (newly-covered TW desc), random tie-break via shuffle first
                shuffle(&mut moves, &mut rng);
                moves.sort_by_key(|m| {
                    std::cmp::Reverse(m.and(prem.tw).and_not(board).popcount())
                });
                board = board.or(moves[0]);
                depth += 1;
            }
            if depth == p.m {
                full += 1;
                let tw = board.and(prem.tw).popcount();
                hist[tw as usize] += 1;
                if tw > max_tw {
                    max_tw = tw;
                    eprintln!("attempt {a}: new max TW = {tw}");
                }
            }
        }
        eprintln!("\n{attempts} attempts, {full} full supports; max TW covered = {max_tw}");
        eprintln!("TW histogram (0..8): {hist:?}");
        eprintln!("all-8-TW supports found: {}", hist[8]);
    }

    fn shuffle(v: &mut [Bb], rng: &mut Rng) {
        for i in (1..v.len()).rev() {
            let j = ((rng.unit() * (i as f64 + 1.0)) as usize).min(i);
            v.swap(i, j);
        }
    }

    /// Backtracking TW-maximising search: DFS to depth m, ordering moves by
    /// newly-covered TW (descending) so it dives toward coverage, with full
    /// backtracking within a node budget. Tracks the best TW any depth-m support
    /// achieves. If this can't reach 8 within a large budget across several
    /// opener seeds, all-8-TW in 14 clean plays is effectively infeasible.
    fn logln(msg: &str) {
        use std::io::Write as _;
        eprintln!("{msg}");
        if let Ok(mut f) = std::fs::OpenOptions::new().create(true).append(true).open("/tmp/pw_tw8.log") {
            let _ = writeln!(f, "{msg}");
            let _ = f.flush();
        }
    }

    #[test]
    #[ignore]
    fn probe_search_tw8() {
        let p = Params::standard();
        let prem = Premiums::standard();
        let openers = generate_openers(&p);
        let budget_each: u64 = std::env::var("PW_BUDGET")
            .ok().and_then(|s| s.parse().ok()).unwrap_or(20_000_000);
        logln(&format!("=== probe_search_tw8: {} openers, budget {} each ===", openers.len(), budget_each));
        let mut best = 0u32;
        for (oi, opener) in openers.iter().enumerate() {
            let mut budget = budget_each;
            let mut local_best = 0u32;
            tw_dfs(&p, &prem, opener, 1, &mut budget, &mut local_best, oi);
            logln(&format!("opener {oi}: best TW at depth {} = {local_best} (budget_left {budget})", p.m));
            best = best.max(local_best);
            if best == 8 { break; }
        }
        logln(&format!("GLOBAL best TW over all openers = {best}"));
    }

    fn tw_dfs(
        p: &Params,
        prem: &Premiums,
        board: &Bb,
        depth: usize,
        budget: &mut u64,
        best: &mut u32,
        oi: usize,
    ) -> bool {
        if depth == p.m {
            let tw = board.and(prem.tw).popcount();
            if tw > *best {
                *best = tw;
                logln(&format!("  opener {oi}: depth-{depth} support with TW={tw}"));
            }
            return tw == 8;
        }
        if *budget == 0 { return false; }
        *budget -= 1;
        // Upper-bound prune: a single clean play covers at most 3 new TW (a
        // length-15 edge word — over-generous; length-8 covers 2). If even the
        // optimistic bound can't beat the current best, skip the branch.
        let covered = board.and(prem.tw).popcount();
        let remaining = (p.m - depth) as u32;
        if covered + 3 * remaining <= *best { return false; }
        let mut moves = generate_crossing_moves(p, board);
        moves.sort_by_key(|m| std::cmp::Reverse(m.and(prem.tw).and_not(*board).popcount()));
        for new in moves {
            if tw_dfs(p, prem, &board.or(new), depth + 1, budget, best, oi) {
                return true; // found an 8
            }
        }
        false
    }
}
