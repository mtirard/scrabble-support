//! Spike: BUILD a legal 11-play PREFIX of a perfect game that realises a ×27
//! edge (ADR-0007 / CONTEXT.md), validated against CSW21, IGNORING the tile bag
//! (closure is the deferred hard part — research/0020 showed the bag is the
//! killer). First-match = feasibility; the search stops on the first prefix.
//!
//! Geometry (row-0 ×27), all of it pinned by ADR-0007:
//!
//!   * SPINE   — a 14-letter CSW21 word on row 7, cols 0..=13, laid as a 7-letter
//!               OPENER (any window covering centre col 7) + a one-play extension.
//!   * 8 DESCENDERS — vertical 8-letter words, tops on row 0, feet reusing the
//!               spine cell (7,c). Layout = 2 PAIRS + 4 SINGLES:
//!                 cols {1,2 | 4,6 | 8,9 | 11,13}  (pairs (1,2),(8,9))
//!               separators {3,5,10,12}, TW cols {0,7,14}.
//!   * ×27 FILL — a 15-letter CSW21 word on row 0; 7 new tiles at the TW + the 4
//!               separator cols, reusing the 8 descender tops. All three row-0
//!               TWs (0,0),(0,7),(0,14) newly covered by one play ⇒ ×27.
//!
//! Search (drive over the tightest set — 15-letter fills, which fix 8 descender
//! tops): per single col the allowed feet come from the (first,last) table of
//! 8-letter words; per pair the `Slab` block kernel maps the fixed top bigram to
//! reachable foot bigrams. Then find a 14-letter spine with a valid opener infix
//! whose 8 descender-column letters satisfy those foot constraints. Assemble and
//! confirm with the inverted validator (every maximal run ≥2 ∈ CSW21).
//!
//! Reuses `words.rs`, `premium.rs`, and the new `x27.rs` kernel/validator — no
//! re-implementation, and `topology.rs`/`solve.rs`/`movegen.rs` are untouched
//! (this is a `Family::Geometric` construction, as in research/0019–0021).
//!
//! Run:  cargo run --release --bin spike_x27 [CSW21_path]

use scrabble_support::fill::word_score;
use scrabble_support::premium::Premiums;
use scrabble_support::topology::{Overlap, Word};
use scrabble_support::words::li;
use scrabble_support::x27::{invalid_runs, maximal_runs, Bigrams, Slab};
use std::collections::{HashMap, HashSet};

const CSW21: &str = "/Users/mtirard/Developer/scrabble/CSW21.txt";

// ---- the pinned row-0 ×27 layout (ADR-0007) ----
const DESC: [usize; 8] = [1, 2, 4, 6, 8, 9, 11, 13]; // descender columns
const PAIRS: [(usize, usize); 2] = [(1, 2), (8, 9)]; // adjacent descender pairs
const SINGLES: [usize; 4] = [4, 6, 11, 13]; // isolated descenders
const TW: [usize; 3] = [0, 7, 14]; // triple-word columns on row 0
const SEP: [usize; 4] = [3, 5, 10, 12]; // separator columns (new fill tiles)
const SPINE_LEN: usize = 14; // row 7, cols 0..=13

/// DFS-node budget per distinct top bigram in the block kernel (memoised).
const KERNEL_BUDGET: u64 = 2_000_000;

