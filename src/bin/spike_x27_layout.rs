//! Spike: FREE THE COLUMN LAYOUT to capture BOTH row-0 DLs (cols 3 and 11) on the
//! ×27 fill (docs/research/0026). 0024/0025 fixed the separator set at {3,5,10,12},
//! so col 3 was a separator (fill-NEW ⇒ its DL scored ×27) but col 11 was a
//! descender top (the fill REUSED it ⇒ its DL scored ×1 for the descender). That
//! made 0024's "legal fill ≤ 1265" a LAYOUT-CONDITIONAL ceiling: `fill_play_ub`
//! counted only the col-3 DL.
//!
//! This binary sweeps separator layouts with {3,11} ⊆ sep, so BOTH DLs sit on
//! fill-NEW tiles and the fill score becomes
//!     27·(Σ values + value@col3 + value@col11) − 27·Σ(over-bag) + 50,
//! which can exceed 1265 (e.g. a Z at col 11 adds 27·10 = +270 over a 1-point
//! reuse). The dominant knob is again the FILL, swept in descending generalized-UB
//! order with branch-and-bound; the row-14 ×9 bottom edge (0025) and the spine are
//! inner levers.
//!
//! THE LAYOUT GEOMETRY. Separators are 4 columns among {1..6, 8..13}; the other 8
//! are descender tops. Col 7 (TW) splits the non-TW columns into two halves of 6:
//! left {1..6}, right {8..13}. To capture both DLs we need {3,11} ⊆ sep. A half of
//! 6 columns with only ONE separator always leaves a run of ≥3 consecutive tops
//! (a TRIPLE — needs a 3-wide block kernel, ADR-0007 deferred), so each half needs
//! a SECOND separator: left = {3, x}, right = {11, y}. That uses all 4 separators.
//! Avoiding any 3-run of tops forces x ∈ {4,5,6} and y ∈ {8,9,10} (9 layouts). The
//! pair/single partition is derived per layout from the runs of consecutive tops:
//!   x=4 ⇒ pairs {(1,2),(5,6)}        x=5 ⇒ pair {(1,2)}, singles {4,6}
//!   x=6 ⇒ pairs {(1,2),(4,5)}        y=8 ⇒ pairs {(9,10),(12,13)}
//!   y=9 ⇒ pair {(12,13)}, singles {8,10}   y=10 ⇒ pairs {(8,9),(12,13)}
//! Cols 1,2 are ALWAYS a pair (never separators), so the fill's (f[1],f[2]) must be
//! a valid CSW21 bigram — the row-0 pair-top gate, generalized to every pair the
//! layout creates (the 0024 transient-legality lesson).
//!
//! BOTTOM EDGE (unchanged from 0025): one vertical descender at a separator col c
//! (rows 7→14, seeds (14,c)), an 8-letter ×3 build covering the mid-edge TW (14,7),
//! and a 15-letter ×9 finish capturing both corner TWs. The finish is a SECOND fill
//! (×9 over its whole sum) and is chosen first, pinning the 8 build cells + corners.
//!
//! SEARCH. Outer: fills by descending generalized fill-UB, B&B. For each fill, each
//! compatible layout (pair gate, pair feet block-reachable, single feet present);
//! for each compatible spine; finishes by ×9-UB with B&B; bottom col c ∈ sep; build
//! offset. The WHOLE closure (8 top descenders' interiors + the bottom descender)
//! is re-solved per attempt against the leftover bag via `fill_closure::solve_budget`.
//! Reuses `x27::Slab`, `fill_closure`, `board`, `words`, `premium`.
//! Run: cargo run --release --bin spike_x27_layout [CSW21_path]

use scrabble_support::board::{place_blanks, Board, Play, TileId};
use scrabble_support::fill_closure::{solve_budget, Cand};
use scrabble_support::premium::Premiums;
use scrabble_support::words::{li, WordList, BAG, VALUES};
use scrabble_support::x27::{Bigrams, Slab};
use std::collections::{HashMap, HashSet};

const CSW21: &str = "/Users/mtirard/Developer/scrabble/CSW21.txt";
const TW: [usize; 3] = [0, 7, 14];
const SPINE_LEN: usize = 14;
const BLANKS: i32 = 2;

