//! Spike: finalise the four-×9 "H" into a 14-play PERFECT GAME, MAXIMISING score
//! within the fixed support family (docs/research/0020 proved feasibility; 0021
//! pushes the score).
//!
//! "Perfect game" = exactly 14 plays, every play a bingo (7 new tiles, +50), 98
//! tiles placed, 2 left in the bag. The four-×9 "H" core supplies plays 1–9
//! (A opener+merge+fill, B build+fill, C build+fill, D build+fill, 63 tiles incl.
//! the 6 merge-scaffold tiles); five HORIZONTAL 8-letter fillers on the "safe"
//! interior rows add the last 35 tiles → 14 plays / 98 tiles. The family is
//! incidental-word-free BY CONSTRUCTION (occupancy run-scan, `geometry_ok`), so
//! legality collapses to "is each played word in CSW21?".
//!
//! MAXIMISATION. The four ×9 plays dominate the score, but the score-optimal core
//! (0019, ~1829) leaves a vowel-heavy remainder that cannot be tiled. So we
//! branch-and-bound over frames in DESCENDING frame-score order, attempting bag
//! closure on each, and keep the highest-scoring frame that closes (fillers
//! preferring double-word rows). The frame-score is a pure sum of precomputed
//! per-line scores, so ranking all interlocked quadruples is cheap.
//!
//! Run:  cargo run --release --bin spike_perfect [CSW21_path]

use scrabble_support::fill_closure::{self, Cand};
use scrabble_support::premium::Premiums;
use scrabble_support::topology::{Overlap, Word};
use scrabble_support::words::{li, BAG};
use std::collections::{HashMap, HashSet};

const CSW21: &str = "/Users/mtirard/Developer/scrabble/CSW21.txt";
const BLANKS: i32 = 2;
/// How many top-frame-score quadruples to keep for the closure phase. The score
/// is dominated by the four ×9 plays, and the highest-frame-score quadruples
/// close readily, so the maximum sits near the top — a few thousand suffices.
const TOP_K: usize = 120;
/// Per-`solve` candidate-examination budget. Most layouts do NOT close (their
/// pin-set can't tile the leftover) and would otherwise scan a huge tree; this
/// bounds the work. A genuine closure on a tileable leftover is found in far
/// fewer examinations, so closures are not lost in practice.
const SOLVE_BUDGET: u64 = 600_000;
/// Cutoff bound on (merge P2 + 5 fillers) for branch-and-bound. A DW 8-letter
/// filler tops out ~180, the merge ~150 ⇒ realistic fill ≤ ~750. Heuristic (not a
/// proven upper bound): a frame is skipped once its frame-score + this can't beat
/// the best total. Raise toward ~1100 for a guaranteed maximum.
const FILL_UB: u32 = 800;
/// Cap on closure attempts (non-empty layouts) per frame. Layouts are DW-row-first
/// so the highest-scoring filler arrangements are tried first; this bounds the
/// per-frame cost so the search sweeps many frames.
const MAX_LAYOUTS_PER_FRAME: usize = 120;

// ---- tile-id scheme (shared with spike_four_x9) ----
fn a_id(c: usize) -> u32 {
    c as u32
}
fn b_id(r: usize) -> u32 {
    if r == 7 {
        7
    } else {
        100 + r as u32
    }
}
fn c_id(c: usize) -> u32 {
    if c == 7 {
        100
    } else {
        200 + c as u32
    }
}
fn d_id(c: usize) -> u32 {
    if c == 7 {
        114
    } else {
        300 + c as u32
    }
}

struct WordInst {
    dir: char,
    row: usize,
    col: usize,
    letters: Vec<u8>,
    reused: Vec<usize>,
    tiles: Vec<u32>,
}
impl WordInst {
    fn score(&self, prem: &Premiums, blanked: &HashSet<u32>) -> u32 {
        let overlaps: Vec<Overlap> = self
            .reused
            .iter()
            .map(|&p| Overlap { index: p + 1, cross_turn: 0, cross_index: 0 })
            .collect();
        let word = Word {
            direction: self.dir,
            row: self.row,
            col: self.col,
            length: self.letters.len(),
            overlaps,
        };
        let blanks: Vec<usize> = (0..self.letters.len())
            .filter(|&i| blanked.contains(&self.tiles[i]))
            .collect();
        let s = std::str::from_utf8(&self.letters).unwrap();
        scrabble_support::fill::word_score(prem, &word, s, &blanks)
    }
}

