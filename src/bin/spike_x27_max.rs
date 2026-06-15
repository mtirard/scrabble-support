//! Spike: MAXIMISE the score of a ×27-edge perfect game (docs/research/0024).
//! research/0023 (`spike_x27_close`) proved CLOSURE — the ×27-edge descender-slab
//! family finalises into a full 14-play perfect game — but feasibility-first: it
//! took the FIRST scarce-first close (2393). This binary keeps the ADR-0007 column
//! geometry and searches for the HIGHEST-scoring close.
//!
//! Why the FILL dominates. The ×27 fill is a 15-letter row-0 word whose three TWs
//! (cols 0/7/14) are all newly covered by this one play ⇒ word multiplier ×27 over
//! the whole 15-letter sum. The only row-0 letter premium on a *new* fill tile is
//! the DL at col 3 (a separator); col 11's DL sits on a descender top, placed
//! earlier, so it scores for the descender, not the fill. Hence
//!     fill_word_score = 27 · (Σ values over the 15 letters  +  value at col 3)
//! minus any blanked row-0 tile (×27, or ×54 at col 3). In the 2393 game the fill
//! alone booked 1319 of 2393 — so the dominant knob is "find the highest-value
//! 15-letter fill that still closes the bag", a branch-and-bound over fills in
//! descending fill-score-UB order (cf. `spike_perfect`, research/0021).
//!
//! Two levers beyond raw fill value, both realised here:
//!   * SCORE-AWARE BLANKS. The ≤2 blanks score 0, so they must land on the
//!     lowest score-contribution tiles — never a ×27/×54 row-0 high-value tile.
//!     `spike_x27_close::score` blanked greedily in row-major order (row 0 FIRST —
//!     the worst cells); here `board::place_blanks` is driven by each tile's true
//!     marginal score loss across every word it participates in.
//!   * SEPARATOR CHOICE. Which of the four separator columns {3,5,10,12} is left
//!     without a bottom descender is swept (4 choices) per (fill, spine), as in
//!     `spike_x27_close`; it shifts both the bag balance and the bottoms' premiums.
//!
//! The ADR-0007 column layout itself (2 pairs at {1,2},{8,9} + 4 singles + 3
//! bottoms in separator cols) is held fixed: with separators at {3,5,10,12} the
//! only adjacent descenders ARE {1,2} and {8,9}, so the pair/single split is forced
//! by the separator columns. Freeing it means moving separators (a different slot
//! structure) — deferred (see 0024 "next steps").
//!
//! Scoring convention matches `spike_x27_close::score` exactly (premiums on new
//! tiles; +50/bingo; each pair RIGHT carries its rows-0..=6 incidentals) so totals
//! are directly comparable to the 2393 baseline. Reuses the same closure machinery
//! (`x27::Slab::blocks_for_corners`, `fill_closure::solve_budget`, the inverted
//! validator, `board`, `words`).  Run: cargo run --release --bin spike_x27_max [path]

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

// Search bounds (tunable; all heuristic, like spike_perfect's FILL_UB).
const CORNER_BUDGET: u64 = 400_000; // DFS nodes per pair block-enumeration
const SOLVE_BUDGET: u64 = 1_500_000; // multiset exact-cover examinations / attempt
const MAX_SPINES_PER_FILL: usize = 2000; // compatible spines tried per fill (few fills survive the bound)
/// Heuristic upper bound on the 13 NON-fill plays' total (opener + spine ext + 8
/// top descenders + 3 bottoms + 14 incidentals + their 13 bingos). The 2393 game
/// books 1074 here; premium-capturing descenders/bottoms could push it higher, so
/// this is set generously. A fill is pruned once `fill_play_ub + REST_UB <= best`
/// (fills swept in descending fill UB, so the prune ends the sweep). NOT a proven
/// bound — raise toward ~1400 for a tighter guarantee, lower to sweep fewer fills.
const REST_UB: u32 = 1300;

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

