//! Spike: CLOSE the ×27-edge prefix into a full 14-play PERFECT GAME — the hard
//! part research/0022 deferred. The 11-play prefix and the 3 bottom descenders
//! draw from ONE 100-tile bag (98 letters + 2 blanks); a perfect game places 98
//! of them, leaving only 2 tiles + 2 blanks of slack across the whole game. So
//! closure is not "fill the bottom rows" — it is "anagram the entire bag into 14
//! pinned/crossing words at once". First-match feasibility, holding the ADR-0007
//! layout fixed (2 pairs + 4 singles + 3 bottom descenders in separator cols).
//!
//! v1 (research/0022) chose the prefix bag-BLIND and overdrew the bag by 14 tiles
//! while stranding every scarce letter (J/Q/X/Z/K). This search is bag-AWARE end
//! to end: it sweeps (FILL, SPINE) pairs *scarce-letter-first* (planting the hard
//! singletons in the two big free levers), and for each runs a multiset exact
//! cover (`fill_closure::solve_budget`) over the full bag with ≤2 blanks.
//!
//! The 14 word-slots and their bag consumption (new tiles only; reused = 0):
//!   SPINE       14  | committed directly
//!   FILL         7  | committed directly (cols 0,7,14 + separators; tops reused)
//!   2 PAIRS    2×14  } the 9 solver slots — exact-cover the 77-tile leftover
//!   4 SINGLES  4×7   }  (a pair is one "super-slot": pick the block = pick L & R,
//!   3 BOTTOM   3×7   }   so the solver keeps its slot-independence)
//!   total       98  ⇒ exactly the bag minus 2.
//!
//! Reuses `x27.rs` (Slab::blocks_for_corners, inverted validator), `fill_closure`,
//! `words.rs`, `premium.rs`. Run:  cargo run --release --bin spike_x27_close [path]

use scrabble_support::fill::word_score;
use scrabble_support::fill_closure::{solve_budget, Cand};
use scrabble_support::premium::Premiums;
use scrabble_support::topology::{Overlap, Word};
use scrabble_support::words::{li, BAG};
use scrabble_support::x27::{invalid_runs, Bigrams, Slab};
use std::collections::{HashMap, HashSet};

const CSW21: &str = "/Users/mtirard/Developer/scrabble/CSW21.txt";
const DESC: [usize; 8] = [1, 2, 4, 6, 8, 9, 11, 13];
const PAIRS: [(usize, usize); 2] = [(1, 2), (8, 9)];
const SINGLES: [usize; 4] = [4, 6, 11, 13];
const SEP: [usize; 4] = [3, 5, 10, 12];
const TW: [usize; 3] = [0, 7, 14];
const SPINE_LEN: usize = 14;
const SCARCE: [u8; 5] = [b'J', b'Q', b'X', b'Z', b'K'];
const BLANKS: i32 = 2;

// search bounds (tunable). Scarce-first ordering aims to find a close early.
const CORNER_BUDGET: u64 = 400_000; // DFS nodes per pair block-enumeration
const SOLVE_BUDGET: u64 = 1_500_000; // multiset exact-cover examinations / attempt
const MAX_SPINES_PER_FILL: usize = 60; // compatible spines tried per fill (scarce-first)

type Hist = [u8; 26];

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
/// `free` fits `pool` within `blanks` (the per-candidate prefilter).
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
fn scarce_score(w: &[u8]) -> usize {
    w.iter().filter(|b| SCARCE.contains(b)).count()
}

fn load_by_len(path: &str, lengths: &[usize]) -> HashMap<usize, Vec<Vec<u8>>> {
    let text = std::fs::read_to_string(path).expect("read CSW21");
    let want: HashSet<usize> = lengths.iter().copied().collect();
    let mut by_len: HashMap<usize, Vec<Vec<u8>>> = Default::default();
    for line in text.lines() {
        let w = line.trim();
        if w.is_empty() || !want.contains(&w.len()) || !w.bytes().all(|b| b.is_ascii_uppercase()) {
            continue;
        }
        by_len.entry(w.len()).or_default().push(w.bytes().collect());
    }
    by_len
}

fn opener_pos(spine: &[u8], w7: &HashSet<Vec<u8>>) -> Option<usize> {
    (1..=7).find(|&p| w7.contains(&spine[p..p + 7].to_vec()))
}

/// What kind of slot a solver candidate came from, so the winning words can be
/// decoded back onto the board.
#[derive(Clone, Copy)]
enum Slot {
    Pair(usize),  // index into PAIRS; candidate word is L(8) ++ R(8)
    Single(usize),// descender column; candidate word is the 8-letter word
    Bottom(usize),// separator column; 8-letter word, foot (pos 0) reused
}