fn load_words() -> HashMap<usize, Vec<Vec<u8>>> {
    let path = std::env::args().nth(1).unwrap_or_else(|| CSW21.to_string());
    let text = std::fs::read_to_string(&path).expect("read CSW21");
    let mut by_len: HashMap<usize, Vec<Vec<u8>>> = Default::default();
    for line in text.lines() {
        let w = line.trim();
        if w.is_empty() || !w.bytes().all(|b| b.is_ascii_uppercase()) {
            continue;
        }
        by_len.entry(w.len()).or_default().push(w.bytes().collect());
    }
    by_len
}

#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
enum Side {
    L,
    R,
}

#[derive(Clone)]
struct Layout {
    mpos: usize,
    fillers: Vec<(usize, Side)>,
}

fn pin_pos(side: Side) -> usize {
    match side {
        Side::L => 7,
        Side::R => 0,
    }
}

const SAFE: [usize; 8] = [2, 3, 4, 5, 9, 10, 11, 12];

/// Letter-independent: with the frame + merge scaffold + fillers, the ONLY
/// maximal runs (len ≥ 2) are the 4 frame lines, the col-7 word, the merge word
/// and the 5 fillers — i.e. NO incidental cross-words form.
fn geometry_ok(merge_col: usize, lay: &Layout) -> bool {
    let top = 7 - lay.mpos;
    let mut occ = [[false; 15]; 15];
    for c in 0..15 {
        occ[0][c] = true;
        occ[7][c] = true;
        occ[14][c] = true;
        occ[c][7] = true;
    }
    for p in 0..7 {
        occ[top + p][merge_col] = true;
    }
    for &(r, side) in &lay.fillers {
        let (lo, hi) = match side {
            Side::L => (0usize, 7usize),
            Side::R => (7usize, 14usize),
        };
        for c in lo..=hi {
            occ[r][c] = true;
        }
    }
    // Exactly 98 distinct cells must be occupied (frame 57 + merge scaffold 6 +
    // 5 fillers × 7 = 98). The run-set check alone is NOT enough: a filler whose
    // span includes `merge_col` on a scaffold row shares that cell with the merge
    // word — the runs still match, but the filler then lays only 6 new tiles, not
    // 7. Requiring 98 occupied cells rejects exactly those collisions, keeping
    // every play a true 7-tile bingo.
    let cells: usize = occ.iter().flatten().filter(|&&x| x).count();
    if cells != 98 {
        return false;
    }
    let expected = expected_runs(merge_col, lay);
    let actual = actual_runs(&|r, c| occ[r][c]);
    actual == expected
}

fn expected_runs(merge_col: usize, lay: &Layout) -> HashSet<(char, usize, usize, usize)> {
    let top = 7 - lay.mpos;
    let mut e = HashSet::new();
    e.insert(('H', 0, 0, 15));
    e.insert(('H', 7, 0, 15));
    e.insert(('H', 14, 0, 15));
    e.insert(('V', 7, 0, 15));
    e.insert(('V', merge_col, top, 7));
    for &(r, side) in &lay.fillers {
        match side {
            Side::L => e.insert(('H', r, 0, 8)),
            Side::R => e.insert(('H', r, 7, 8)),
        };
    }
    e
}

fn actual_runs(occ: &dyn Fn(usize, usize) -> bool) -> HashSet<(char, usize, usize, usize)> {
    let mut a = HashSet::new();
    for r in 0..15 {
        let mut c = 0;
        while c < 15 {
            if occ(r, c) {
                let st = c;
                while c < 15 && occ(r, c) {
                    c += 1;
                }
                if c - st >= 2 {
                    a.insert(('H', r, st, c - st));
                }
            } else {
                c += 1;
            }
        }
    }
    for c in 0..15 {
        let mut r = 0;
        while r < 15 {
            if occ(r, c) {
                let st = r;
                while r < 15 && occ(r, c) {
                    r += 1;
                }
                if r - st >= 2 {
                    a.insert(('V', c, st, r - st));
                }
            } else {
                r += 1;
            }
        }
    }
    a
}