const CORNER_BUDGET: u64 = 400_000;
/// Per-attempt exact-cover budget. A closure either appears quickly or we abandon
/// it and move on (heuristic; raise for completeness, lower for speed). NOTE: the
/// search is budget-sensitive — a run with this at 1.5M and MAX_SPINES at 800 found
/// individual fills closing higher than these bounds do (e.g. DEMYTHOLOGIZING
/// 2761→2770) but ran for over an hour without completing; 2783 is the best found
/// with the bounds below (which complete in ~15 min). See the 0026 honesty note.
const SOLVE_BUDGET: u64 = 300_000;
/// Compatible spines tried per (fill, layout), ranked by value (col-0 TW dominates).
const MAX_SPINES: usize = 250;
/// `best` is seeded with the 0025 record (2660): the explicit goal is to BEAT it by
/// capturing the col-11 DL, and a non-zero floor makes the B&B prune from attempt
/// one (without it the first qualifying fill grinds its whole spine×finish sweep
/// unpruned). A run finding nothing above this reports "no improvement over 2660".
const SEED_BEST: u32 = 2660;
/// Finishes tried per spine, swept in descending ×9 UB with B&B.
const MAX_FINISHES: usize = 30_000;
/// Heuristic UB on the 12 plays that are NEITHER the ×27 fill NOR the ×9 finish
/// (opener + spine ext + 8 top descenders + their incidentals + bottom descender +
/// ×3 build + 12 bingos). The 0025 game books 1048 here (2660 − 1265 − 347). Used
/// in BOTH B&B prunes; HEURISTIC (cf. 0024/0025 REST_UB), not a proven bound.
const OTHER12_UB: u32 = 1150;

type Hist = [u8; 26];
/// A pool-independent prepared closure candidate: (greedy score, word, free hist).
type PrepCand = (u32, Vec<u8>, Hist);

fn hist_excl(word: &[u8], excl: usize) -> Hist {
    let mut h = [0u8; 26];
    for (i, &b) in word.iter().enumerate() {
        if i != excl {
            h[li(b)] += 1;
        }
    }
    h
}
fn add(a: &Hist, b: &Hist) -> Hist {
    std::array::from_fn(|l| a[l] + b[l])
}
fn fits(free: &Hist, pool: &[i32; 26], blanks: i32) -> bool {
    let mut d = 0i32;
    for l in 0..26 {
        let x = free[l] as i32 - pool[l];
        if x > 0 {
            d += x;
            if d > blanks {
                return false;
            }
        }
    }
    true
}

/// One separator layout: the 4 separator columns (incl. 3 and 11), the descender
/// pairs (consecutive top columns), and the single (isolated) top columns. The 8
/// top columns are exactly `pairs` flattened ∪ `singles`.
#[derive(Clone)]
struct Layout {
    sep: Vec<usize>,
    pairs: Vec<(usize, usize)>,
    singles: Vec<usize>,
    desc: Vec<usize>,
}

/// Derive a layout from the left choice `x ∈ {4,5,6}` (the 2nd left separator,
/// besides col 3) and right `y ∈ {8,9,10}` (besides col 11). The pair/single
/// partition is the runs of consecutive top columns in each half.
fn layout(x: usize, y: usize) -> Layout {
    let (lp, ls): (Vec<(usize, usize)>, Vec<usize>) = match x {
        4 => (vec![(1, 2), (5, 6)], vec![]),
        5 => (vec![(1, 2)], vec![4, 6]),
        6 => (vec![(1, 2), (4, 5)], vec![]),
        _ => unreachable!(),
    };
    let (rp, rs): (Vec<(usize, usize)>, Vec<usize>) = match y {
        8 => (vec![(9, 10), (12, 13)], vec![]),
        9 => (vec![(12, 13)], vec![8, 10]),
        10 => (vec![(8, 9), (12, 13)], vec![]),
        _ => unreachable!(),
    };
    let mut sep = vec![3, x, 11, y];
    sep.sort_unstable();
    let pairs: Vec<(usize, usize)> = lp.into_iter().chain(rp).collect();
    let mut singles: Vec<usize> = ls.into_iter().chain(rs).collect();
    singles.sort_unstable();
    let mut desc: Vec<usize> = pairs
        .iter()
        .flat_map(|&(a, b)| [a, b])
        .chain(singles.iter().copied())
        .collect();
    desc.sort_unstable();
    Layout { sep, pairs, singles, desc }
}