/// Upper bound on the FILL's play score (word + bingo). Every fill letter sits on
/// row 0, so any letter the fill uses beyond its bag count FORCES a row-0 blank
/// (each costs ×27 of its value — we always blank a non-col-3 occurrence, keeping
/// the ×54 col-3 DL). Hence
///     27·(Σ values + value@col3)  −  27·Σ(over-bag fill letters' values)  + 50.
/// This is a true upper bound on the realised fill score (board-level blanks can
/// only push it lower, and score-aware placement never blanks col 3 needlessly),
/// and — unlike the naive 27·(Σ+v3) — it does NOT over-rank `ZZ`/`QQ`-type words
/// whose duplicate singleton is dead weight. Used to rank fills and to prune.
fn fill_play_ub(f: &[u8]) -> u32 {
    let sum: u32 = f.iter().map(|&b| VALUES[li(b)]).sum();
    let base = 27 * (sum + VALUES[li(f[3])]);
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
    base - forced + 50
}

fn load_by_len(path: &str, lengths: &[usize]) -> HashMap<usize, Vec<Vec<u8>>> {
    WordList::load(path, lengths).expect("read CSW21").by_len_bytes(lengths)
}

fn opener_pos(spine: &[u8], w7: &HashSet<Vec<u8>>) -> Option<usize> {
    (1..=7).find(|&p| w7.contains(&spine[p..p + 7].to_vec()))
}

/// Premium-aware standalone word score of a candidate word laid at `(row,col)`
/// (no board, no blanks). Used to sort closure candidates score-greedy so the
/// first exact cover the solver finds prefers high-scoring descenders/bottoms.
fn quick_score(prem: &Premiums, dir: char, row: usize, col: usize, w: &[u8], reused: &[usize]) -> u32 {
    Play { dir, row, col, letters: w.to_vec(), reused: reused.to_vec(), tiles: vec![0; w.len()] }
        .word_score(prem, &HashSet::new())
}

#[derive(Clone, Copy)]
enum Slot {
    Pair(usize),
    Single(usize),
    Bottom(usize),
}