/// Structurally-valid layouts for a merge_col (cached). DW filler rows first so
/// the closure phase tends to find high-scoring fillers early.
fn valid_layouts(merge_col: usize) -> Vec<Layout> {
    let mut out = Vec::new();
    for mask in 0u32..(1 << 8) {
        if mask.count_ones() != 5 {
            continue;
        }
        let rows: Vec<usize> = (0..8).filter(|i| mask & (1 << i) != 0).map(|i| SAFE[i]).collect();
        for sides in 0u32..(1 << 5) {
            let fillers: Vec<(usize, Side)> = rows
                .iter()
                .enumerate()
                .map(|(i, &r)| (r, if sides & (1 << i) != 0 { Side::R } else { Side::L }))
                .collect();
            for mpos in 1..=5usize {
                let lay = Layout { mpos, fillers: fillers.clone() };
                if geometry_ok(merge_col, &lay) {
                    out.push(lay);
                }
            }
        }
    }
    // count DW-row fillers (rows 2,3,4,10,11,12); more DW first.
    let dw = |r: usize| matches!(r, 2 | 3 | 4 | 10 | 11 | 12);
    out.sort_by_key(|l| std::cmp::Reverse(l.fillers.iter().filter(|(r, _)| dw(*r)).count()));
    out
}

#[derive(Clone)]
struct ACand {
    w: Vec<u8>,
    s: usize,
    opener_col: usize,
    merge_col: usize,
    f: u32, // P1 opener + P3 row7 ×9 (both +50), 0-blank
}
#[derive(Clone)]
struct BlockCand {
    w: Vec<u8>,
    s: usize,
    x9: u32,         // row/col ×9 finish +50
    col_build: u32,  // col-7 8-block build (centre reused) +50
    edge_build: u32, // row-0/14 8-block build ((·,7) reused) +50
}