/// All 9 layouts, in a deterministic order.
fn all_layouts() -> Vec<Layout> {
    let mut v = Vec::new();
    for x in [4usize, 5, 6] {
        for y in [8usize, 9, 10] {
            v.push(layout(x, y));
        }
    }
    v
}

/// Generalized fill UB: both DLs (cols 3, 11) sit on fill-NEW tiles in every layout
/// here, so each doubles its letter before the ×27. Over-bag letters force a row-0
/// blank (×27 each). A true UB on the realised fill score.
fn fill_play_ub(f: &[u8]) -> u32 {
    let sum: u32 = f.iter().map(|&b| VALUES[li(b)]).sum();
    let base = 27 * (sum + VALUES[li(f[3])] + VALUES[li(f[11])]);
    let mut h = [0u8; 26];
    for &b in f {
        h[li(b)] += 1;
    }
    let mut forced = 0u32;
    for l in 0..26 {
        if h[l] as usize > BAG[l] as usize {
            forced += (h[l] as u32 - BAG[l] as u32) * 27 * VALUES[l];
        }
    }
    base.saturating_sub(forced) + 50
}

/// Finish ×9 UB (cf. 0025): word ×9 over the whole sum + both row-14 DLs optimistic
/// + bingo, minus forced (over-bag) blanks at ×9.
fn finish_play_ub(w: &[u8]) -> u32 {
    let sum: u32 = w.iter().map(|&b| VALUES[li(b)]).sum();
    let base = 9 * (sum + VALUES[li(w[3])] + VALUES[li(w[11])]);
    let mut h = [0u8; 26];
    for &b in w {
        h[li(b)] += 1;
    }
    let mut forced = 0u32;
    for l in 0..26 {
        if h[l] as usize > BAG[l] as usize {
            forced += (h[l] as u32 - BAG[l] as u32) * 9 * VALUES[l];
        }
    }
    base.saturating_sub(forced) + 50
}

fn load_by_len(path: &str, lengths: &[usize]) -> HashMap<usize, Vec<Vec<u8>>> {
    WordList::load(path, lengths)
        .expect("read CSW21")
        .by_len_bytes(lengths)
}

fn opener_pos(spine: &[u8], w7: &HashSet<Vec<u8>>) -> Option<usize> {
    (1..=7).find(|&p| w7.contains(&spine[p..p + 7].to_vec()))
}

fn quick_score(prem: &Premiums, dir: char, row: usize, col: usize, w: &[u8], reused: &[usize]) -> u32 {
    Play {
        dir,
        row,
        col,
        letters: w.to_vec(),
        reused: reused.to_vec(),
        tiles: vec![0; w.len()],
    }
    .word_score(prem, &HashSet::new())
}

/// Valid build offsets for finish `w` and descender col `c`: window `[s,s+8)` ⊆
/// [1,13] (corners new in the FINISH), includes col 7 (auto for 1..=6) and col `c`,
/// and `w[s..s+8]` is an 8-letter word.
fn build_offsets(w: &[u8], c: usize, w8set: &HashSet<Vec<u8>>) -> Vec<usize> {
    (1..=6usize)
        .filter(|&s| {
            let win = s..s + 8;
            win.contains(&c) && win.contains(&7) && w8set.contains(&w[s..s + 8].to_vec())
        })
        .collect()
}

#[derive(Clone, Copy)]
enum Slot {
    Pair(usize),   // index into layout.pairs
    Single(usize), // column
    Bottom(usize), // the row-14 descender column c
}