fn main() {
    let path = std::env::args().nth(1).unwrap_or_else(|| CSW21.to_string());
    let by_len = load_by_len(&path, &[2, 7, 8, 14, 15]);
    let all = std::fs::read_to_string(&path).expect("read CSW21");
    let bigrams = Bigrams::from_words(&all.lines().collect::<Vec<_>>());

    let w8 = &by_len[&8];
    let w7set: HashSet<Vec<u8>> = by_len[&7].iter().cloned().collect();
    let w8set: HashSet<Vec<u8>> = w8.iter().cloned().collect();
    let w14set: HashSet<Vec<u8>> = by_len[&14].iter().cloned().collect();
    let w15set: HashSet<Vec<u8>> = by_len[&15].iter().cloned().collect();
    let w2set: HashSet<Vec<u8>> = by_len[&2].iter().cloned().collect();

    // 8-letter words bucketed for the single (first,last) and bottom (first) slots.
    let mut single_cands: Vec<Vec<Vec<u8>>> = vec![Vec::new(); 26 * 26];
    let mut bottom_by_first: Vec<Vec<Vec<u8>>> = vec![Vec::new(); 26];
    let mut single_feet: Vec<[bool; 26]> = vec![[false; 26]; 26];
    for w in w8 {
        single_cands[li(w[0]) * 26 + li(w[7])].push(w.clone());
        single_feet[li(w[0])][li(w[7])] = true;
        bottom_by_first[li(w[0])].push(w.clone());
    }
    let slab = Slab::new(w8, bigrams);

    // spines carrying a centre-covering opener infix, scarce-first.
    let mut spines: Vec<(Vec<u8>, usize)> = by_len[&14]
        .iter()
        .filter_map(|s| opener_pos(s, &w7set).map(|p| (s.clone(), p)))
        .collect();
    spines.sort_by_key(|(s, _)| std::cmp::Reverse(scarce_score(s)));

    // fills, scarce-first.
    let mut fills = by_len[&15].clone();
    fills.sort_by_key(|f| std::cmp::Reverse(scarce_score(f)));
    eprintln!("fills {}  spines(with opener) {}", fills.len(), spines.len());

    // pair foot-bigram reachability + per-foot-bigram blocks are needed twice
    // (compatibility test, then candidate generation); memoise foot sets by top.
    let mut pair_feet: HashMap<(u8, u8), [[bool; 26]; 26]> = HashMap::new();
    let mut feet_for = |t0: u8, t1: u8, slab: &Slab| -> [[bool; 26]; 26] {
        *pair_feet.entry((t0, t1)).or_insert_with(|| {
            let mut m = [[false; 26]; 26];
            for b in slab.blocks_for_top(t0, t1, CORNER_BUDGET) {
                m[li(b.foot_left)][li(b.foot_right)] = true;
            }
            m
        })
    };

    let bag: [i32; 26] = std::array::from_fn(|l| BAG[l] as i32);
    let mut attempts = 0u64;
    let mut fills_done = 0u64;

    for f in &fills {
        fills_done += 1;
        if fills_done % 200 == 0 {
            eprintln!("  fills {}/{}  attempts {}", fills_done, fills.len(), attempts);
        }
        // every single descender column must admit some foot.
        if SINGLES.iter().any(|&c| single_feet[li(f[c])] == [false; 26]) {
            continue;
        }
        let feet0 = feet_for(f[PAIRS[0].0], f[PAIRS[0].1], &slab);
        let feet1 = feet_for(f[PAIRS[1].0], f[PAIRS[1].1], &slab);
        if feet0 == [[false; 26]; 26] || feet1 == [[false; 26]; 26] {
            continue;
        }
        let f_committed: Hist = {
            let mut h = [0u8; 26];
            for &c in TW.iter().chain(SEP.iter()) {
                h[li(f[c])] += 1; // FILL's 7 new tiles
            }
            h
        };

        // compatible spines, scarce-first (already globally sorted).
        let mut tried = 0usize;
        for (s, op) in &spines {
            if tried >= MAX_SPINES_PER_FILL {
                break;
            }
            // descender-compatible?
            if SINGLES.iter().any(|&c| !single_feet[li(f[c])][li(s[c])]) {
                continue;
            }
            if !feet0[li(s[PAIRS[0].0])][li(s[PAIRS[0].1])] {
                continue;
            }
            if !feet1[li(s[PAIRS[1].0])][li(s[PAIRS[1].1])] {
                continue;
            }
            // bag pre-screen on the 21 directly-committed tiles (spine + fill new).
            let mut committed = f_committed;
            for &b in s.iter() {
                committed[li(b)] += 1;
            }
            let deficit: i32 = (0..26).map(|l| (committed[l] as i32 - bag[l]).max(0)).sum();
            if deficit > BLANKS {
                continue;
            }
            tried += 1;
            let blanks_left = BLANKS - deficit;
            let pool: [i32; 26] = std::array::from_fn(|l| (bag[l] - committed[l] as i32).max(0));

            // try each separator subset (drop one of the four).
            for drop in 0..SEP.len() {
                let seps: Vec<usize> = SEP.iter().copied().filter(|&c| c != SEP[drop]).collect();
                attempts += 1;
                if let Some((grid, top, bots)) =
                    try_close(f, s, &seps, &pool, blanks_left, &slab, &single_cands, &bottom_by_first)
                {
                    let in_dict = |word: &[u8]| -> bool {
                        match word.len() {
                            2 => w2set.contains(word),
                            8 => w8set.contains(word),
                            14 => w14set.contains(word),
                            15 => w15set.contains(word),
                            _ => false,
                        }
                    };
                    let bad = invalid_runs(&grid, &in_dict);
                    if bad.is_empty() {
                        report(&grid, f, s, *op, &seps, &top, &bots);
                        return;
                    } else {
                        eprintln!("  assembled but {} bad run(s) — rejecting", bad.len());
                    }
                }
            }
        }
    }
    println!(
        "NO closing perfect game found ({} (fill,spine,subset) closure attempts swept)",
        attempts
    );
}