fn main() {
    let prem = Premiums::standard();
    let by_len = load_words();
    let w15 = &by_len[&15];
    let w8set: HashSet<Vec<u8>> = by_len[&8].iter().cloned().collect();
    let w7set: HashSet<Vec<u8>> = by_len[&7].iter().cloned().collect();
    let w15set: HashSet<Vec<u8>> = w15.iter().cloned().collect();
    eprintln!("15->{}  8->{}  7->{}", w15.len(), w8set.len(), w7set.len());

    // pin buckets with PRECOMPUTED free histograms (frame-independent): bucket a
    // word by (pin pos, pinned letter); store its free hist (full hist minus the
    // pinned letter) so the per-frame `prepare` is a cheap deficit filter rather
    // than a per-word histogram recompute. (Common pin letters give 10k-word
    // buckets, scanned once per frame — this is the search's hot loop.)
    type Pair = (Vec<u8>, [u8; 26]);
    let full_hist = |w: &[u8]| -> [u8; 26] {
        let mut h = [0u8; 26];
        for &b in w {
            h[li(b)] += 1;
        }
        h
    };
    // p8[0]=pin at pos0 (R filler), p8[1]=pin at pos7 (L filler)
    let mut p8: Vec<Vec<Vec<Pair>>> = vec![vec![Vec::new(); 26]; 2];
    for w in &by_len[&8] {
        let h = full_hist(w);
        let mut f0 = h;
        f0[li(w[0])] -= 1;
        p8[0][li(w[0])].push((w.clone(), f0));
        let mut f7 = h;
        f7[li(w[7])] -= 1;
        p8[1][li(w[7])].push((w.clone(), f7));
    }
    let mut p7: Vec<Vec<Vec<Pair>>> = vec![vec![Vec::new(); 26]; 6];
    for w in &by_len[&7] {
        let h = full_hist(w);
        for pos in 1..=5usize {
            let mut f = h;
            f[li(w[pos])] -= 1;
            p7[pos][li(w[pos])].push((w.clone(), f));
        }
    }
    // prepare: keep pairs whose free hist fits leftover within the blank budget.
    let prep = |pairs: &[Pair], leftover: &[i32; 26], blanks: i32| -> Vec<Cand> {
        pairs
            .iter()
            .filter_map(|(w, f)| {
                let mut d = 0i32;
                for l in 0..26 {
                    let x = f[l] as i32 - leftover[l];
                    if x > 0 {
                        d += x;
                        if d > blanks {
                            return None;
                        }
                    }
                }
                Some(Cand { word: w.clone(), free: *f })
            })
            .collect()
    };

    // id arrays for scoring
    let a_tiles: Vec<u32> = (0..15).map(a_id).collect();
    let c_ids: Vec<u32> = (0..15).map(c_id).collect();
    let no_blank = HashSet::new();
    let finish = |dir, row, col, w: &[u8], s: usize, tiles: Vec<u32>| WordInst {
        dir,
        row,
        col,
        letters: w.to_vec(),
        reused: (s..=s + 7).collect(),
        tiles,
    };

    // ---- frame candidate pools, with precomputed per-line scores ----
    let mut a_by_centre: HashMap<u8, Vec<ACand>> = Default::default();
    let mut block_by_centre: HashMap<u8, Vec<BlockCand>> = Default::default();
    let mut block_all: Vec<BlockCand> = Vec::new();

    for w in w15 {
        let mut block_s = Vec::new();
        for s in 1..=6usize {
            if w8set.contains(&w[s..s + 8]) {
                block_s.push(s);
            }
        }
        if block_s.is_empty() {
            continue;
        }
        for &s in &block_s {
            let x9 = finish('H', 0, 0, w, s, c_ids.clone()).score(&prem, &no_blank) + 50;
            let col_build = WordInst {
                dir: 'V',
                row: s,
                col: 7,
                letters: w[s..s + 8].to_vec(),
                reused: vec![7 - s],
                tiles: (s..s + 8).map(b_id).collect(),
            }
            .score(&prem, &no_blank)
                + 50;
            let edge_build = WordInst {
                dir: 'H',
                row: 0,
                col: s,
                letters: w[s..s + 8].to_vec(),
                reused: vec![7 - s],
                tiles: (s..s + 8).map(c_id).collect(),
            }
            .score(&prem, &no_blank)
                + 50;
            let bc = BlockCand { w: w.clone(), s, x9, col_build, edge_build };
            block_by_centre.entry(w[7]).or_default().push(bc.clone());
            block_all.push(bc);
            for &(op, opcol, mcol) in &[(&w[s..s + 7], s, s + 7), (&w[s + 1..s + 8], s + 1, s)] {
                if !w7set.contains(op) || matches!(mcol, 6 | 7 | 8) {
                    continue;
                }
                let p1 = WordInst {
                    dir: 'H',
                    row: 7,
                    col: opcol,
                    letters: w[opcol..opcol + 7].to_vec(),
                    reused: vec![],
                    tiles: (opcol..opcol + 7).map(a_id).collect(),
                }
                .score(&prem, &no_blank)
                    + 50;
                let p3 = finish('H', 7, 0, w, s, a_tiles.clone()).score(&prem, &no_blank) + 50;
                a_by_centre.entry(w[7]).or_default().push(ACand {
                    w: w.clone(),
                    s,
                    opener_col: opcol,
                    merge_col: mcol,
                    f: p1 + p3,
                });
            }
        }
    }
    eprintln!(
        "pools: A centres={} block centres={} block instances={}",
        a_by_centre.len(),
        block_by_centre.len(),
        block_all.len()
    );

    let mut layouts_by_mc: HashMap<usize, Vec<Layout>> = Default::default();
    for mc in [1, 2, 3, 4, 5, 9, 10, 11, 12, 13] {
        layouts_by_mc.insert(mc, valid_layouts(mc));
    }

    // ---- rank frames by frame-score (excl. merge), keep top-K (bag-fit only) ----
    let frame_hist = |a: &ACand, b: &BlockCand, c: &BlockCand, d: &BlockCand| -> [i32; 26] {
        let mut h = [0i32; 26];
        for col in 0..15 {
            h[li(a.w[col])] += 1;
        }
        for r in 0..15 {
            if r != 7 {
                h[li(b.w[r])] += 1;
            }
        }
        for col in 0..15 {
            if col != 7 {
                h[li(c.w[col])] += 1;
            }
        }
        for col in 0..15 {
            if col != 7 {
                h[li(d.w[col])] += 1;
            }
        }
        h
    };

    #[derive(Clone)]
    struct Frame {
        a: ACand,
        b: BlockCand,
        c: BlockCand,
        d: BlockCand,
        core: u32, // frame-score excl. merge
    }
    // bounded top-K via a size-K min-heap (pops the smallest core when full)
    impl PartialEq for Frame {
        fn eq(&self, o: &Self) -> bool {
            self.core == o.core
        }
    }
    impl Eq for Frame {}
    impl PartialOrd for Frame {
        fn partial_cmp(&self, o: &Self) -> Option<std::cmp::Ordering> {
            Some(self.cmp(o))
        }
    }
    impl Ord for Frame {
        fn cmp(&self, o: &Self) -> std::cmp::Ordering {
            self.core.cmp(&o.core)
        }
    }
    use std::cmp::Reverse;
    use std::collections::BinaryHeap;
    let mut heap: BinaryHeap<Reverse<Frame>> = BinaryHeap::with_capacity(TOP_K + 1);
    let mut min_core = 0u32; // smallest core in the heap once full
    let mut frames_seen = 0u64;

    for b in &block_all {
        let (Some(av), Some(cv), Some(dv)) =
            (a_by_centre.get(&b.w[7]), block_by_centre.get(&b.w[0]), block_by_centre.get(&b.w[14]))
        else {
            continue;
        };
        let bterm = b.x9 + b.col_build;
        for a in av {
            if layouts_by_mc[&a.merge_col].is_empty() {
                continue;
            }
            let aterm = a.f + bterm;
            for c in cv {
                let acterm = aterm + c.x9 + c.edge_build;
                for d in dv {
                    frames_seen += 1;
                    let core = acterm + d.x9 + d.edge_build;
                    if heap.len() == TOP_K && core <= min_core {
                        continue;
                    }
                    let fh = frame_hist(a, b, c, d);
                    if (0..26).any(|l| fh[l] > BAG[l] as i32) {
                        continue;
                    }
                    heap.push(Reverse(Frame {
                        a: a.clone(),
                        b: b.clone(),
                        c: c.clone(),
                        d: d.clone(),
                        core,
                    }));
                    if heap.len() > TOP_K {
                        heap.pop();
                    }
                    if heap.len() == TOP_K {
                        min_core = heap.peek().unwrap().0.core;
                    }
                }
            }
        }
    }
    let mut top: Vec<Frame> = heap.into_iter().map(|r| r.0).collect();
    top.sort_by(|x, y| y.core.cmp(&x.core));
    eprintln!(
        "frames_seen={} kept={} (core range {}..{})",
        frames_seen,
        top.len(),
        top.last().map(|f| f.core).unwrap_or(0),
        top.first().map(|f| f.core).unwrap_or(0)
    );

    // ---- closure phase: descending core, B&B, keep best full-game total ----
    let mut best: Option<Best> = None;
    let mut closeable_seen = 0u64;
    for (fi, fr) in top.iter().enumerate() {
        if fi % 25 == 0 {
            eprintln!(
                "  closure phase {}/{} (core {}, best {}, closeable {})",
                fi,
                top.len(),
                fr.core,
                best.as_ref().map(|b| b.realised.total).unwrap_or(0),
                closeable_seen
            );
        }
        if let Some(b) = &best {
            if fr.core + FILL_UB <= b.realised.total {
                eprintln!(
                    "B&B cutoff at frame {}/{} (core {} + {} <= best {})",
                    fi, top.len(), fr.core, FILL_UB, b.realised.total
                );
                break;
            }
        }
        let a = &fr.a;
        let b = &fr.b;
        let c = &fr.c;
        let d = &fr.d;
        let fh = frame_hist(a, b, c, d);
        let leftover: [i32; 26] = std::array::from_fn(|l| BAG[l] as i32 - fh[l]);
        let merge_letter = a.w[a.merge_col];

        // per-frame candidate caches (computed once; reused across layouts)
        let mut merge_cands: [Option<Vec<Cand>>; 6] = Default::default();
        for mpos in 1..=5usize {
            merge_cands[mpos] = Some(prep(&p7[mpos][li(merge_letter)], &leftover, BLANKS));
        }
        // filler cands by (row, side)
        let mut filler_cands: HashMap<(usize, Side), Vec<Cand>> = HashMap::new();
        for &r in &SAFE {
            for side in [Side::L, Side::R] {
                let posidx = if pin_pos(side) == 0 { 0 } else { 1 };
                filler_cands.insert((r, side), prep(&p8[posidx][li(b.w[r])], &leftover, BLANKS));
            }
        }

        let mut frame_closed = false;
        let mut layouts_tried = 0usize;
        for lay in &layouts_by_mc[&a.merge_col] {
            if layouts_tried >= MAX_LAYOUTS_PER_FRAME {
                break;
            }
            // assemble BORROWED cand lists from caches (no clones)
            let mc = merge_cands[lay.mpos].as_ref().unwrap();
            if mc.is_empty() {
                continue;
            }
            let mut cands: Vec<&[Cand]> = vec![mc.as_slice()];
            let mut empty = false;
            for &(r, side) in &lay.fillers {
                let cs = &filler_cands[&(r, side)];
                if cs.is_empty() {
                    empty = true;
                    break;
                }
                cands.push(cs.as_slice());
            }
            if empty {
                continue;
            }
            layouts_tried += 1;
            // fail-first ordering with permutation back to slot order
            let mut order: Vec<usize> = (0..cands.len()).collect();
            order.sort_by_key(|&i| cands[i].len());
            let ordered: Vec<&[Cand]> = order.iter().map(|&i| cands[i]).collect();
            let Some(words_ord) = fill_closure::solve_budget(leftover, BLANKS, &ordered, SOLVE_BUDGET)
            else {
                continue;
            };
            let mut fill_words = vec![Vec::new(); cands.len()];
            for (oi, &si) in order.iter().enumerate() {
                fill_words[si] = words_ord[oi].clone();
            }
            frame_closed = true;
            // score this realisation
            let r = realise(&prem, a, b, c, d, lay, &fill_words);
            let better = best.as_ref().map_or(true, |bst| r.total > bst.realised.total);
            if better {
                eprintln!(
                    "  best {} (frame {}/{}, core {}) {} ...",
                    r.total,
                    fi,
                    top.len(),
                    fr.core,
                    String::from_utf8_lossy(&a.w)
                );
                best = Some(Best {
                    a: a.clone(),
                    b: b.clone(),
                    c: c.clone(),
                    d: d.clone(),
                    lay: lay.clone(),
                    fill_words: fill_words.clone(),
                    realised: r,
                });
            }
        }
        if frame_closed {
            closeable_seen += 1;
        }
    }

    eprintln!("closeable frames examined: {}", closeable_seen);
    let Some(best) = best else {
        println!("NO closeable frame in top-{}", TOP_K);
        return;
    };
    print_best(&best, &w7set, &w8set, &w15set);
}