fn main() {
    let prem = Premiums::standard();
    let path = std::env::args().nth(1).unwrap_or_else(|| CSW21.to_string());
    let by_len = load_by_len(&path, &[2, 7, 8, 14, 15]);
    let all = std::fs::read_to_string(&path).expect("read CSW21");
    let bigrams = Bigrams::from_words(&all.lines().collect::<Vec<_>>());
    let bg = bigrams.clone();

    let w8 = &by_len[&8];
    let w7set: HashSet<Vec<u8>> = by_len[&7].iter().cloned().collect();
    let w8set: HashSet<Vec<u8>> = w8.iter().cloned().collect();
    let w14set: HashSet<Vec<u8>> = by_len[&14].iter().cloned().collect();
    let w15set: HashSet<Vec<u8>> = by_len[&15].iter().cloned().collect();
    let w2set: HashSet<Vec<u8>> = by_len[&2].iter().cloned().collect();

    // 8-letter descenders bucketed by (top, foot) = (w[0], w[7]); single tops and
    // the bottom descender share this key. single_feet[top][foot] = exists.
    let mut single_cands: Vec<Vec<Vec<u8>>> = vec![Vec::new(); 26 * 26];
    let mut single_feet: Vec<[bool; 26]> = vec![[false; 26]; 26];
    let mut bottom_by_ends: Vec<Vec<Vec<u8>>> = vec![Vec::new(); 26 * 26];
    for w in w8 {
        single_cands[li(w[0]) * 26 + li(w[7])].push(w.clone());
        single_feet[li(w[0])][li(w[7])] = true;
        bottom_by_ends[li(w[0]) * 26 + li(w[7])].push(w.clone());
    }
    let slab = Slab::new(w8, bigrams);

    // spines: 14-letter words with a centre-covering opener, ranked by value (the
    // col-0 TW ×3 dominates the spine's own play score).
    let mut spines: Vec<(Vec<u8>, usize)> = by_len[&14]
        .iter()
        .filter_map(|sp| opener_pos(sp, &w7set).map(|p| (sp.clone(), p)))
        .collect();
    spines.sort_by_key(|(sp, _)| {
        (
            std::cmp::Reverse(sp.iter().map(|&b| VALUES[li(b)] as u32).sum::<u32>()),
            sp.clone(),
        )
    });

    // fills, ranked by descending generalized fill-UB (both DLs fill-new).
    let mut fills = by_len[&15].clone();
    fills.sort_by_key(|f| (std::cmp::Reverse(fill_play_ub(f)), f.clone()));

    // finishes with at least one 8-word build window covering col 7, by ×9 UB.
    let mut finishes: Vec<Vec<u8>> = by_len[&15]
        .iter()
        .filter(|w| (1..=6usize).any(|s| w8set.contains(&w[s..s + 8].to_vec())))
        .cloned()
        .collect();
    finishes.sort_by_key(|w| (std::cmp::Reverse(finish_play_ub(w)), w.clone()));

    let layouts = all_layouts();
    eprintln!(
        "fills {}  spines(with opener) {}  finishes(with build) {}  layouts {}  top fill UB {}  top finish UB {}",
        fills.len(),
        spines.len(),
        finishes.len(),
        layouts.len(),
        fills.first().map(|f| fill_play_ub(f)).unwrap_or(0),
        finishes.first().map(|w| finish_play_ub(w)).unwrap_or(0),
    );

    // pair-feet cache, keyed by the top bigram (t0, t1): the (foot_left, foot_right)
    // pairs a 2×8 block with those tops can reach.
    let mut feet_cache: HashMap<(u8, u8), HashSet<(u8, u8)>> = HashMap::new();

    let bag: [i32; 26] = std::array::from_fn(|l| BAG[l] as i32);
    let mut attempts = 0u64;
    let mut closures = 0u64;
    // Seeded with the 0025 record (empty report = the seed, not a found game).
    let mut best: Option<(u32, String)> = Some((SEED_BEST, String::new()));

    for (f_i, f) in fills.iter().enumerate() {
        let f_ub = fill_play_ub(f);
        // Outer B&B: fills sorted by UB ⇒ once the best fill + a generous finish UB
        // + OTHER12 can't beat best, the whole sweep ends.
        if let Some((bs, _)) = &best {
            let finish_ceiling = finishes.first().map(|w| finish_play_ub(w)).unwrap_or(0);
            if f_ub + finish_ceiling + OTHER12_UB <= *bs {
                eprintln!(
                    "B&B stop at fill {}/{} ({}  UB {})",
                    f_i,
                    fills.len(),
                    String::from_utf8_lossy(f),
                    f_ub
                );
                break;
            }
        }
        if f_i % 50 == 0 {
            eprintln!(
                "fill {}/{}  {}  UB {}  attempts {}  closures {}  best {}",
                f_i,
                fills.len(),
                String::from_utf8_lossy(f),
                f_ub,
                attempts,
                closures,
                best.as_ref().map(|b| b.0).unwrap_or(0)
            );
        }

        for lay in &layouts {
            // row-0 pair-top gate (every pair the layout creates).
            if !lay.pairs.iter().all(|&(cl, cr)| bg.ok(f[cl], f[cr])) {
                continue;
            }
            // each single top column must have at least one 8-word with that top.
            if !lay.singles.iter().all(|&c| single_feet[li(f[c])] != [false; 26]) {
                continue;
            }
            // pair feet sets (cached by top bigram).
            let feet_sets: Vec<HashSet<(u8, u8)>> = lay
                .pairs
                .iter()
                .map(|&(cl, cr)| {
                    feet_cache
                        .entry((f[cl], f[cr]))
                        .or_insert_with(|| {
                            slab.blocks_for_top(f[cl], f[cr], CORNER_BUDGET)
                                .iter()
                                .map(|b| (b.foot_left, b.foot_right))
                                .collect()
                        })
                        .clone()
                })
                .collect();
            if feet_sets.iter().any(|s| s.is_empty()) {
                continue;
            }

            // fill-new committed tiles: row 0 at TW ∪ sep (the 7 fill-new columns).
            let mut fill_committed: Hist = [0u8; 26];
            for &col in TW.iter().chain(lay.sep.iter()) {
                fill_committed[li(f[col])] += 1;
            }

            let mut tried = 0usize;
            for (s, _op) in &spines {
                if tried >= MAX_SPINES {
                    break;
                }
                // spine compatibility: pair feet reachable, single feet present.
                if !lay
                    .pairs
                    .iter()
                    .zip(&feet_sets)
                    .all(|(&(cl, cr), fs)| fs.contains(&(s[cl], s[cr])))
                {
                    continue;
                }
                if !lay.singles.iter().all(|&c| single_feet[li(f[c])][li(s[c])]) {
                    continue;
                }
                // base committed = fill-new + spine (finish/build added per attempt).
                let mut base_committed = fill_committed;
                for &b in s.iter() {
                    base_committed[li(b)] += 1;
                }
                let base_deficit: i32 =
                    (0..26).map(|l| (base_committed[l] as i32 - bag[l]).max(0)).sum();
                if base_deficit > BLANKS {
                    continue;
                }
                tried += 1;

                // Precompute the pool-INDEPENDENT closure candidates ONCE per spine:
                // the 2×8 pair blocks (the expensive `blocks_for_corners` DFS) and the
                // single-descender buckets. The finish loop only re-filters these by
                // the leftover pool and re-solves — it never re-enumerates a block.
                let mut pair_prep: Vec<Vec<PrepCand>> = Vec::with_capacity(lay.pairs.len());
                let mut ok = true;
                for &(cl, cr) in &lay.pairs {
                    let mut cs: Vec<PrepCand> = Vec::new();
                    for b in slab.blocks_for_corners(f[cl], f[cr], s[cl], s[cr], CORNER_BUDGET) {
                        let free = add(&hist_excl(&b.left, 7), &hist_excl(&b.right, 7));
                        let sc = quick_score(&prem, 'V', 0, cl, &b.left, &[7])
                            + quick_score(&prem, 'V', 0, cr, &b.right, &[7]);
                        let mut word = b.left.clone();
                        word.extend_from_slice(&b.right);
                        cs.push((sc, word, free));
                    }
                    if cs.is_empty() {
                        ok = false;
                        break;
                    }
                    pair_prep.push(cs);
                }
                if !ok {
                    continue;
                }
                let mut single_prep: Vec<(usize, Vec<PrepCand>)> =
                    Vec::with_capacity(lay.singles.len());
                for &col in &lay.singles {
                    let bucket = &single_cands[li(f[col]) * 26 + li(s[col])];
                    let cs: Vec<PrepCand> = bucket
                        .iter()
                        .map(|word| {
                            (quick_score(&prem, 'V', 0, col, word, &[7]), word.clone(), hist_excl(word, 7))
                        })
                        .collect();
                    if cs.is_empty() {
                        ok = false;
                        break;
                    }
                    single_prep.push((col, cs));
                }
                if !ok {
                    continue;
                }

                for (fin_i, w) in finishes.iter().enumerate() {
                    if fin_i >= MAX_FINISHES {
                        break;
                    }
                    // inner B&B: finishes sorted by ×9 UB.
                    if let Some((bs, _)) = &best {
                        if finish_play_ub(w) + f_ub + OTHER12_UB <= *bs {
                            break;
                        }
                    }
                    for &c in &lay.sep {
                        for s_off in build_offsets(w, c, &w8set) {
                            let mut committed = base_committed;
                            let win = s_off..s_off + 8;
                            for col in 0..15 {
                                if !win.contains(&col) {
                                    committed[li(w[col])] += 1; // finish-new (outside build)
                                }
                            }
                            for col in win.clone() {
                                if col != c {
                                    committed[li(w[col])] += 1; // build-new (window minus seed)
                                }
                            }
                            let deficit: i32 =
                                (0..26).map(|l| (committed[l] as i32 - bag[l]).max(0)).sum();
                            if deficit > BLANKS {
                                continue;
                            }
                            let blanks_left = BLANKS - deficit;
                            let pool: [i32; 26] =
                                std::array::from_fn(|l| (bag[l] - committed[l] as i32).max(0));

                            attempts += 1;
                            if let Some(b) = close_from_prep(
                                &prem,
                                f,
                                s,
                                w,
                                c,
                                s_off,
                                lay,
                                &pair_prep,
                                &single_prep,
                                &pool,
                                blanks_left,
                                &bottom_by_ends,
                            ) {
                                let in_dict = |word: &[u8]| -> bool {
                                    match word.len() {
                                        2 => w2set.contains(word),
                                        8 => w8set.contains(word),
                                        14 => w14set.contains(word),
                                        15 => w15set.contains(word),
                                        _ => false,
                                    }
                                };
                                if !b.invalid_runs(&in_dict).is_empty() {
                                    continue;
                                }
                                closures += 1;
                                let op = opener_pos(s, &w7set).unwrap();
                                let (total, report) =
                                    score_and_report(&b, f, s, w, op, c, s_off, lay);
                                if best.as_ref().map_or(true, |(bs, _)| total > *bs) {
                                    eprintln!(
                                        "  best {} (fill {} {}  sep {:?}  finish {}  c={} s={})",
                                        total,
                                        String::from_utf8_lossy(f),
                                        f_ub,
                                        lay.sep,
                                        String::from_utf8_lossy(w),
                                        c,
                                        s_off
                                    );
                                    best = Some((total, report));
                                }
                            }
                        }
                    }
                }
            }
        }
    }

    eprintln!("swept: {} closure attempts, {} closures", attempts, closures);
    match best {
        Some((_, report)) if report.is_empty() => {
            println!("NO layout-freed ×27+×9 perfect game beats the 0025 record (2660)");
        }
        Some((total, report)) => {
            println!("{}", report);
            println!(
                "\n=== BEST layout-freed ×27+×9 perfect game found: {} (0025 baseline 2660) ===",
                total
            );
        }
        None => unreachable!(),
    }
}