/// Build the 9 solver slots for a fixed (fill, spine, separator subset), run the
/// multiset exact cover, and on success return the realised board plus the chosen
/// top/bottom descender words for re-validation.
#[allow(clippy::too_many_arguments)]
fn try_close(
    f: &[u8],
    s: &[u8],
    seps: &[usize],
    pool: &[i32; 26],
    blanks_left: i32,
    slab: &Slab,
    single_cands: &[Vec<Vec<u8>>],
    bottom_by_first: &[Vec<Vec<u8>>],
) -> Option<([[u8; 15]; 15], Vec<(usize, Vec<u8>)>, Vec<(usize, Vec<u8>)>)> {
    let mut meta: Vec<Slot> = Vec::new();
    let mut lists: Vec<Vec<Cand>> = Vec::new();

    // 2 pair super-slots: each candidate is a full block (L ++ R), free = the 14
    // new tiles (both columns minus their reused feet).
    for (pi, &(cl, cr)) in PAIRS.iter().enumerate() {
        let blocks = slab.blocks_for_corners(f[cl], f[cr], s[cl], s[cr], CORNER_BUDGET);
        let mut cs = Vec::new();
        for b in blocks {
            let free = add(&hist_excl(&b.left, 7), &hist_excl(&b.right, 7));
            if fits(&free, pool, blanks_left) {
                let mut word = b.left.clone();
                word.extend_from_slice(&b.right);
                cs.push(Cand { word, free });
            }
        }
        if cs.is_empty() {
            return None;
        }
        cs.sort_by(|a, b| a.word.cmp(&b.word)); // determinism: blocks_for_corners
        meta.push(Slot::Pair(pi)); //                bucketing is HashMap-ordered
        lists.push(cs);
    }
    // 4 single slots: 8-letter words with [0]=fill top, [7]=spine foot; free = 7.
    for &c in &SINGLES {
        let bucket = &single_cands[li(f[c]) * 26 + li(s[c])];
        let mut cs = Vec::new();
        for w in bucket {
            let free = hist_excl(w, 7);
            if fits(&free, pool, blanks_left) {
                cs.push(Cand { word: w.clone(), free });
            }
        }
        if cs.is_empty() {
            return None;
        }
        meta.push(Slot::Single(c));
        lists.push(cs);
    }
    // 3 bottom slots: 8-letter words with [0]=spine foot (reused); free = 7.
    for &c in seps {
        let bucket = &bottom_by_first[li(s[c])];
        let mut cs = Vec::new();
        for w in bucket {
            let free = hist_excl(w, 0);
            if fits(&free, pool, blanks_left) {
                cs.push(Cand { word: w.clone(), free });
            }
        }
        if cs.is_empty() {
            return None;
        }
        meta.push(Slot::Bottom(c));
        lists.push(cs);
    }

    // fail-first slot ordering, then map the solution back to slot order.
    let mut order: Vec<usize> = (0..lists.len()).collect();
    order.sort_by_key(|&i| lists[i].len());
    let ordered: Vec<&[Cand]> = order.iter().map(|&i| lists[i].as_slice()).collect();
    let words_ord = solve_budget(*pool, blanks_left, &ordered, SOLVE_BUDGET)?;
    let mut chosen: Vec<Vec<u8>> = vec![Vec::new(); lists.len()];
    for (oi, &si) in order.iter().enumerate() {
        chosen[si] = words_ord[oi].clone();
    }

    // assemble the board.
    let mut grid = [[0u8; 15]; 15];
    for (c, &b) in f.iter().enumerate() {
        grid[0][c] = b;
    }
    for c in 0..SPINE_LEN {
        grid[7][c] = s[c];
    }
    let mut top: Vec<(usize, Vec<u8>)> = Vec::new();
    let mut bots: Vec<(usize, Vec<u8>)> = Vec::new();
    for (slot, word) in meta.iter().zip(chosen.iter()) {
        match *slot {
            Slot::Pair(pi) => {
                let (cl, cr) = PAIRS[pi];
                let (l, r) = (&word[0..8], &word[8..16]);
                for (rr, &b) in l.iter().enumerate() {
                    grid[rr][cl] = b;
                }
                for (rr, &b) in r.iter().enumerate() {
                    grid[rr][cr] = b;
                }
                top.push((cl, l.to_vec()));
                top.push((cr, r.to_vec()));
            }
            Slot::Single(c) => {
                for (rr, &b) in word.iter().enumerate() {
                    grid[rr][c] = b;
                }
                top.push((c, word.clone()));
            }
            Slot::Bottom(c) => {
                for (i, &b) in word.iter().enumerate() {
                    grid[7 + i][c] = b; // pos0 = (7,c) spine foot, reused
                }
                bots.push((c, word.clone()));
            }
        }
    }
    // Defence-in-depth: recompute the realised board's true blank count directly
    // from the assembled grid and never accept a board needing >BLANKS. (The
    // multiset solver already guarantees this; the guard is a cheap backstop that
    // runs only on a solve success.)
    let mut h = [0i32; 26];
    for r in 0..15 {
        for c in 0..15 {
            if grid[r][c] != 0 {
                h[li(grid[r][c])] += 1;
            }
        }
    }
    let realb: i32 = (0..26).map(|l| (h[l] - BAG[l] as i32).max(0)).sum();
    if realb > BLANKS {
        return None;
    }
    Some((grid, top, bots))
}

