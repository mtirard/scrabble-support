//! Spike: give the ×27-edge perfect game a scoring **row-14 ×9 bottom edge**
//! (docs/research/0025). 0024 left the three "free" bottom plays (P12–P14) as 3
//! independent isolated vertical descenders scoring only ~230 total. This binary
//! restructures them into a row-14 ×9 edge that captures all three bottom TWs,
//! exactly the four-×9 "H" family's bottom-row pattern (`spike_perfect`'s
//! "row14 build" + "row14 ×9"):
//!
//!   * P12 — ONE vertical descender at a separator col `c`, rows 7→14: pos 0 is the
//!     reused spine foot `(7,c)`, pos 7 SEEDS the interior cell `(14,c)`. 7 new
//!     tiles, 6 of them free (pos 1..6); pos 7 is pinned to `finish[c]`.
//!   * P13 — the 8-letter horizontal BUILD `finish[s..s+8]` laid on row 14 at cols
//!     `[s,s+8)` with `1<=s<=6` (window inside [1,13]: excludes the corners but
//!     always includes col 7), reusing exactly `(14,c)`. The build covers the
//!     mid-edge TW `(14,7)` with a NEW tile ⇒ the build itself scores ×3. 7 new.
//!   * P14 — the full 15-letter row-14 FINISH, reusing the build's 8 cells, placing
//!     the other 7 incl. BOTH corner TWs `(14,0)`,`(14,14)` ⇒ ×9 on the 15-sum.
//!
//! Tile arithmetic: row-14 new = 1+7+7 = 15; bottom plays = 3×7 = 21 (unchanged);
//! total still 14 plays / 98 tiles. Why ×9 not ×27: 8 contiguous interior cells
//! always include col 7, so the BUILD (not the finish) consumes the mid-edge TW;
//! ×27 would need 8 scattered interior pre-fills (8 descenders), busting the play
//! budget.
//!
//! THE FINISH IS A SECOND "FILL". Like the row-0 ×27 fill, the row-14 finish is a
//! 15-letter edge word whose value is multiplied (×9) over the whole letter sum;
//! it is chosen first and PINS the 8 build-cell letters + both corners, then a
//! build + descender are matched to it — mirroring how the row-0 fill pins the 8
//! descender tops. The open RISK is BAG CLOSURE: row 0 (×27) and row 14 (×9) now
//! both pull for value with far fewer flexible slots (the bottom drops from 3 free
//! descenders / 21 free tiles to 1 descender / 7 free tiles, both its endpoints
//! pinned), so the 0022→0023 "closure is the binding constraint" pattern returns
//! with TWO pinned 15-letter edges.
//!
//! SEARCH. The FILL is held FIXED at `METHOXYBENZENES`: 0024 proves the legal ×27
//! fill term is <= 1265 over the whole dictionary, uniquely achieved by that fill,
//! and trading fill value (×27) for finish value (×9) is a losing exchange — so the
//! fill is not worth varying. The only lever swept is the SPINE (it sets the
//! descender feet and the leftover the finish competes for): all spines compatible
//! with the fixed fill (centre opener, pair feet block-reachable, single feet
//! present), ranked by value. For each spine the finishes are swept in descending
//! ×9-UB order with branch-and-bound, re-solving the WHOLE closure each time (the 8
//! top descenders' interiors rebalance against the new bottom). `LEATHERJACKETS`
//! (the 0024 spine) stays optimal. Reuses `x27::Slab`, `fill_closure::solve_budget`,
//! `board`, `words`. Run: cargo run --release --bin spike_x27_max2 [CSW21_path]

use scrabble_support::board::{place_blanks, Board, Play, TileId};
use scrabble_support::fill_closure::{solve_budget, Cand};
use scrabble_support::premium::Premiums;
use scrabble_support::words::{li, WordList, BAG, VALUES};
use scrabble_support::x27::{Bigrams, Slab};
use std::collections::{HashMap, HashSet};

const CSW21: &str = "/Users/mtirard/Developer/scrabble/CSW21.txt";
const DESC: [usize; 8] = [1, 2, 4, 6, 8, 9, 11, 13];
const PAIRS: [(usize, usize); 2] = [(1, 2), (8, 9)];
const SINGLES: [usize; 4] = [4, 6, 11, 13];
const SEP: [usize; 4] = [3, 5, 10, 12];
const TW: [usize; 3] = [0, 7, 14];
const SPINE_LEN: usize = 14;
const BLANKS: i32 = 2;