fn main() {
    let prem = Premiums::standard();
    let path = std::env::args().nth(1).unwrap_or_else(|| CSW21.to_string());
    let by_len = load_by_len(&path, &[2, 7, 8, 14, 15]);
    let all = std::fs::read_to_string(&path).expect("read CSW21");
    let bigrams = Bigrams::from_words(&all.lines().collect::<Vec<_>>());
    let bg = bigrams.clone(); // kept for the row-0 pair-top legality gate (see below)

    let w8 = &by_len[&8];
    let w7set: HashSet<Vec<u8>> = by_len[&7].iter().cloned().collect();
    let w8set: HashSet<Vec<u8>> = w8.iter().cloned().collect();
    let w14set: HashSet<Vec<u8>> = by_len[&14].iter().cloned().collect();
    let w15set: HashSet<Vec<u8>> = by_len[&15].iter().cloned().collect();
    let w2set: HashSet<Vec<u8>> = by_len[&2].iter().cloned().collect();

    let mut single_cands: Vec<Vec<Vec<u8>>> = vec![Vec::new(); 26 * 26];
    let mut bottom_by_first: Vec<Vec<Vec<u8>>> = vec![Vec::new(); 26];
    let mut single_feet: Vec<[bool; 26]> = vec![[false; 26]; 26];
    for w in w8 {
        single_cands[li(w[0]) * 26 + li(w[7])].push(w.clone());
        single_feet[li(w[0])][li(w[7])] = true;
        bottom_by_first[li(w[0])].push(w.clone());
    }
    let slab = Slab::new(w8, bigrams);

    // spines carrying a centre-covering opener infix. Scarce-letter content
    // correlates with closeability; we still try MANY per fill, ranked by their
    // own play value (opener + extension proxy) so high-scoring spines come first.
    let mut spines: Vec<(Vec<u8>, usize)> = by_len[&14]
        .iter()
        .filter_map(|s| opener_pos(s, &w7set).map(|p| (s.clone(), p)))
        .collect();
    // spine value proxy: TW at col 0 (×3) dominates ⇒ rank by raw value sum.
    spines.sort_by_key(|(s, _)| std::cmp::Reverse(s.iter().map(|&b| VALUES[li(b)] as u32).sum::<u32>()));

    // fills, ranked by descending fill-play upper bound (the dominant component).
    let mut fills = by_len[&15].clone();
    fills.sort_by_key(|f| std::cmp::Reverse(fill_play_ub(f)));
    eprintln!(
        "fills {}  spines(with opener) {}  top fill UB {}",
        fills.len(),
        spines.len(),
        fills.first().map(|f| fill_play_ub(f)).unwrap_or(0)
    );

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
    let mut closures = 0u64;
    let mut fills_done = 0u64;

    // best so far: (total, formatted report).
    let mut best: Option<(u32, String)> = None;

    for f in &fills {
        fills_done += 1;
        // B&B: fills are descending by UB, so once the best possible fill play plus
        // a generous bound on everything else can't beat `best`, the sweep is done.
        if let Some((bs, _)) = &best {
            if fill_play_ub(f) + REST_UB <= *bs {
                eprintln!(
                    "B&B stop at fill {}/{} (fill UB {} + {} <= best {})",
                    fills_done, fills.len(), fill_play_ub(f), REST_UB, bs
                );
                break;
            }
        }
        if fills_done % 200 == 0 {
            eprintln!(
                "  fills {}/{}  attempts {}  closures {}  best {}",
                fills_done, fills.len(), attempts, closures,
                best.as_ref().map(|b| b.0).unwrap_or(0)
            );
        }
        // ROW-0 PAIR-TOP LEGALITY GATE (the gap 0023 missed). A descender pair's
        // two tops sit adjacent on row 0 (cols {1,2} and {8,9}); the SECOND pair
        // descender is laid before the ×27 fill (the fill reuses all 8 tops, so it
        // comes last), so it forms the horizontal bigram (f[cl], f[cr]) as a played
        // word at that turn — which MUST be a valid CSW21 word. The kernel only
        // constrains pair rows 1..=6 ("row 0 absorbed by the fill"), but that
        // absorption holds only on the FINAL board, not in play sequence — so
        // 0023's QUIZZIFICATIONS (UI/CA at the pair tops) is sequence-illegal.
        // CONTEXT defines the pair over rows 0..=6; this enforces row 0.
        if PAIRS.iter().any(|&(cl, cr)| !bg.ok(f[cl], f[cr])) {
            continue;
        }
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
                h[li(f[c])] += 1;
            }
            h
        };

        let mut tried = 0usize;
        for (s, op) in &spines {
            if tried >= MAX_SPINES_PER_FILL {
                break;
            }
            if SINGLES.iter().any(|&c| !single_feet[li(f[c])][li(s[c])]) {
                continue;
            }
            if !feet0[li(s[PAIRS[0].0])][li(s[PAIRS[0].1])] {
                continue;
            }
            if !feet1[li(s[PAIRS[1].0])][li(s[PAIRS[1].1])] {
                continue;
            }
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

            for drop in 0..SEP.len() {
                let seps: Vec<usize> = SEP.iter().copied().filter(|&c| c != SEP[drop]).collect();
                attempts += 1;
                if let Some(b) =
                    try_close(&prem, f, s, &seps, &pool, blanks_left, &slab, &single_cands, &bottom_by_first)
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
                    if !b.invalid_runs(&in_dict).is_empty() {
                        continue;
                    }
                    closures += 1;
                    let (total, report) = score_and_report(&b, f, s, *op, &seps);
                    let better = best.as_ref().map_or(true, |(bs, _)| total > *bs);
                    if better {
                        eprintln!(
                            "  best {} (fill {}/{}  {})",
                            total, fills_done, fills.len(), String::from_utf8_lossy(f)
                        );
                        best = Some((total, report));
                    }
                }
            }
        }
    }

    eprintln!(
        "swept: {} fills, {} closure attempts, {} closures",
        fills_done, attempts, closures
    );
    match best {
        Some((total, report)) => {
            println!("{}", report);
            println!("\n=== BEST ×27-edge perfect game found: {} (baseline 2393) ===", total);
        }
        None => println!("NO closing perfect game found"),
    }
}