#[allow(clippy::too_many_arguments)]
fn report(
    grid: &[[u8; 15]; 15],
    f: &[u8],
    s: &[u8],
    op: usize,
    seps: &[usize],
    top: &[(usize, Vec<u8>)],
    bots: &[(usize, Vec<u8>)],
) {
    let sw = |w: &[u8]| String::from_utf8_lossy(w).into_owned();
    let placed = grid.iter().flatten().filter(|&&x| x != 0).count();
    assert_eq!(placed, 98, "perfect game places 98 tiles");

    // blanks: distinct placed tiles vs bag.
    let mut hist = [0i32; 26];
    for r in 0..15 {
        for c in 0..15 {
            if grid[r][c] != 0 {
                hist[li(grid[r][c])] += 1;
            }
        }
    }
    let blanks: i32 = (0..26).map(|l| (hist[l] - BAG[l] as i32).max(0)).sum();
    assert!(blanks <= BLANKS, "≤2 blanks (got {})", blanks);

    println!("\n=== ×27-edge PERFECT GAME — 14 plays, 98 tiles, {} blank(s) ===", blanks);
    println!("FILL  row 0  : {}  ×27 (TWs {:?} all new)", sw(f), TW);
    println!("SPINE row 7  : {}  opener {} (pos {}..={})", sw(s), sw(&s[op..op + 7]), op, op + 6);
    println!("\ntop descenders (rows 0..7):");
    let mut t = top.to_vec();
    t.sort_by_key(|(c, _)| *c);
    for (c, w) in &t {
        println!("  col {:>2}  {}", c, sw(w));
    }
    println!("bottom descenders (rows 7..14, separator cols {:?}):", seps);
    for (c, w) in bots {
        println!("  col {:>2}  {}", c, sw(w));
    }

    println!("\n### Board\n```");
    print!("   ");
    for c in 0..15 {
        print!("{:>3}", c);
    }
    println!();
    for r in 0..15 {
        print!("{:>2} ", r);
        for c in 0..15 {
            if grid[r][c] == 0 {
                print!("  .");
            } else {
                print!("  {}", grid[r][c] as char);
            }
        }
        println!();
    }
    println!("```");

    score(grid, f, s, op, bots);
}