// The fill is held fixed at the 0024 legal ×27 ceiling (provably 1265, uniquely
// METHOXYBENZENES); the spine is swept (see main).
const FIX_FILL: &[u8] = b"METHOXYBENZENES";

const CORNER_BUDGET: u64 = 400_000;
const SOLVE_BUDGET: u64 = 1_500_000;
/// Finishes swept in descending ×9 UB; B&B stops once finish_ub + REST_UB <= best.
const MAX_FINISHES: usize = 60_000;
/// Heuristic UB on every play EXCEPT the row-14 finish (fill 1265 + spine/opener +
/// 8 tops + incidentals + ×3 build + bottom desc + 13 bingos). The 2660 winner
/// books 2313 here, so this prunes per-spine finishes that cannot beat `best`.
/// HEURISTIC, not a proven bound (cf. 0024's REST_UB): a confirmation run with the
/// prune effectively disabled (REST_UB = 3000) reproduced 2660. Raise for a tighter
/// guarantee, lower to sweep fewer finishes.
const REST_UB: u32 = 2400;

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

/// Upper bound on the row-14 FINISH play score (word ×9 + bingo). All 15 cells of
/// the finish are multiplied ×9 (the two corner TWs sit on NEW finish tiles; the
/// engine multiplies the whole letter sum). The only row-14 letter premium on a
/// NEW finish tile (the 8 build cells are reused) is a DL at col 3 or 11 — but
/// whether those are new depends on the build window, so we add both DLs as an
/// optimistic bound. Over-bag letters force blanks (×9 of their value). Used to
/// rank finishes and to prune.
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