/// Build the closure slots from the per-spine prepared candidate lists (filtered
/// here by the leftover pool), run the multiset exact cover, and on success return
/// the realised board. The expensive block enumeration was done once per spine; this
/// only re-filters by pool and re-solves.
#[allow(clippy::too_many_arguments)]
fn close_from_prep(
    prem: &Premiums,
    f: &[u8],
    s: &[u8],
    w: &[u8],
    c: usize,
    s_off: usize,
    lay: &Layout,
    pair_prep: &[Vec<PrepCand>],
    single_prep: &[(usize, Vec<PrepCand>)],
    pool: &[i32; 26],
    blanks_left: i32,
    bottom_by_ends: &[Vec<Vec<u8>>],
) -> Option<Board> {
    let mut meta: Vec<Slot> = Vec::new();
    let mut lists: Vec<Vec<Cand>> = Vec::new();
    let by_score_desc = |cands: &mut Vec<(u32, Cand)>| {
        cands.sort_by(|a, b| b.0.cmp(&a.0).then_with(|| a.1.word.cmp(&b.1.word)));
    };

    for (pi, prep) in pair_prep.iter().enumerate() {
        let mut cs: Vec<(u32, Cand)> = prep
            .iter()
            .filter(|(_, _, free)| fits(free, pool, blanks_left))
            .map(|(sc, word, free)| (*sc, Cand { word: word.clone(), free: *free }))
            .collect();
        if cs.is_empty() {
            return None;
        }
        by_score_desc(&mut cs);
        meta.push(Slot::Pair(pi));
        lists.push(cs.into_iter().map(|(_, c)| c).collect());
    }
    for (col, prep) in single_prep {
        let mut cs: Vec<(u32, Cand)> = prep
            .iter()
            .filter(|(_, _, free)| fits(free, pool, blanks_left))
            .map(|(sc, word, free)| (*sc, Cand { word: word.clone(), free: *free }))
            .collect();
        if cs.is_empty() {
            return None;
        }
        by_score_desc(&mut cs);
        meta.push(Slot::Single(*col));
        lists.push(cs.into_iter().map(|(_, c)| c).collect());
    }
    // bottom row-14 descender: pos0 = spine foot s[c], pos7 = finish[c] seed (14,c).
    {
        let bucket = &bottom_by_ends[li(s[c]) * 26 + li(w[c])];
        let mut cs: Vec<(u32, Cand)> = Vec::new();
        for word in bucket {
            let free = hist_excl(word, 0);
            if fits(&free, pool, blanks_left) {
                let sc = quick_score(prem, 'V', 7, c, word, &[0]);
                cs.push((sc, Cand { word: word.clone(), free }));
            }
        }
        if cs.is_empty() {
            return None;
        }
        by_score_desc(&mut cs);
        meta.push(Slot::Bottom(c));
        lists.push(cs.into_iter().map(|(_, c)| c).collect());
    }

    let mut order: Vec<usize> = (0..lists.len()).collect();
    order.sort_by_key(|&i| lists[i].len());
    let ordered: Vec<&[Cand]> = order.iter().map(|&i| lists[i].as_slice()).collect();
    let words_ord = solve_budget(*pool, blanks_left, &ordered, SOLVE_BUDGET)?;
    let mut chosen: Vec<Vec<u8>> = vec![Vec::new(); lists.len()];
    for (oi, &si) in order.iter().enumerate() {
        chosen[si] = words_ord[oi].clone();
    }

    let mut board = Board::standard();
    board.lay('H', 0, 0, f).ok()?;
    board.lay('H', 7, 0, &s[..SPINE_LEN]).ok()?;
    for (slot, word) in meta.iter().zip(chosen.iter()) {
        match *slot {
            Slot::Pair(pi) => {
                let (cl, cr) = lay.pairs[pi];
                board.lay('V', 0, cl, &word[0..8]).ok()?;
                board.lay('V', 0, cr, &word[8..16]).ok()?;
            }
            Slot::Single(col) => {
                board.lay('V', 0, col, word).ok()?;
            }
            Slot::Bottom(col) => {
                board.lay('V', 7, col, word).ok()?;
            }
        }
    }
    board.lay('H', 14, s_off, &w[s_off..s_off + 8]).ok()?;
    board.lay('H', 14, 0, w).ok()?;
    if board.tiles().len() != 98 {
        return None;
    }
    Some(board)
}