/// Indicative engine score of all 14 plays (premiums on new tiles only; +50 per
/// bingo; each pair's second-laid descender carries its rows-1..=6 incidentals;
/// the FILL reuses the 8 tops). Bag honoured ⇒ blanks score 0 where used.
fn score(grid: &[[u8; 15]; 15], f: &[u8], s: &[u8], op: usize, bots: &[(usize, Vec<u8>)]) {
    let prem = Premiums::standard();
    // mark blank tiles: any letter placed beyond its bag count (greedy, first seen).
    let mut budget = [0i32; 26];
    for l in 0..26 {
        budget[l] = BAG[l] as i32;
    }
    let mut blank = [[false; 15]; 15];
    for r in 0..15 {
        for c in 0..15 {
            let b = grid[r][c];
            if b != 0 {
                if budget[li(b)] > 0 {
                    budget[li(b)] -= 1;
                } else {
                    blank[r][c] = true;
                }
            }
        }
    }
    let sc = |dir: char, row: usize, col: usize, letters: &[u8], reused: &[usize], blanks: &[usize]| -> u32 {
        let overlaps = reused.iter().map(|&p| Overlap { index: p + 1, cross_turn: 0, cross_index: 0 }).collect();
        let w = Word { direction: dir, row, col, length: letters.len(), overlaps };
        word_score(&prem, &w, std::str::from_utf8(letters).unwrap(), blanks)
    };
    let blanks_at = |cells: &[(usize, usize)]| -> Vec<usize> {
        cells.iter().enumerate().filter(|(_, &(r, c))| blank[r][c]).map(|(i, _)| i).collect()
    };

    let mut total = 0u32;
    let mut lines: Vec<(String, u32)> = Vec::new();

    // opener + spine extension
    let op_cells: Vec<(usize, usize)> = (op..op + 7).map(|c| (7, c)).collect();
    let v = sc('H', 7, op, &s[op..op + 7], &[], &blanks_at(&op_cells)) + 50;
    lines.push(("P1  opener".into(), v));
    total += v;
    let ext_cells: Vec<(usize, usize)> = (0..14).map(|c| (7, c)).collect();
    let ext_reused: Vec<usize> = (op..op + 7).collect();
    let v = sc('H', 7, 0, s, &ext_reused, &blanks_at(&ext_cells)) + 50;
    lines.push(("P2  spine ext".into(), v));
    total += v;

    // top descenders: singles, then each pair L,R; pair RIGHTs carry incidentals.
    let pair_right: HashMap<usize, usize> = PAIRS.iter().map(|&(l, r)| (r, l)).collect();
    let mut pn = 3;
    let order: Vec<usize> = SINGLES.iter().chain([1usize, 2, 8, 9].iter()).copied().collect();
    for &c in &order {
        let w: Vec<u8> = (0..8).map(|r| grid[r][c]).collect();
        let cells: Vec<(usize, usize)> = (0..8).map(|r| (r, c)).collect();
        let mut v = sc('V', 0, c, &w, &[7], &blanks_at(&cells)) + 50;
        let mut note = String::new();
        if let Some(&lc) = pair_right.get(&c) {
            let mut inc = 0u32;
            for r in 0..=6 {
                inc += sc('H', r, lc, &[grid[r][lc], grid[r][c]], &[0], &blanks_at(&[(r, lc), (r, c)]));
            }
            v += inc;
            note = format!("  (+{} incidentals)", inc);
        }
        lines.push((format!("P{:<2} desc col {:<2}{}", pn, c, note), v));
        total += v;
        pn += 1;
    }

    // ×27 FILL (reuses the 8 tops).
    let fill_cells: Vec<(usize, usize)> = (0..15).map(|c| (0, c)).collect();
    let v = sc('H', 0, 0, f, &DESC, &blanks_at(&fill_cells)) + 50;
    lines.push(("P11 ×27 FILL".into(), v));
    total += v;
    pn = 12; // bottom descenders are plays 12, 13, 14

    // 3 bottom descenders (rows 7..14, foot at pos 0 reused).
    for (c, w) in bots {
        let cells: Vec<(usize, usize)> = (0..8).map(|i| (7 + i, *c)).collect();
        let v = sc('V', 7, *c, w, &[0], &blanks_at(&cells)) + 50;
        lines.push((format!("P{:<2} bottom col {:<2}", pn, c), v));
        total += v;
        pn += 1;
    }

    println!("\n### Score (premiums on new tiles; +50/bingo; incidentals on pair RIGHTs)");
    for (l, v) in &lines {
        println!("  {:<30} = {}", l, v);
    }
    println!("  {:<30} = {}", "14-PLAY PERFECT-GAME TOTAL", total);
}