fn quick_score(
    prem: &Premiums,
    dir: char,
    row: usize,
    col: usize,
    w: &[u8],
    reused: &[usize],
) -> u32 {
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

#[derive(Clone, Copy)]
enum Slot {
    Pair(usize),
    Single(usize),
    Bottom(usize), // the single row-14 descender, at col c
}

/// Valid build offsets `s` for a finish `w` and descender col `c`: window
/// `[s,s+8)` must lie in [1,13] (corners new in the FINISH, not the build), must
/// include col 7 (auto for 1<=s<=6) and col `c`, and `w[s..s+8]` must be an
/// 8-letter word.
fn build_offsets(w: &[u8], c: usize, w8set: &HashSet<Vec<u8>>) -> Vec<usize> {
    (1..=6usize)
        .filter(|&s| {
            let win = s..s + 8;
            win.contains(&c) && win.contains(&7) && w8set.contains(&w[s..s + 8].to_vec())
        })
        .collect()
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

    let mut single_cands: Vec<Vec<Vec<u8>>> = vec![Vec::new(); 26 * 26];
    let mut single_feet: Vec<[bool; 26]> = vec![[false; 26]; 26];
    // bottom descenders bucketed by (first letter, last letter): first = spine
    // foot at col c, last = finish[c] (the seed).
    let mut bottom_by_ends: Vec<Vec<Vec<u8>>> = vec![Vec::new(); 26 * 26];
    for w in w8 {
        single_cands[li(w[0]) * 26 + li(w[7])].push(w.clone());
        single_feet[li(w[0])][li(w[7])] = true;
        bottom_by_ends[li(w[0]) * 26 + li(w[7])].push(w.clone());
    }
    let slab = Slab::new(w8, bigrams);

    let f = FIX_FILL.to_vec();
    assert!(w15set.contains(&f), "fixed fill is a word");
    // FILL IS HELD FIXED at the 0024 legal ceiling. 0024 proves the legal ×27
    // fill term is <= 1265 over the whole dictionary, uniquely achieved by
    // METHOXYBENZENES (highest blank-aware UB among fills that pass the row-0
    // pair-top gate, realised exactly). Dropping fill value to free tiles for the
    // ×9 finish is a losing trade (×27 lost > ×9 gained), so the only lever worth
    // sweeping is the SPINE (it sets the descender feet and the leftover the
    // finish competes for). Pair-top legality gate: METHOXYBENZENES tops are ET
    // (cols 1,2) and EN (cols 8,9), both valid.
    assert!(
        PAIRS.iter().all(|&(cl, cr)| bg.ok(f[cl], f[cr])),
        "fixed fill must pass the row-0 pair-top bigram gate"
    );

    // Pair foot maps for the fixed fill tops (computed once): the (foot_left,
    // foot_right) bigrams a block can reach. A candidate spine's pair feet must
    // be reachable.
    let feet0: HashSet<(u8, u8)> = slab
        .blocks_for_top(f[PAIRS[0].0], f[PAIRS[0].1], CORNER_BUDGET)
        .iter()
        .map(|b| (b.foot_left, b.foot_right))
        .collect();
    let feet1: HashSet<(u8, u8)> = slab
        .blocks_for_top(f[PAIRS[1].0], f[PAIRS[1].1], CORNER_BUDGET)
        .iter()
        .map(|b| (b.foot_left, b.foot_right))
        .collect();

    // Candidate spines compatible with the fixed fill: carry a centre-covering
    // opener, pair feet block-reachable, and each single foot has an 8-word. Rank
    // by raw value sum (the col-0 TW ×3 dominates the spine's own score), so
    // high-scoring spines are tried first (cf. spike_x27_max).
    let mut spines: Vec<(Vec<u8>, usize)> = by_len[&14]
        .iter()
        .filter_map(|sp| opener_pos(sp, &w7set).map(|p| (sp.clone(), p)))
        .filter(|(sp, _)| {
            feet0.contains(&(sp[PAIRS[0].0], sp[PAIRS[0].1]))
                && feet1.contains(&(sp[PAIRS[1].0], sp[PAIRS[1].1]))
                && SINGLES.iter().all(|&c| single_feet[li(f[c])][li(sp[c])])
        })
        .collect();
    spines.sort_by_key(|(sp, _)| {
        (
            std::cmp::Reverse(sp.iter().map(|&b| VALUES[li(b)] as u32).sum::<u32>()),
            sp.clone(),
        )
    });

    // Finishes, ranked by descending ×9 UB. Keep only those with at least one
    // valid build offset for at least one separator col.
    let mut finishes: Vec<Vec<u8>> = by_len[&15]
        .iter()
        .filter(|w| SEP.iter().any(|&c| !build_offsets(w, c, &w8set).is_empty()))
        .cloned()
        .collect();
    finishes.sort_by_key(|w| (std::cmp::Reverse(finish_play_ub(w)), w.clone()));
    eprintln!(
        "fixed fill {}.  compatible spines {}  finishes(with a build) {}  top finish UB {}",
        String::from_utf8_lossy(&f),
        spines.len(),
        finishes.len(),
        finishes.first().map(|w| finish_play_ub(w)).unwrap_or(0),
    );

    let bag: [i32; 26] = std::array::from_fn(|l| BAG[l] as i32);
    let mut attempts = 0u64;
    let mut closures = 0u64;
    let mut best: Option<(u32, String)> = None;

    for (sp_i, (s, op)) in spines.iter().enumerate() {
        let op = *op;
        eprintln!(
            "spine {}/{}  {}  (best {})",
            sp_i,
            spines.len(),
            String::from_utf8_lossy(s),
            best.as_ref().map(|b| b.0).unwrap_or(0)
        );
        for (fin_i, w) in finishes.iter().enumerate() {
            if fin_i >= MAX_FINISHES {
                break;
            }
            if let Some((bs, _)) = &best {
                if finish_play_ub(w) + REST_UB <= *bs {
                    break; // finishes sorted by UB: the rest of THIS spine can't beat best
                }
            }
            for &c in &SEP {
                for s_off in build_offsets(w, c, &w8set) {
                    // committed = fill@{TW∪SEP} + spine + finish-new + build-new.
                    let mut committed: Hist = [0u8; 26];
                    for &col in TW.iter().chain(SEP.iter()) {
                        committed[li(f[col])] += 1;
                    }
                    for &b in s.iter() {
                        committed[li(b)] += 1;
                    }
                    let win = s_off..s_off + 8;
                    for col in 0..15 {
                        if !win.contains(&col) {
                            committed[li(w[col])] += 1; // finish-new (outside the build)
                        }
                    }
                    for col in win.clone() {
                        if col != c {
                            committed[li(w[col])] += 1; // build-new (window minus the seed)
                        }
                    }
                    let deficit: i32 = (0..26).map(|l| (committed[l] as i32 - bag[l]).max(0)).sum();
                    if deficit > BLANKS {
                        continue;
                    }
                    let blanks_left = BLANKS - deficit;
                    let pool: [i32; 26] =
                        std::array::from_fn(|l| (bag[l] - committed[l] as i32).max(0));

                    attempts += 1;
                    if let Some(b) = try_close(
                        &prem,
                        &f,
                        s,
                        w,
                        c,
                        s_off,
                        &pool,
                        blanks_left,
                        &slab,
                        &single_cands,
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
                        let (total, report) = score_and_report(&b, &f, s, w, op, c, s_off);
                        if best.as_ref().map_or(true, |(bs, _)| total > *bs) {
                            eprintln!(
                                "  best {} (finish {}/{}  {}  c={} s={})",
                                total,
                                fin_i,
                                finishes.len(),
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

    eprintln!(
        "swept: {} closure attempts, {} closures",
        attempts, closures
    );
    match best {
        Some((total, report)) => {
            println!("{}", report);
            println!(
                "\n=== BEST ×27+×9 perfect game found: {} (0024 baseline 2388) ===",
                total
            );
        }
        None => println!("NO closing ×27+×9 perfect game found (fixed fill)"),
    }
}

/// Build the 7 closure slots (2 pairs + 4 singles + 1 bottom descender) for a
/// fixed (fill, spine, finish, c, s), run the multiset exact cover, and on success
/// return the realised board.
#[allow(clippy::too_many_arguments)]
fn try_close(
    prem: &Premiums,
    f: &[u8],
    s: &[u8],
    w: &[u8],
    c: usize,
    s_off: usize,
    pool: &[i32; 26],
    blanks_left: i32,
    slab: &Slab,
    single_cands: &[Vec<Vec<u8>>],
    bottom_by_ends: &[Vec<Vec<u8>>],
) -> Option<Board> {
    let mut meta: Vec<Slot> = Vec::new();
    let mut lists: Vec<Vec<Cand>> = Vec::new();
    let by_score_desc = |cands: &mut Vec<(u32, Cand)>| {
        cands.sort_by(|a, b| b.0.cmp(&a.0).then_with(|| a.1.word.cmp(&b.1.word)));
    };

    for (pi, &(cl, cr)) in PAIRS.iter().enumerate() {
        let blocks = slab.blocks_for_corners(f[cl], f[cr], s[cl], s[cr], CORNER_BUDGET);
        let mut cs: Vec<(u32, Cand)> = Vec::new();
        for b in blocks {
            let free = add(&hist_excl(&b.left, 7), &hist_excl(&b.right, 7));
            if fits(&free, pool, blanks_left) {
                let sc = quick_score(prem, 'V', 0, cl, &b.left, &[7])
                    + quick_score(prem, 'V', 0, cr, &b.right, &[7]);
                let mut word = b.left.clone();
                word.extend_from_slice(&b.right);
                cs.push((sc, Cand { word, free }));
            }
        }
        if cs.is_empty() {
            return None;
        }
        by_score_desc(&mut cs);
        meta.push(Slot::Pair(pi));
        lists.push(cs.into_iter().map(|(_, c)| c).collect());
    }
    for &col in &SINGLES {
        let bucket = &single_cands[li(f[col]) * 26 + li(s[col])];
        let mut cs: Vec<(u32, Cand)> = Vec::new();
        for word in bucket {
            let free = hist_excl(word, 7);
            if fits(&free, pool, blanks_left) {
                let sc = quick_score(prem, 'V', 0, col, word, &[7]);
                cs.push((
                    sc,
                    Cand {
                        word: word.clone(),
                        free,
                    },
                ));
            }
        }
        if cs.is_empty() {
            return None;
        }
        by_score_desc(&mut cs);
        meta.push(Slot::Single(col));
        lists.push(cs.into_iter().map(|(_, c)| c).collect());
    }
    // the single row-14 descender: 8-letter, pos0 = spine foot s[c], pos7 =
    // finish[c] (the seed at (14,c)). Free = all but pos 0 (the reused foot).
    {
        let bucket = &bottom_by_ends[li(s[c]) * 26 + li(w[c])];
        let mut cs: Vec<(u32, Cand)> = Vec::new();
        for word in bucket {
            let free = hist_excl(word, 0);
            if fits(&free, pool, blanks_left) {
                let sc = quick_score(prem, 'V', 7, c, word, &[0]);
                cs.push((
                    sc,
                    Cand {
                        word: word.clone(),
                        free,
                    },
                ));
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
                let (cl, cr) = PAIRS[pi];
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
    // bottom edge: build (reuses the seed (14,c)) then finish (reuses the build).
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

fn word_at(
    board: &Board,
    dir: char,
    row: usize,
    col: usize,
    len: usize,
    reused: Vec<usize>,
) -> Play {
    let mut letters = Vec::with_capacity(len);
    let mut tiles = Vec::with_capacity(len);
    for i in 0..len {
        let (r, c) = if dir == 'H' {
            (row, col + i)
        } else {
            (row + i, col)
        };
        letters.push(board.letter_at(r, c).unwrap());
        tiles.push(board.id_at(r, c).unwrap());
    }
    Play {
        dir,
        row,
        col,
        letters,
        reused,
        tiles,
    }
}

/// Every scoreable word on the realised board, in turn order: the opener, the
/// spine extension, 8 top descenders (+ each pair RIGHT's rows-0..=6 incidentals),
/// the ×27 fill, then the row-14 EDGE — P12 the single bottom descender, P13 the
/// ×3 build, P14 the ×9 finish.
fn all_words(board: &Board, op: usize, c: usize, s_off: usize) -> Vec<(String, Vec<Play>)> {
    let mut out: Vec<(String, Vec<Play>)> = Vec::new();
    out.push((
        "P1  opener".into(),
        vec![word_at(board, 'H', 7, op, 7, vec![])],
    ));
    out.push((
        "P2  spine ext".into(),
        vec![word_at(board, 'H', 7, 0, SPINE_LEN, (op..op + 7).collect())],
    ));

    let pair_right: HashMap<usize, usize> = PAIRS.iter().map(|&(l, r)| (r, l)).collect();
    let mut pn = 3;
    let order: Vec<usize> = SINGLES
        .iter()
        .chain([1usize, 2, 8, 9].iter())
        .copied()
        .collect();
    for &col in &order {
        let mut words = vec![word_at(board, 'V', 0, col, 8, vec![7])];
        let mut note = "";
        if let Some(&lc) = pair_right.get(&col) {
            for r in 0..=6 {
                words.push(word_at(board, 'H', r, lc, 2, vec![0]));
            }
            note = " (+incidentals)";
        }
        out.push((format!("P{:<2} desc col {:<2}{}", pn, col, note), words));
        pn += 1;
    }

    out.push((
        "P11 ×27 FILL".into(),
        vec![word_at(board, 'H', 0, 0, 15, DESC.to_vec())],
    ));
    // P12 bottom descender (reuses the spine foot at pos 0).
    out.push((
        format!("P12 bottom desc col {}", c),
        vec![word_at(board, 'V', 7, c, 8, vec![0])],
    ));
    // P13 ×3 build (reuses the seed (14,c) at window position c-s_off).
    out.push((
        format!("P13 ×3 build  cols {}..{}", s_off, s_off + 7),
        vec![word_at(board, 'H', 14, s_off, 8, vec![c - s_off])],
    ));
    // P14 ×9 finish (reuses the 8 build cells).
    out.push((
        "P14 ×9 FINISH".into(),
        vec![word_at(board, 'H', 14, 0, 15, (s_off..s_off + 8).collect())],
    ));
    out
}

fn score_and_report(
    board: &Board,
    f: &[u8],
    s: &[u8],
    w: &[u8],
    op: usize,
    c: usize,
    s_off: usize,
) -> (u32, String) {
    let prem = board.premiums();
    let turns = all_words(board, op, c, s_off);
    let flat: Vec<Play> = turns
        .iter()
        .flat_map(|(_, ws)| ws.iter().cloned())
        .collect();
    let blanked = score_aware_blanks(board, &flat);

    let sw = |b: &[u8]| String::from_utf8_lossy(b).into_owned();
    let mut total = 0u32;
    let mut lines: Vec<(String, u32)> = Vec::new();
    for (label, words) in &turns {
        let v: u32 = words
            .iter()
            .map(|word| word.word_score(prem, &blanked))
            .sum::<u32>()
            + 50;
        total += v;
        lines.push((label.clone(), v));
    }

    let mut r = String::new();
    let blanks: usize = blanked.len();
    r.push_str(&format!(
        "\n=== ×27+×9 PERFECT GAME (row-14 edge) — 14 plays, 98 tiles, {} blank(s) ===\n",
        blanks
    ));
    r.push_str(&format!("FILL   row 0  : {}  ×27 (TWs {:?})\n", sw(f), TW));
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
        r.push_str(&format!("  {:<28} = {}\n", l, v));
    }
    r.push_str(&format!(
        "  {:<28} = {}\n",
        "14-PLAY PERFECT-GAME TOTAL", total
    ));
    (total, r)
}