/// Build the 9 solver slots for a fixed (fill, spine, separator subset), run the
/// multiset exact cover, and on success return the realised board. (Identical to
/// `spike_x27_close::try_close` minus the unused top/bottom decode.)
#[allow(clippy::too_many_arguments)]
fn try_close(
    prem: &Premiums,
    f: &[u8],
    s: &[u8],
    seps: &[usize],
    pool: &[i32; 26],
    blanks_left: i32,
    slab: &Slab,
    single_cands: &[Vec<Vec<u8>>],
    bottom_by_first: &[Vec<Vec<u8>>],
) -> Option<Board> {
    let mut meta: Vec<Slot> = Vec::new();
    let mut lists: Vec<Vec<Cand>> = Vec::new();
    // Score-greedy candidate order (then word asc for determinism): the solver
    // tries candidates in list order, so a high-scoring word per slot biases the
    // first exact cover it finds toward a high-scoring game (pushes the "rest").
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
    for &c in &SINGLES {
        let bucket = &single_cands[li(f[c]) * 26 + li(s[c])];
        let mut cs: Vec<(u32, Cand)> = Vec::new();
        for w in bucket {
            let free = hist_excl(w, 7);
            if fits(&free, pool, blanks_left) {
                let sc = quick_score(prem, 'V', 0, c, w, &[7]);
                cs.push((sc, Cand { word: w.clone(), free }));
            }
        }
        if cs.is_empty() {
            return None;
        }
        by_score_desc(&mut cs);
        meta.push(Slot::Single(c));
        lists.push(cs.into_iter().map(|(_, c)| c).collect());
    }
    for &c in seps {
        let bucket = &bottom_by_first[li(s[c])];
        let mut cs: Vec<(u32, Cand)> = Vec::new();
        for w in bucket {
            let free = hist_excl(w, 0);
            if fits(&free, pool, blanks_left) {
                let sc = quick_score(prem, 'V', 7, c, w, &[0]);
                cs.push((sc, Cand { word: w.clone(), free }));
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
            Slot::Single(c) => {
                board.lay('V', 0, c, word).ok()?;
            }
            Slot::Bottom(c) => {
                board.lay('V', 7, c, word).ok()?;
            }
        }
    }
    if board.tiles().len() != 98 {
        return None;
    }
    Some(board)
}

/// Score-aware blank placement: blank the lowest *marginal-score-loss* occurrence
/// of each over-bag letter. A tile's loss is the sum, over every word it sits in,
/// of how much that word drops when the tile reads 0 — exact, via `word_score`.
fn score_aware_blanks(board: &Board, words: &[Play]) -> HashSet<TileId> {
    let prem = board.premiums();
    let nb = HashSet::new();
    let mut loss: HashMap<TileId, u32> = HashMap::new();
    for w in words {
        let base = w.word_score(prem, &nb);
        for &t in &w.tiles {
            let one: HashSet<TileId> = [t].into_iter().collect();
            let drop = base - w.word_score(prem, &one);
            *loss.entry(t).or_insert(0) += drop;
        }
    }
    let tiles = board.tiles();
    place_blanks(&tiles, BLANKS as u32, &|id| *loss.get(&id).unwrap_or(&0))
        .expect("closure already guarantees <=2 blanks")
}

/// Read the word at `(row,col)` of length `len` off the board into a scoreable
/// `Play` with the given reused positions.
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

/// Every scoreable word on the realised board, in turn order, with the reused
/// (face-value) positions each play sees. Mirrors `spike_x27_close::score`: the
/// opener, the 14-letter spine extension (reuses the opener), 8 top descenders
/// (reuse the spine foot), each pair RIGHT's seven rows-0..=6 incidentals (left
/// cell reused), the ×27 fill (reuses the 8 tops), and 3 bottoms (reuse the foot).
fn all_words(board: &Board, _f: &[u8], _s: &[u8], op: usize, seps: &[usize]) -> Vec<(String, Vec<Play>)> {
    let mut out: Vec<(String, Vec<Play>)> = Vec::new();
    out.push(("P1  opener".into(), vec![word_at(board, 'H', 7, op, 7, vec![])]));
    out.push((
        "P2  spine ext".into(),
        vec![word_at(board, 'H', 7, 0, SPINE_LEN, (op..op + 7).collect())],
    ));

    let pair_right: HashMap<usize, usize> = PAIRS.iter().map(|&(l, r)| (r, l)).collect();
    let mut pn = 3;
    let order: Vec<usize> = SINGLES.iter().chain([1usize, 2, 8, 9].iter()).copied().collect();
    for &c in &order {
        let mut words = vec![word_at(board, 'V', 0, c, 8, vec![7])];
        let mut note = "";
        if let Some(&lc) = pair_right.get(&c) {
            for r in 0..=6 {
                words.push(word_at(board, 'H', r, lc, 2, vec![0]));
            }
            note = " (+incidentals)";
        }
        out.push((format!("P{:<2} desc col {:<2}{}", pn, c, note), words));
        pn += 1;
    }

    out.push(("P11 ×27 FILL".into(), vec![word_at(board, 'H', 0, 0, 15, DESC.to_vec())]));
    let mut pn = 12;
    for &c in seps {
        out.push((format!("P{:<2} bottom col {:<2}", pn, c), vec![word_at(board, 'V', 7, c, 8, vec![0])]));
        pn += 1;
    }
    out
}

/// Total score (Σ word scores + 14·50 bingos) with score-aware blanks, plus a
/// formatted report matching `spike_x27_close`'s output for direct comparison.
fn score_and_report(board: &Board, f: &[u8], s: &[u8], op: usize, seps: &[usize]) -> (u32, String) {
    let prem = board.premiums();
    let turns = all_words(board, f, s, op, seps);
    let flat: Vec<Play> = turns.iter().flat_map(|(_, ws)| ws.iter().cloned()).collect();
    let blanked = score_aware_blanks(board, &flat);

    let sw = |w: &[u8]| String::from_utf8_lossy(w).into_owned();
    let mut total = 0u32;
    let mut lines: Vec<(String, u32)> = Vec::new();
    for (label, words) in &turns {
        let v: u32 = words.iter().map(|w| w.word_score(prem, &blanked)).sum::<u32>() + 50;
        total += v;
        lines.push((label.clone(), v));
    }

    let mut r = String::new();
    let blanks: usize = blanked.len();
    r.push_str(&format!(
        "\n=== ×27-edge PERFECT GAME (score-maximised) — 14 plays, 98 tiles, {} blank(s) ===\n",
        blanks
    ));
    r.push_str(&format!("FILL  row 0  : {}  ×27 (TWs {:?})\n", sw(f), TW));
    r.push_str(&format!(
        "SPINE row 7  : {}  opener {} (pos {}..={})\n",
        sw(s), sw(&s[op..op + 7]), op, op + 6
    ));
    r.push_str("\n### Board\n```\n");
    r.push_str(&board.render(&blanked));
    r.push_str("```\n");
    r.push_str("\n### Score (premiums on new tiles; +50/bingo; score-aware blanks)\n");
    for (l, v) in &lines {
        r.push_str(&format!("  {:<30} = {}\n", l, v));
    }
    r.push_str(&format!("  {:<30} = {}\n", "14-PLAY PERFECT-GAME TOTAL", total));
    (total, r)
}