fn score_aware_blanks(board: &Board, words: &[Play]) -> HashSet<TileId> {
    let prem = board.premiums();
    let nb = HashSet::new();
    let mut loss: HashMap<TileId, u32> = HashMap::new();
    for word in words {
        let base = word.word_score(prem, &nb);
        for &t in &word.tiles {
            let one: HashSet<TileId> = [t].into_iter().collect();
            let drop = base - word.word_score(prem, &one);
            *loss.entry(t).or_insert(0) += drop;
        }
    }
    let tiles = board.tiles();
    place_blanks(&tiles, BLANKS as u32, &|id| *loss.get(&id).unwrap_or(&0))
        .expect("closure already guarantees <=2 blanks")
}

fn word_at(board: &Board, dir: char, row: usize, col: usize, len: usize, reused: Vec<usize>) -> Play {
    let mut letters = Vec::with_capacity(len);
    let mut tiles = Vec::with_capacity(len);
    for i in 0..len {
        let (r, c) = if dir == 'H' { (row, col + i) } else { (row + i, col) };
        letters.push(board.letter_at(r, c).unwrap());
        tiles.push(board.id_at(r, c).unwrap());
    }
    Play { dir, row, col, letters, reused, tiles }
}

/// Every scoreable word on the realised board, in turn order: opener, spine ext,
/// the 8 top descenders (singles plain; each pair = left plain + right with its
/// rows-0..=6 incidentals), the ×27 fill, then the row-14 edge (P12 bottom
/// descender, P13 ×3 build, P14 ×9 finish). Always 14 turns (2·npairs + nsingles =
/// 8 descender turns).
fn all_words(board: &Board, op: usize, c: usize, s_off: usize, lay: &Layout) -> Vec<(String, Vec<Play>)> {
    let mut out: Vec<(String, Vec<Play>)> = Vec::new();
    out.push(("P1  opener".into(), vec![word_at(board, 'H', 7, op, 7, vec![])]));
    out.push((
        "P2  spine ext".into(),
        vec![word_at(board, 'H', 7, 0, SPINE_LEN, (op..op + 7).collect())],
    ));

    let mut pn = 3;
    for &col in &lay.singles {
        out.push((
            format!("P{:<2} desc col {:<2}", pn, col),
            vec![word_at(board, 'V', 0, col, 8, vec![7])],
        ));
        pn += 1;
    }
    for &(cl, cr) in &lay.pairs {
        out.push((
            format!("P{:<2} desc col {:<2}", pn, cl),
            vec![word_at(board, 'V', 0, cl, 8, vec![7])],
        ));
        pn += 1;
        let mut words = vec![word_at(board, 'V', 0, cr, 8, vec![7])];
        for r in 0..=6 {
            words.push(word_at(board, 'H', r, cl, 2, vec![0]));
        }
        out.push((format!("P{:<2} desc col {:<2} (+incidentals)", pn, cr), words));
        pn += 1;
    }

    out.push(("P11 ×27 FILL".into(), vec![word_at(board, 'H', 0, 0, 15, lay.desc.clone())]));
    out.push((
        format!("P12 bottom desc col {}", c),
        vec![word_at(board, 'V', 7, c, 8, vec![0])],
    ));
    out.push((
        format!("P13 ×3 build  cols {}..{}", s_off, s_off + 7),
        vec![word_at(board, 'H', 14, s_off, 8, vec![c - s_off])],
    ));
    out.push((
        "P14 ×9 FINISH".into(),
        vec![word_at(board, 'H', 14, 0, 15, (s_off..s_off + 8).collect())],
    ));
    out
}