fn load_by_len(lengths: &[usize]) -> HashMap<usize, Vec<Vec<u8>>> {
    let path = std::env::args().nth(1).unwrap_or_else(|| CSW21.to_string());
    let text = std::fs::read_to_string(&path).expect("read CSW21");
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

/// One 7-letter window of a 14-letter spine that covers centre col 7. The spine
/// occupies board cols 0..=13, so position == board col; a window at position
/// `p..p+7` covers col 7 iff `p <= 7 <= p+6`, i.e. `p in 1..=7`.
fn opener_pos(spine: &[u8], w7: &HashSet<Vec<u8>>) -> Option<usize> {
    (1..=7).find(|&p| w7.contains(&spine[p..p + 7].to_vec()))
}

/// Per-pair kernel result: the reachable foot-bigram membership set and one
/// representative block (left, right descender) per reachable foot bigram.
struct PairKernel {
    feet: [[bool; 26]; 26],
    block: HashMap<(u8, u8), (Vec<u8>, Vec<u8>)>,
}

fn main() {
    let by_len = load_by_len(&[2, 7, 8, 14, 15]);
    let path = std::env::args().nth(1).unwrap_or_else(|| CSW21.to_string());
    let all = std::fs::read_to_string(&path).expect("read CSW21");
    let bigrams = Bigrams::from_words(&all.lines().collect::<Vec<_>>());

    let w15 = &by_len[&15];
    let w14 = &by_len[&14];
    let w8 = &by_len[&8];
    let w7set: HashSet<Vec<u8>> = by_len[&7].iter().cloned().collect();
    let w8set: HashSet<Vec<u8>> = w8.iter().cloned().collect();
    let w14set: HashSet<Vec<u8>> = w14.iter().cloned().collect();
    let w15set: HashSet<Vec<u8>> = w15.iter().cloned().collect();
    eprintln!("words: 15->{} 14->{} 8->{} 7->{}", w15.len(), w14.len(), w8.len(), w7set.len());

    // SINGLES table: representative 8-letter word per (first, last), and the
    // per-first foot-letter set. A single descender at col c needs an 8-letter
    // word with [0]=fill[c] and [7]=spine[c]; this resolves it in O(1).
    let mut single_word: Vec<Vec<Option<Vec<u8>>>> = vec![vec![None; 26]; 26];
    for w in w8 {
        let (f, l) = (li(w[0]), li(w[7]));
        if single_word[f][l].is_none() {
            single_word[f][l] = Some(w.clone());
        }
    }
    let single_feet: Vec<[bool; 26]> = (0..26)
        .map(|f| std::array::from_fn(|l| single_word[f][l].is_some()))
        .collect();

    let slab = Slab::new(w8, bigrams.clone());

    // SPINE pool: 14-letter words with at least one centre-covering opener infix.
    let spines: Vec<(Vec<u8>, usize)> = w14
        .iter()
        .filter_map(|s| opener_pos(s, &w7set).map(|p| (s.clone(), p)))
        .collect();
    eprintln!("spines with a valid opener infix: {}/{}", spines.len(), w14.len());

    // The inverted validator's dictionary predicate: a maximal run is legal iff
    // it is a CSW21 word of its length (the only lengths the board produces are
    // 2, 8, 14, 15 — incidentals, descenders, spine, fill).
    let in_dict = |word: &[u8]| -> bool {
        match word.len() {
            2 => bigrams.ok(word[0], word[1]),
            8 => w8set.contains(word),
            14 => w14set.contains(word),
            15 => w15set.contains(word),
            _ => false,
        }
    };

    // memoised block kernel, keyed on the top bigram.
    let mut kernel_cache: HashMap<(u8, u8), PairKernel> = HashMap::new();

    let mut fills_scanned = 0u64;
    for f in w15 {
        fills_scanned += 1;
        if fills_scanned % 500 == 0 {
            eprintln!("  fills scanned {}/{}", fills_scanned, w15.len());
        }
        // cheap reject: every single descender must have *some* feasible foot.
        if SINGLES.iter().any(|&c| single_feet[li(f[c])] == [false; 26]) {
            continue;
        }
        // resolve the two pairs' kernels (memoised by top bigram).
        let mut pk: Vec<&PairKernel> = Vec::with_capacity(2);
        let mut pair_ok = true;
        for &(cl, cr) in &PAIRS {
            let key = (f[cl], f[cr]);
            kernel_cache.entry(key).or_insert_with(|| {
                let blocks = slab.blocks_for_top(key.0, key.1, KERNEL_BUDGET);
                let mut feet = [[false; 26]; 26];
                let mut block = HashMap::new();
                for b in blocks {
                    feet[li(b.foot_left)][li(b.foot_right)] = true;
                    block.entry((b.foot_left, b.foot_right)).or_insert((b.left, b.right));
                }
                PairKernel { feet, block }
            });
            let k = &kernel_cache[&key];
            if k.block.is_empty() {
                pair_ok = false;
                break;
            }
        }
        if !pair_ok {
            continue;
        }
        for &(cl, cr) in &PAIRS {
            pk.push(&kernel_cache[&(f[cl], f[cr])]);
        }

        // scan spines for one whose descender-column letters satisfy every foot
        // constraint (singles by table, pairs by kernel membership).
        for (s, op) in &spines {
            if SINGLES.iter().any(|&c| !single_feet[li(f[c])][li(s[c])]) {
                continue;
            }
            let mut feet_ok = true;
            for (i, &(cl, cr)) in PAIRS.iter().enumerate() {
                if !pk[i].feet[li(s[cl])][li(s[cr])] {
                    feet_ok = false;
                    break;
                }
            }
            if !feet_ok {
                continue;
            }
            // consistent (fill, spine) — assemble the board and confirm.
            if let Some(grid) = assemble(f, s, &single_word, &pk) {
                let bad = invalid_runs(&grid, &in_dict);
                if bad.is_empty() {
                    report(&grid, f, s, *op, &w7set, &w8set, &w14set, &w15set);
                    return;
                } else {
                    // Should not happen given the pin logic, but the validator is
                    // the ground truth; surface any escape rather than trust it.
                    eprintln!(
                        "  assembled but {} run(s) not in CSW21 (fill {} spine {}) — rejecting",
                        bad.len(),
                        String::from_utf8_lossy(f),
                        String::from_utf8_lossy(s)
                    );
                }
            }
        }
    }
    println!("NO ×27 prefix found over {} fills", fills_scanned);
}

/// Place spine, fill, and the 8 descenders. Returns the 15×15 letter grid, or
/// `None` if a pin disagrees (a defensive check; the search should not offer one).
fn assemble(
    f: &[u8],
    s: &[u8],
    single_word: &[Vec<Option<Vec<u8>>>],
    pk: &[&PairKernel],
) -> Option<[[u8; 15]; 15]> {
    let mut grid = [[0u8; 15]; 15];
    for (c, &b) in f.iter().enumerate() {
        grid[0][c] = b; // row-0 fill, all 15 cols
    }
    for c in 0..SPINE_LEN {
        grid[7][c] = s[c]; // row-7 spine, cols 0..=13
    }
    let mut place = |col: usize, d: &[u8]| -> bool {
        if d[0] != f[col] || d[7] != s[col] {
            return false;
        }
        for r in 1..=6 {
            grid[r][col] = d[r];
        }
        true
    };
    for &c in &SINGLES {
        let d = single_word[li(f[c])][li(s[c])].as_ref()?;
        if !place(c, d) {
            return None;
        }
    }
    for (i, &(cl, cr)) in PAIRS.iter().enumerate() {
        let (l, r) = pk[i].block.get(&(s[cl], s[cr]))?;
        if !place(cl, l) || !place(cr, r) {
            return None;
        }
    }
    Some(grid)
}

#[allow(clippy::too_many_arguments)]
fn report(
    grid: &[[u8; 15]; 15],
    f: &[u8],
    s: &[u8],
    op: usize,
    w7: &HashSet<Vec<u8>>,
    w8: &HashSet<Vec<u8>>,
    w14: &HashSet<Vec<u8>>,
    w15: &HashSet<Vec<u8>>,
) {
    let sw = |w: &[u8]| String::from_utf8_lossy(w).into_owned();

    // independent re-validation of the winner.
    assert!(w15.contains(&f.to_vec()), "fill ∈ CSW21");
    assert!(w14.contains(&s.to_vec()), "spine ∈ CSW21");
    let opener = s[op..op + 7].to_vec();
    assert!(w7.contains(&opener), "opener ∈ CSW21");
    assert!(op <= 7 && op + 6 >= 7, "opener covers centre col 7");
    for &c in &DESC {
        let d: Vec<u8> = (0..8).map(|r| grid[r][c]).collect();
        assert!(w8.contains(&d), "descender col {} ∈ CSW21", c);
        assert_eq!(d[0], f[c], "descender top reuses fill");
        assert_eq!(d[7], s[c], "descender foot reuses spine");
    }
    // the ×27: all three row-0 TWs occupied by the single fill play.
    for &c in &TW {
        assert!(grid[0][c] != 0, "TW col {} covered by the fill", c);
    }
    let placed = grid.iter().flatten().filter(|&&x| x != 0).count();
    // 15 fill + 14 spine + 8 descenders × 6 interior rows = 15 + 14 + 48 = 77 cells.
    assert_eq!(placed, 77, "prefix occupies 77 cells");

    println!("\n=== ×27-edge PREFIX (row-0) — 11 plays, bag closure deferred (ADR-0007) ===");
    println!("FILL  row 0  : {}  (×27: TWs at cols 0,7,14 all new)", sw(f));
    println!("SPINE row 7  : {}  (cols 0..=13)", sw(s));
    println!(
        "OPENER       : {}  (spine positions {}..={}, covers centre col 7)",
        sw(&opener),
        op,
        op + 6
    );
    println!("\ndescenders (top row 0 reused by FILL, foot row 7 reused by SPINE):");
    for &c in &DESC {
        let d: Vec<u8> = (0..8).map(|r| grid[r][c]).collect();
        let kind = if SINGLES.contains(&c) { "single" } else { "pair  " };
        println!("  col {:>2} {}  {}", c, kind, sw(&d));
    }
    println!("\nincidental words (the slab's tax — pairs {:?}, rows 1..=6):", PAIRS);
    for run in maximal_runs(grid).into_iter().filter(|r| r.word.len() == 2) {
        println!("  ({},{}) {}", run.row, run.col, sw(&run.word));
    }
    println!("separators (new fill tiles): {:?}   TW cols: {:?}", SEP, TW);

    println!("\n### Board (rows 0..14, prefix only)\n```");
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

    score_prefix(grid, f, s, op);
}

/// Score the 11-play prefix *à titre indicatif* — bag ignored, so assume no
/// blanks (an upper-ish figure: real tiles only). Premiums apply to NEW tiles
/// only; reused tiles (foots, descender tops the FILL reuses) score face value.
/// Every play is a 7-tile bingo ⇒ +50 each. Play order: opener → spine extension
/// → 8 descenders (each pair's LEFT before its RIGHT) → ×27 FILL. The RIGHT
/// descender of a pair is laid against an occupied neighbour, so it also forms
/// the rows 0..=6 perpendicular **Incidental words**, which score on that play.
fn score_prefix(grid: &[[u8; 15]; 15], f: &[u8], s: &[u8], op: usize) {
    let prem = Premiums::standard();
    let col_word = |c: usize| -> Vec<u8> { (0..8).map(|r| grid[r][c]).collect() };
    // one word's score: `reused` are 0-based positions whose tile is already on
    // the board (face value, no multiplier, no contribution to the word mult).
    let sc = |dir: char, row: usize, col: usize, letters: &[u8], reused: &[usize]| -> u32 {
        let overlaps =
            reused.iter().map(|&p| Overlap { index: p + 1, cross_turn: 0, cross_index: 0 }).collect();
        let w = Word { direction: dir, row, col, length: letters.len(), overlaps };
        word_score(&prem, &w, std::str::from_utf8(letters).unwrap(), &[])
    };

    let mut plays: Vec<(String, u32)> = Vec::new();
    // 1. opener (7 new tiles on the empty board)
    plays.push(("P1  opener".into(), sc('H', 7, op, &s[op..op + 7], &[]) + 50));
    // 2. spine extension: the other 7 tiles; the opener window is reused.
    let ext_reused: Vec<usize> = (op..op + 7).collect();
    plays.push(("P2  spine ext".into(), sc('H', 7, 0, s, &ext_reused) + 50));
    // 3..10. descenders: foot (pos 7) reused; pair RIGHTs also score incidentals.
    let order: [usize; 8] = [4, 6, 11, 13, 1, 2, 8, 9]; // singles, then each pair L,R
    let pair_right: HashMap<usize, usize> =
        PAIRS.iter().map(|&(l, r)| (r, l)).collect(); // right col -> its left neighbour
    let mut pn = 3;
    for &c in &order {
        let mut play = sc('V', 0, c, &col_word(c), &[7]) + 50;
        let mut note = String::new();
        if let Some(&lc) = pair_right.get(&c) {
            // perpendicular 2-letter incidentals at rows 0..=6 (left col reused).
            let mut inc = 0u32;
            for r in 0..=6 {
                inc += sc('H', r, lc, &[grid[r][lc], grid[r][c]], &[0]);
            }
            play += inc;
            note = format!("  (+{} incidentals, 7 bigrams)", inc);
        }
        plays.push((format!("P{:<2} desc col {:<2}{}", pn, c, note), play));
        pn += 1;
    }
    // 11. ×27 FILL: 7 new tiles (cols 0,7,14 + separators); reuses 8 descender tops.
    let fill_reused: Vec<usize> = DESC.to_vec();
    plays.push(("P11 ×27 FILL".into(), sc('H', 0, 0, f, &fill_reused) + 50));

    let total: u32 = plays.iter().map(|(_, v)| v).sum();
    println!("\n### Indicative score (bag ignored ⇒ no blanks; premiums on new tiles only)");
    for (label, v) in &plays {
        println!("  {:<28} = {}", label, v);
    }
    println!("  {:<28} = {}", "11-PLAY PREFIX TOTAL", total);
}