struct Realised {
    scores: [u32; 14], // P1..P14 (P10..P14 are the 5 fillers in layout order)
    total: u32,
    blanked: HashSet<u32>,
    grid: [[u8; 15]; 15],
    tid: [[u32; 15]; 15],
    blanks_used: i32,
}
struct Best {
    a: ACand,
    b: BlockCand,
    c: BlockCand,
    d: BlockCand,
    lay: Layout,
    fill_words: Vec<Vec<u8>>,
    realised: Realised,
}

/// Build the board, place ≤2 blanks, and score all 14 plays with the engine.
#[allow(clippy::too_many_arguments)]
fn realise(
    prem: &Premiums,
    a: &ACand,
    b: &BlockCand,
    c: &BlockCand,
    d: &BlockCand,
    lay: &Layout,
    fill_words: &[Vec<u8>],
) -> Realised {
    let aw = &a.w;
    let bw = &b.w;
    let cw = &c.w;
    let dw = &d.w;
    let merge = &fill_words[0];
    let fillers: Vec<&Vec<u8>> = fill_words[1..].iter().collect();
    let merge_col = a.merge_col;
    let top = 7 - lay.mpos;

    let mut grid = [[0u8; 15]; 15];
    let mut tid = [[0u32; 15]; 15];
    for col in 0..15 {
        grid[7][col] = aw[col];
        tid[7][col] = a_id(col);
    }
    for r in 0..15 {
        grid[r][7] = bw[r];
        tid[r][7] = b_id(r);
    }
    for col in 0..15 {
        grid[0][col] = cw[col];
        tid[0][col] = c_id(col);
        grid[14][col] = dw[col];
        tid[14][col] = d_id(col);
    }
    let mut sid = 400u32;
    for p in 0..7 {
        let r = top + p;
        if r == 7 {
            continue;
        }
        grid[r][merge_col] = merge[p];
        tid[r][merge_col] = sid;
        sid += 1;
    }
    let mut fsid = 500u32;
    for (i, &(r, side)) in lay.fillers.iter().enumerate() {
        let lo = match side {
            Side::L => 0usize,
            Side::R => 7usize,
        };
        for (p, &ch) in fillers[i].iter().enumerate() {
            let col = lo + p;
            if col == 7 {
                continue;
            }
            grid[r][col] = ch;
            tid[r][col] = fsid;
            fsid += 1;
        }
    }

    // blank assignment over the 98 distinct placed tiles
    let mut hist = [0i32; 26];
    let mut by_letter_ids: Vec<Vec<u32>> = vec![Vec::new(); 26];
    let mut seen: HashSet<u32> = HashSet::new();
    for r in 0..15 {
        for col in 0..15 {
            if grid[r][col] != 0 && seen.insert(tid[r][col]) {
                hist[li(grid[r][col])] += 1;
                by_letter_ids[li(grid[r][col])].push(tid[r][col]);
            }
        }
    }
    let mut blanked: HashSet<u32> = HashSet::new();
    let mut blanks_used = 0;
    for l in 0..26 {
        let deficit = hist[l] - BAG[l] as i32;
        if deficit > 0 {
            blanks_used += deficit;
            for &id in by_letter_ids[l].iter().take(deficit as usize) {
                blanked.insert(id);
            }
        }
    }

    // score 14 plays
    let a_tiles: Vec<u32> = (0..15).map(a_id).collect();
    let col_tiles: Vec<u32> = (0..15).map(b_id).collect();
    let c_ids: Vec<u32> = (0..15).map(c_id).collect();
    let d_ids: Vec<u32> = (0..15).map(d_id).collect();
    let finish = |dir, row, col, w: &[u8], s: usize, tiles: Vec<u32>| WordInst {
        dir,
        row,
        col,
        letters: w.to_vec(),
        reused: (s..=s + 7).collect(),
        tiles,
    };
    let p1 = WordInst {
        dir: 'H',
        row: 7,
        col: a.opener_col,
        letters: aw[a.opener_col..a.opener_col + 7].to_vec(),
        reused: vec![],
        tiles: (a.opener_col..a.opener_col + 7).map(a_id).collect(),
    }
    .score(prem, &blanked)
        + 50;
    let mut vtiles = vec![0u32; 7];
    {
        let mut s = 400u32;
        for p in 0..7 {
            if p == lay.mpos {
                vtiles[p] = a_id(merge_col);
            } else {
                vtiles[p] = s;
                s += 1;
            }
        }
    }
    let vinst = WordInst { dir: 'V', row: top, col: merge_col, letters: merge.clone(), reused: vec![], tiles: vtiles };
    let block_positions: Vec<usize> = (0..8).filter(|&p| a.s + p != merge_col).collect();
    let ext = WordInst {
        dir: 'H',
        row: 7,
        col: a.s,
        letters: aw[a.s..a.s + 8].to_vec(),
        reused: block_positions,
        tiles: (a.s..a.s + 8).map(a_id).collect(),
    };
    let p2 = vinst.score(prem, &blanked) + ext.score(prem, &blanked) + 50;
    let p3 = finish('H', 7, 0, aw, a.s, a_tiles).score(prem, &blanked) + 50;
    let p4 = WordInst {
        dir: 'V',
        row: b.s,
        col: 7,
        letters: bw[b.s..b.s + 8].to_vec(),
        reused: vec![7 - b.s],
        tiles: (b.s..b.s + 8).map(b_id).collect(),
    }
    .score(prem, &blanked)
        + 50;
    let p5 = finish('V', 0, 7, bw, b.s, col_tiles).score(prem, &blanked) + 50;
    let p6 = WordInst {
        dir: 'H',
        row: 0,
        col: c.s,
        letters: cw[c.s..c.s + 8].to_vec(),
        reused: vec![7 - c.s],
        tiles: (c.s..c.s + 8).map(c_id).collect(),
    }
    .score(prem, &blanked)
        + 50;
    let p7 = finish('H', 0, 0, cw, c.s, c_ids).score(prem, &blanked) + 50;
    let p8 = WordInst {
        dir: 'H',
        row: 14,
        col: d.s,
        letters: dw[d.s..d.s + 8].to_vec(),
        reused: vec![7 - d.s],
        tiles: (d.s..d.s + 8).map(d_id).collect(),
    }
    .score(prem, &blanked)
        + 50;
    let p9 = finish('H', 14, 0, dw, d.s, d_ids).score(prem, &blanked) + 50;

    let mut scores = [0u32; 14];
    scores[..9].copy_from_slice(&[p1, p2, p3, p4, p5, p6, p7, p8, p9]);
    let mut fsid2 = 500u32;
    for (i, &(r, side)) in lay.fillers.iter().enumerate() {
        let (lo, pp) = match side {
            Side::L => (0usize, 7usize),
            Side::R => (7usize, 0usize),
        };
        let mut tiles = vec![0u32; 8];
        for p in 0..8 {
            if lo + p == 7 {
                tiles[p] = b_id(r);
            } else {
                tiles[p] = fsid2;
                fsid2 += 1;
            }
        }
        scores[9 + i] = WordInst {
            dir: 'H',
            row: r,
            col: lo,
            letters: fillers[i].clone(),
            reused: vec![pp],
            tiles,
        }
        .score(prem, &blanked)
            + 50;
    }
    let total = scores.iter().sum();
    Realised { scores, total, blanked, grid, tid, blanks_used }
}