#[allow(clippy::too_many_arguments)]
fn score_and_report(
    board: &Board,
    f: &[u8],
    s: &[u8],
    w: &[u8],
    op: usize,
    c: usize,
    s_off: usize,
    lay: &Layout,
) -> (u32, String) {
    let prem = board.premiums();
    let turns = all_words(board, op, c, s_off, lay);
    let flat: Vec<Play> = turns.iter().flat_map(|(_, ws)| ws.iter().cloned()).collect();
    let blanked = score_aware_blanks(board, &flat);

    let sw = |b: &[u8]| String::from_utf8_lossy(b).into_owned();
    let mut total = 0u32;
    let mut lines: Vec<(String, u32)> = Vec::new();
    for (label, words) in &turns {
        let v: u32 = words.iter().map(|word| word.word_score(prem, &blanked)).sum::<u32>() + 50;
        total += v;
        lines.push((label.clone(), v));
    }

    let mut r = String::new();
    let blanks: usize = blanked.len();
    r.push_str(&format!(
        "\n=== layout-freed ×27+×9 PERFECT GAME — 14 plays, 98 tiles, {} blank(s) ===\n",
        blanks
    ));
    r.push_str(&format!("LAYOUT seps {:?}  pairs {:?}  singles {:?}\n", lay.sep, lay.pairs, lay.singles));
    r.push_str(&format!("FILL   row 0  : {}  ×27 (TWs {:?}, DLs cols 3,11 fill-new)\n", sw(f), TW));
    r.push_str(&format!(
        "SPINE  row 7  : {}  opener {} (pos {}..={})\n",
        sw(s),
        sw(&s[op..op + 7]),
        op,
        op + 6
    ));
    r.push_str(&format!(
        "FINISH row 14 : {}  ×9   build {} (cols {}..{}) desc col {}\n",
        sw(w),
        sw(&w[s_off..s_off + 8]),
        s_off,
        s_off + 7,
        c
    ));
    r.push_str("\n### Board\n```\n");
    r.push_str(&board.render(&blanked));
    r.push_str("```\n");
    r.push_str("\n### Score (premiums on new tiles; +50/bingo; score-aware blanks)\n");
    for (l, v) in &lines {
        r.push_str(&format!("  {:<32} = {}\n", l, v));
    }
    r.push_str(&format!("  {:<32} = {}\n", "14-PLAY PERFECT-GAME TOTAL", total));
    (total, r)
}