fn print_best(best: &Best, w7set: &HashSet<Vec<u8>>, w8set: &HashSet<Vec<u8>>, w15set: &HashSet<Vec<u8>>) {
    let a = &best.a;
    let b = &best.b;
    let c = &best.c;
    let d = &best.d;
    let lay = &best.lay;
    let merge = &best.fill_words[0];
    let fillers: Vec<&Vec<u8>> = best.fill_words[1..].iter().collect();
    let r = &best.realised;
    let top = 7 - lay.mpos;

    // full legality re-validation of the winner
    assert!(w15set.contains(&a.w) && w15set.contains(&b.w) && w15set.contains(&c.w) && w15set.contains(&d.w));
    assert!(w7set.contains(&a.w[a.opener_col..a.opener_col + 7].to_vec()), "opener");
    assert!(w8set.contains(&a.w[a.s..a.s + 8].to_vec()), "A block");
    assert!(w8set.contains(&b.w[b.s..b.s + 8].to_vec()), "B block");
    assert!(w8set.contains(&c.w[c.s..c.s + 8].to_vec()), "C block");
    assert!(w8set.contains(&d.w[d.s..d.s + 8].to_vec()), "D block");
    assert!(w7set.contains(merge), "merge");
    assert_eq!(merge[lay.mpos], a.w[a.merge_col], "merge in-line pin");
    for (i, &(row, side)) in lay.fillers.iter().enumerate() {
        assert!(w8set.contains(fillers[i]), "filler");
        assert_eq!(fillers[i][pin_pos(side)], b.w[row], "filler pin");
    }
    assert!(r.blanks_used <= BLANKS, "blanks {}", r.blanks_used);
    let placed = r.grid.iter().flatten().filter(|&&x| x != 0).count();
    assert_eq!(placed, 98, "98 tiles");
    let occ = |rr: usize, cc: usize| r.grid[rr][cc] != 0;
    assert_eq!(actual_runs(&occ), expected_runs(a.merge_col, lay), "incidental word");

    let sw = |w: &[u8]| String::from_utf8_lossy(w).into_owned();
    println!("\n=== four-×9 'H' PERFECT GAME (score-maximised) — 14 plays, 98 tiles, all 8 TWs ===");
    println!("A row7  : {}  s={} opener_col={} merge_col={}", sw(&a.w), a.s, a.opener_col, a.merge_col);
    println!("B col7  : {}  s={}", sw(&b.w), b.s);
    println!("C row0  : {}  s={}", sw(&c.w), c.s);
    println!("D row14 : {}  s={}", sw(&d.w), d.s);
    println!("merge   : {}  in-line pos {} (col {}, rows {}..{})", sw(merge), lay.mpos, a.merge_col, top, top + 6);
    println!("centres : A[7]=B[7]={}  C[7]=B[0]={}  D[7]=B[14]={}", a.w[7] as char, b.w[0] as char, b.w[14] as char);
    println!("blanks  : {}/2", r.blanks_used);
    println!("\nfillers (5 × 8-letter, safe rows):");
    for (i, &(row, side)) in lay.fillers.iter().enumerate() {
        let sd = if side == Side::L { "L cols0-7" } else { "R cols7-14" };
        println!("  row {:>2} {:<10} {}  = {}", row, sd, sw(fillers[i]), r.scores[9 + i]);
    }
    let labels = [
        "P1  opener", "P2  merge", "P3  row7 ×9", "P4  col7 build", "P5  col7 ×9", "P6  row0 build",
        "P7  row0 ×9", "P8  row14 build", "P9  row14 ×9",
    ];
    println!();
    for (l, s) in labels.iter().zip(r.scores.iter()) {
        println!("{:<16} = {}", l, s);
    }
    for i in 0..5 {
        println!("{:<16} = {}", format!("P{:<2} filler", 10 + i), r.scores[9 + i]);
    }
    println!("\n14-PLAY TOTAL = {}", r.total);

    println!("\n### Board\n```");
    print!("   ");
    for col in 0..15 {
        print!("{:>3}", col);
    }
    println!();
    for row in 0..15 {
        print!("{:>2} ", row);
        for col in 0..15 {
            if r.grid[row][col] == 0 {
                print!("  .");
            } else {
                let ch = r.grid[row][col];
                let ch = if r.blanked.contains(&r.tid[row][col]) { ch.to_ascii_lowercase() } else { ch };
                print!("  {}", ch as char);
            }
        }
        println!();
    }
    println!("```");
}
