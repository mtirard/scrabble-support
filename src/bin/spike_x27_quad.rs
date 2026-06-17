//! Spike: the WIDTH-4 descender-run lever (docs/research/0031), on the bottom edge.
//!
//! research/0030 settled the ×27 fill on the BOTTOM edge (row 14) at 2916, with both
//! row-14 double-letter squares (cols 3, 11) captured as NEW fill tiles (`{3,11}⊆sep`).
//! ADR-0007 proved that with both DLs captured the longest descender run is 3, so the
//! richest incidental a run can form left-to-right is a bigram + trigram per row.
//!
//! A width-*k* run laid so its final column completes the run forms a *k*-gram at every
//! row — for k=4 a **tetragram** on top of the bigram/trigram. But a 4-wide run needs 4
//! consecutive descender columns, which (proven above) requires FREEING col 3 or col 11
//! from the separator set, i.e. letting the ×27 fill REUSE that descender foot instead
//! of laying a new tile on the DL. Cost: 27·val(fill@freed) (col 3 ≈ 81 for `P`; col 11
//! ≈ 270 for `Z` on the maxed fill). This spike re-enumerates the layout with exactly
//! ONE of {3,11} freed, builds the freed-DL boards that contain a width-4 run, scores
//! them under the settled sequential model (each played word scores, incl. the transient
//! tetragram), and reports only games that BEAT 2916 — deciding empirically whether the
//! 7 tetragram cross-words repay the freed DL.
//!
//! Reuses the reversed-word-slice trick of research/0030: the `Slab`/`TripleSlab`/
//! `QuadSlab` kernels run over `rev8 = {reverse(w)}`, a placed descender is `D=rev(R)`.
//! The freed DL needs NO special fill handling: the freed column is a descender, so it
//! is in `lay.desc` and the fill reuses it ⇒ `word_score` already skips its DL premium.
//!
//! Play order for a run is chosen by `best_run_order`: it simulates every permutation of
//! the run's columns, scoring the transient word each laid column completes (its maximal
//! contiguous placed run, at rows 8..=14) and rejecting any permutation that forms a
//! non-CSW21 transient, then takes the highest-scoring legal order. For a quad the best
//! legal order is usually left-to-right (bigram + trigram + tetragram per row).
//!
//! Run: cargo run --release --bin spike_x27_quad [CSW21_path]

use scrabble_support::board::{place_blanks, Board, Play, TileId};
use scrabble_support::fill_closure::{solve_budget, Cand};
use scrabble_support::premium::Premiums;
use scrabble_support::words::{li, WordList, BAG, VALUES};
use scrabble_support::x27::{Bigrams, QuadSlab, Slab, Tetragrams, TripleSlab, Trigrams};
use std::collections::{HashMap, HashSet};

const CSW21: &str = "/Users/mtirard/Developer/scrabble/CSW21.txt";
const TW: [usize; 3] = [0, 7, 14];
const SPINE_LEN: usize = 14;
const BLANKS: i32 = 2;

const CORNER_BUDGET: u64 = 400_000;
const SOLVE_BUDGET: u64 = 300_000;
const TRIPLE_BUDGET: u64 = 2_000_000;
const QUAD_BUDGET: u64 = 2_000_000;
const MAX_SPINES: usize = 250;
/// Seeded at the research/0030 bottom-edge record so the B&B reports only width-4
/// games that BEAT 2916 — surfacing whether the tetragram lever repays the freed DL.
const SEED_BEST: u32 = 2916;
const MAX_FINISHES: usize = 30_000;
const OTHER12_UB: u32 = 1350; // matches 0030; achievable other-12 ≈ 1043 (2916 board) +
                              // ≤~100 for a quad's 7 tetragram rows ⇒ 1350 is a safe ceiling.

type Hist = [u8; 26];
type PrepCand = (u32, Vec<u8>, Hist);

fn rev8(w: &[u8]) -> Vec<u8> {
    w.iter().rev().copied().collect()
}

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

/// One separator layout: the 4 separator columns (exactly ONE of {3,11} — the other is
/// freed to a descender to admit a width-4 run), the descender runs partitioned by
/// width (pairs/triples/quads) and the single top columns. The 8 descender columns are
/// exactly pairs∪triples∪quads∪singles.
#[derive(Clone)]
struct Layout {
    sep: Vec<usize>,
    freed: usize, // the freed DL column (3 or 11), now a descender
    pairs: Vec<(usize, usize)>,
    triples: Vec<[usize; 3]>,
    quads: Vec<[usize; 4]>,
    singles: Vec<usize>,
    desc: Vec<usize>,
}

/// Derive a layout from a 4-element separator set: scan each half (cols 1..=6, 8..=13)
/// for maximal runs of consecutive descender columns; 1→single, 2→pair, 3→triple,
/// 4→quad. Reject any run ≥5 (would need a QuintSlab). `freed` is the one of {3,11} NOT
/// in `sep`; the other must be in `sep` (exactly-one-freed is enforced by the caller).
fn derive_layout(sep: &[usize], freed: usize) -> Option<Layout> {
    let sset: HashSet<usize> = sep.iter().copied().collect();
    let mut pairs = Vec::new();
    let mut triples: Vec<[usize; 3]> = Vec::new();
    let mut quads: Vec<[usize; 4]> = Vec::new();
    let mut singles = Vec::new();
    for half in [[1usize, 2, 3, 4, 5, 6], [8, 9, 10, 11, 12, 13]] {
        let mut run: Vec<usize> = Vec::new();
        let mut flush = |run: &mut Vec<usize>| -> Option<()> {
            match run.len() {
                0 => {}
                1 => singles.push(run[0]),
                2 => pairs.push((run[0], run[1])),
                3 => triples.push([run[0], run[1], run[2]]),
                4 => quads.push([run[0], run[1], run[2], run[3]]),
                _ => return None,
            }
            run.clear();
            Some(())
        };
        for &c in &half {
            if sset.contains(&c) {
                flush(&mut run)?;
            } else {
                run.push(c);
            }
        }
        flush(&mut run)?;
    }
    let mut sep = sep.to_vec();
    sep.sort_unstable();
    singles.sort_unstable();
    let mut desc: Vec<usize> = pairs
        .iter()
        .flat_map(|&(a, b)| [a, b])
        .chain(triples.iter().flatten().copied())
        .chain(quads.iter().flatten().copied())
        .chain(singles.iter().copied())
        .collect();
    desc.sort_unstable();
    Some(Layout { sep, freed, pairs, triples, quads, singles, desc })
}

/// All separator placements with EXACTLY ONE of {3,11} present (the other freed) and at
/// least one width-4 quad run, all runs ≤4. 4 separators among the 12 non-TW columns.
fn all_layouts() -> Vec<Layout> {
    let mut v = Vec::new();
    // (kept, freed) ∈ {(11,3),(3,11)}: `kept` stays a separator (DL captured as a new
    // fill tile), `freed` becomes a descender (DL reused by the fill, cost paid).
    for &(kept, freed) in &[(11usize, 3usize), (3usize, 11usize)] {
        let elig: Vec<usize> = (1..=13).filter(|&c| c != 7 && c != 3 && c != 11).collect();
        for i in 0..elig.len() {
            for j in (i + 1)..elig.len() {
                for k in (j + 1)..elig.len() {
                    let sep = [kept, elig[i], elig[j], elig[k]];
                    if let Some(lay) = derive_layout(&sep, freed) {
                        if !lay.quads.is_empty() {
                            v.push(lay);
                        }
                    }
                }
            }
        }
    }
    v
}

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
    Pair(usize),
    Triple(usize),
    Quad(usize),
    Single(usize),
    TopSeed(usize),
}

/// All permutations of 0..k (k small: 4 for a quad).
fn perms(k: usize) -> Vec<Vec<usize>> {
    let mut out = Vec::new();
    let mut cur: Vec<usize> = Vec::new();
    let mut used = vec![false; k];
    fn go(k: usize, cur: &mut Vec<usize>, used: &mut [bool], out: &mut Vec<Vec<usize>>) {
        if cur.len() == k {
            out.push(cur.clone());
            return;
        }
        for i in 0..k {
            if !used[i] {
                used[i] = true;
                cur.push(i);
                go(k, cur, used, out);
                cur.pop();
                used[i] = false;
            }
        }
    }
    go(k, &mut cur, &mut used, &mut out);
    out
}

/// One laid column of a run in the chosen play order: its board column `col`, and the
/// transient horizontal run it completes when laid (`Some((lo,hi))` board columns, with
/// `col` the new tile), or `None` if it forms no incidental.
#[derive(Clone, Copy)]
struct RunStep {
    col: usize,
    run: Option<(usize, usize)>,
}

/// The highest-scoring SEQUENCE-LEGAL play order for a contiguous descender run, and its
/// rows-8..=14 incidental score. `cols` are the run's board columns (ascending,
/// consecutive); `words[i]` is the board-oriented descender at `cols[i]` (position 0 =
/// spine@row7, position 7 = fill@row14). Simulates every permutation: each laid column
/// completes its maximal contiguous placed run; if that run has width ≥2 it forms a
/// transient word at rows 8..=14 (positions 1..=7) whose new tile is the laid column and
/// whose other cells are reused. A permutation forming any non-CSW21 transient is
/// illegal. Returns None if no permutation is legal. Verticals are scored by the caller.
fn best_run_order(
    prem: &Premiums,
    cols: &[usize],
    words: &[Vec<u8>],
    valid: &dyn Fn(&[u8]) -> bool,
) -> Option<(Vec<RunStep>, u32)> {
    let k = cols.len();
    let mut best: Option<(Vec<RunStep>, u32)> = None;
    for perm in perms(k) {
        let mut placed = vec![false; k];
        let mut steps: Vec<RunStep> = Vec::with_capacity(k);
        let mut score = 0u32;
        let mut ok = true;
        for &idx in &perm {
            placed[idx] = true;
            let mut lo = idx;
            while lo > 0 && placed[lo - 1] {
                lo -= 1;
            }
            let mut hi = idx;
            while hi + 1 < k && placed[hi + 1] {
                hi += 1;
            }
            if hi > lo {
                let reused: Vec<usize> = (lo..=hi).filter(|&j| j != idx).map(|j| j - lo).collect();
                for p in 1..=7usize {
                    let letters: Vec<u8> = (lo..=hi).map(|j| words[j][p]).collect();
                    if !valid(&letters) {
                        ok = false;
                        break;
                    }
                    score += quick_score(prem, 'H', 7 + p, cols[lo], &letters, &reused);
                }
                if !ok {
                    break;
                }
                steps.push(RunStep { col: cols[idx], run: Some((cols[lo], cols[hi])) });
            } else {
                steps.push(RunStep { col: cols[idx], run: None });
            }
        }
        if ok && best.as_ref().map_or(true, |(_, s)| score > *s) {
            best = Some((steps, score));
        }
    }
    best
}

fn main() {
    let prem = Premiums::standard();
    let path = std::env::args().nth(1).unwrap_or_else(|| CSW21.to_string());
    let by_len = load_by_len(&path, &[2, 3, 4, 7, 8, 14, 15]);
    let all = std::fs::read_to_string(&path).expect("read CSW21");
    let lines: Vec<&str> = all.lines().collect();
    let bigrams = Bigrams::from_words(&lines);
    let trigrams = Trigrams::from_words(&lines);
    let tetragrams = Tetragrams::from_words(&lines);
    let bg = bigrams.clone();
    let tg = trigrams.clone();
    let tt = tetragrams.clone();

    let w8 = &by_len[&8];
    let w7set: HashSet<Vec<u8>> = by_len[&7].iter().cloned().collect();
    let w8set: HashSet<Vec<u8>> = w8.iter().cloned().collect();
    let w14set: HashSet<Vec<u8>> = by_len[&14].iter().cloned().collect();
    let w15set: HashSet<Vec<u8>> = by_len[&15].iter().cloned().collect();
    let w2set: HashSet<Vec<u8>> = by_len[&2].iter().cloned().collect();
    let w3set: HashSet<Vec<u8>> = by_len.get(&3).cloned().unwrap_or_default().into_iter().collect();
    let w4set: HashSet<Vec<u8>> = by_len.get(&4).cloned().unwrap_or_default().into_iter().collect();

    // Validity of a transient incidental word by length (2/3/4-letter run).
    let valid = |word: &[u8]| -> bool {
        match word.len() {
            2 => w2set.contains(word),
            3 => w3set.contains(word),
            4 => w4set.contains(word),
            _ => false,
        }
    };

    let mut single_cands: Vec<Vec<Vec<u8>>> = vec![Vec::new(); 26 * 26];
    let mut single_feet: Vec<[bool; 26]> = vec![[false; 26]; 26];
    let mut topseed_by_ends: Vec<Vec<Vec<u8>>> = vec![Vec::new(); 26 * 26];
    for w in w8 {
        single_cands[li(w[7]) * 26 + li(w[0])].push(w.clone());
        single_feet[li(w[7])][li(w[0])] = true;
        topseed_by_ends[li(w[0]) * 26 + li(w[7])].push(w.clone());
    }
    let rev: Vec<Vec<u8>> = w8.iter().map(|w| rev8(w)).collect();
    let slab = Slab::new(&rev, bigrams);
    let tslab = TripleSlab::new(&rev, trigrams.clone());
    let qslab = QuadSlab::new(&rev, tetragrams.clone());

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

    let mut fills = by_len[&15].clone();
    fills.sort_by_key(|f| (std::cmp::Reverse(fill_play_ub(f)), f.clone()));

    let mut finishes: Vec<Vec<u8>> = by_len[&15]
        .iter()
        .filter(|w| (1..=6usize).any(|s| w8set.contains(&w[s..s + 8].to_vec())))
        .cloned()
        .collect();
    finishes.sort_by_key(|w| (std::cmp::Reverse(finish_play_ub(w)), w.clone()));

    let layouts: Vec<Layout> = all_layouts();
    let by_freed = |fr: usize| layouts.iter().filter(|l| l.freed == fr).count();
    eprintln!(
        "fills {}  spines {}  finishes {}  width-4 layouts {} (free col 3: {}, free col 11: {})  top fill UB {}  top finish UB {}",
        fills.len(),
        spines.len(),
        finishes.len(),
        layouts.len(),
        by_freed(3),
        by_freed(11),
        fills.first().map(|f| fill_play_ub(f)).unwrap_or(0),
        finishes.first().map(|w| finish_play_ub(w)).unwrap_or(0),
    );

    let mut feet_cache: HashMap<(u8, u8), HashSet<(u8, u8)>> = HashMap::new();
    let mut tfeet_cache: HashMap<[u8; 3], HashSet<[u8; 3]>> = HashMap::new();
    let mut qfeet_cache: HashMap<[u8; 4], HashSet<[u8; 4]>> = HashMap::new();

    let bag: [i32; 26] = std::array::from_fn(|l| BAG[l] as i32);
    let mut attempts = 0u64;
    let mut closures = 0u64;
    let mut best: Option<(u32, String)> = Some((SEED_BEST, String::new()));

    for (f_i, f) in fills.iter().enumerate() {
        let f_ub = fill_play_ub(f);
        if let Some((bs, _)) = &best {
            let finish_ceiling = finishes.first().map(|w| finish_play_ub(w)).unwrap_or(0);
            if f_ub + finish_ceiling + OTHER12_UB <= *bs {
                eprintln!("B&B stop at fill {}/{} ({}  UB {})", f_i, fills.len(), String::from_utf8_lossy(f), f_ub);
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
            if !lay.triples.iter().all(|t| trigrams.ok(f[t[0]], f[t[1]], f[t[2]])) {
                continue;
            }
            if !lay.quads.iter().all(|q| tetragrams.ok(f[q[0]], f[q[1]], f[q[2]], f[q[3]])) {
                continue;
            }
            if !lay.pairs.iter().all(|&(cl, cr)| bg.ok(f[cl], f[cr])) {
                continue;
            }
            if !lay.singles.iter().all(|&c| single_feet[li(f[c])] != [false; 26]) {
                continue;
            }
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
            let tops_list: Vec<[u8; 3]> = lay.triples.iter().map(|t| [f[t[0]], f[t[1]], f[t[2]]]).collect();
            let tfeet_sets: Vec<HashSet<[u8; 3]>> = tops_list
                .iter()
                .map(|&tops| {
                    tfeet_cache
                        .entry(tops)
                        .or_insert_with(|| tslab.feet_for_top(tops, TRIPLE_BUDGET).into_iter().collect())
                        .clone()
                })
                .collect();
            if tfeet_sets.iter().any(|s| s.is_empty()) {
                continue;
            }
            let qtops_list: Vec<[u8; 4]> = lay.quads.iter().map(|q| [f[q[0]], f[q[1]], f[q[2]], f[q[3]]]).collect();
            let qfeet_sets: Vec<HashSet<[u8; 4]>> = qtops_list
                .iter()
                .map(|&tops| {
                    qfeet_cache
                        .entry(tops)
                        .or_insert_with(|| qslab.feet_for_top(tops, QUAD_BUDGET).into_iter().collect())
                        .clone()
                })
                .collect();
            if qfeet_sets.iter().any(|s| s.is_empty()) {
                continue;
            }

            let mut fill_committed: Hist = [0u8; 26];
            for &col in TW.iter().chain(lay.sep.iter()) {
                fill_committed[li(f[col])] += 1;
            }

            let mut tried = 0usize;
            for (s, _op) in &spines {
                if tried >= MAX_SPINES {
                    break;
                }
                if !lay.pairs.iter().zip(&feet_sets).all(|(&(cl, cr), fs)| fs.contains(&(s[cl], s[cr]))) {
                    continue;
                }
                if !lay
                    .triples
                    .iter()
                    .zip(&tfeet_sets)
                    .all(|(t, fs)| fs.contains(&[s[t[0]], s[t[1]], s[t[2]]]))
                {
                    continue;
                }
                if !lay
                    .quads
                    .iter()
                    .zip(&qfeet_sets)
                    .all(|(q, fs)| fs.contains(&[s[q[0]], s[q[1]], s[q[2]], s[q[3]]]))
                {
                    continue;
                }
                if !lay.singles.iter().all(|&c| single_feet[li(f[c])][li(s[c])]) {
                    continue;
                }
                let mut base_committed = fill_committed;
                for &b in s.iter() {
                    base_committed[li(b)] += 1;
                }
                let base_deficit: i32 = (0..26).map(|l| (base_committed[l] as i32 - bag[l]).max(0)).sum();
                if base_deficit > BLANKS {
                    continue;
                }
                tried += 1;

                let mut pair_prep: Vec<Vec<PrepCand>> = Vec::with_capacity(lay.pairs.len());
                let mut ok = true;
                for &(cl, cr) in &lay.pairs {
                    let mut cs: Vec<PrepCand> = Vec::new();
                    for b in slab.blocks_for_corners(f[cl], f[cr], s[cl], s[cr], CORNER_BUDGET) {
                        let dl = rev8(&b.left);
                        let dr = rev8(&b.right);
                        let free = add(&hist_excl(&dl, 0), &hist_excl(&dr, 0));
                        let sc = quick_score(&prem, 'V', 7, cl, &dl, &[0])
                            + quick_score(&prem, 'V', 7, cr, &dr, &[0]);
                        let mut word = dl;
                        word.extend_from_slice(&dr);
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
                let mut triple_prep: Vec<Vec<PrepCand>> = Vec::with_capacity(lay.triples.len());
                for (ti, t) in lay.triples.iter().enumerate() {
                    let tops = tops_list[ti];
                    let feet = [s[t[0]], s[t[1]], s[t[2]]];
                    let mut cs: Vec<PrepCand> = Vec::new();
                    for b in tslab.blocks_for_corners(tops, feet, TRIPLE_BUDGET) {
                        let d: [Vec<u8>; 3] = [rev8(&b.words[0]), rev8(&b.words[1]), rev8(&b.words[2])];
                        let free = add(&add(&hist_excl(&d[0], 0), &hist_excl(&d[1], 0)), &hist_excl(&d[2], 0));
                        let words = d.to_vec();
                        let verts: u32 = (0..3).map(|i| quick_score(&prem, 'V', 7, t[i], &words[i], &[0])).sum();
                        let inc = best_run_order(&prem, t, &words, &valid).map(|(_, sc)| sc);
                        let inc = match inc {
                            Some(sc) => sc,
                            None => continue,
                        };
                        let mut word = d[0].clone();
                        word.extend_from_slice(&d[1]);
                        word.extend_from_slice(&d[2]);
                        cs.push((verts + inc, word, free));
                    }
                    if cs.is_empty() {
                        ok = false;
                        break;
                    }
                    triple_prep.push(cs);
                }
                if !ok {
                    continue;
                }
                let mut quad_prep: Vec<Vec<PrepCand>> = Vec::with_capacity(lay.quads.len());
                for (qi, q) in lay.quads.iter().enumerate() {
                    let tops = qtops_list[qi];
                    let feet = [s[q[0]], s[q[1]], s[q[2]], s[q[3]]];
                    let mut cs: Vec<PrepCand> = Vec::new();
                    for b in qslab.blocks_for_corners(tops, feet, QUAD_BUDGET) {
                        let d: [Vec<u8>; 4] =
                            [rev8(&b.words[0]), rev8(&b.words[1]), rev8(&b.words[2]), rev8(&b.words[3])];
                        let free = add(
                            &add(&hist_excl(&d[0], 0), &hist_excl(&d[1], 0)),
                            &add(&hist_excl(&d[2], 0), &hist_excl(&d[3], 0)),
                        );
                        let words = d.to_vec();
                        let verts: u32 = (0..4).map(|i| quick_score(&prem, 'V', 7, q[i], &words[i], &[0])).sum();
                        let inc = match best_run_order(&prem, q, &words, &valid) {
                            Some((_, sc)) => sc,
                            None => continue, // no legal play order ⇒ unusable quad block
                        };
                        let mut word = d[0].clone();
                        for col in &d[1..] {
                            word.extend_from_slice(col);
                        }
                        cs.push((verts + inc, word, free));
                    }
                    if cs.is_empty() {
                        ok = false;
                        break;
                    }
                    quad_prep.push(cs);
                }
                if !ok {
                    continue;
                }
                let mut single_prep: Vec<(usize, Vec<PrepCand>)> = Vec::with_capacity(lay.singles.len());
                for &col in &lay.singles {
                    let bucket = &single_cands[li(f[col]) * 26 + li(s[col])];
                    let cs: Vec<PrepCand> = bucket
                        .iter()
                        .map(|word| (quick_score(&prem, 'V', 7, col, word, &[0]), word.clone(), hist_excl(word, 0)))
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
                                    committed[li(w[col])] += 1;
                                }
                            }
                            for col in win.clone() {
                                if col != c {
                                    committed[li(w[col])] += 1;
                                }
                            }
                            let deficit: i32 = (0..26).map(|l| (committed[l] as i32 - bag[l]).max(0)).sum();
                            if deficit > BLANKS {
                                continue;
                            }
                            let blanks_left = BLANKS - deficit;
                            let pool: [i32; 26] = std::array::from_fn(|l| (bag[l] - committed[l] as i32).max(0));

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
                                &triple_prep,
                                &quad_prep,
                                &single_prep,
                                &pool,
                                blanks_left,
                                &topseed_by_ends,
                            ) {
                                let in_dict = |word: &[u8]| -> bool {
                                    match word.len() {
                                        2 => w2set.contains(word),
                                        3 => w3set.contains(word),
                                        4 => w4set.contains(word),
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
                                    score_and_report(&prem, &bg, &tg, &tt, &b, f, s, w, op, c, s_off, lay);
                                if best.as_ref().map_or(true, |(bs, _)| total > *bs) {
                                    eprintln!(
                                        "  best {} (fill {} {}  free {}  sep {:?}  quads {:?}  triples {:?}  pairs {:?}  finish {}  c={} s={})",
                                        total,
                                        String::from_utf8_lossy(f),
                                        f_ub,
                                        lay.freed,
                                        lay.sep,
                                        lay.quads,
                                        lay.triples,
                                        lay.pairs,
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
            println!("NO width-4 (freed-DL) ×27+×9 perfect game beats the bottom-edge record ({})", SEED_BEST);
        }
        Some((total, report)) => {
            println!("{}", report);
            println!("\n=== BEST width-4 ×27+×9 perfect game found: {} (bottom-edge record 2916) ===", total);
        }
        None => unreachable!(),
    }
}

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
    triple_prep: &[Vec<PrepCand>],
    quad_prep: &[Vec<PrepCand>],
    single_prep: &[(usize, Vec<PrepCand>)],
    pool: &[i32; 26],
    blanks_left: i32,
    topseed_by_ends: &[Vec<Vec<u8>>],
) -> Option<Board> {
    let mut meta: Vec<Slot> = Vec::new();
    let mut lists: Vec<Vec<Cand>> = Vec::new();
    let by_score_desc = |cands: &mut Vec<(u32, Cand)>| {
        cands.sort_by(|a, b| b.0.cmp(&a.0).then_with(|| a.1.word.cmp(&b.1.word)));
    };
    let push_slot = |prep: &[PrepCand], slot: Slot, meta: &mut Vec<Slot>, lists: &mut Vec<Vec<Cand>>| -> bool {
        let mut cs: Vec<(u32, Cand)> = prep
            .iter()
            .filter(|(_, _, free)| fits(free, pool, blanks_left))
            .map(|(sc, word, free)| (*sc, Cand { word: word.clone(), free: *free }))
            .collect();
        if cs.is_empty() {
            return false;
        }
        by_score_desc(&mut cs);
        meta.push(slot);
        lists.push(cs.into_iter().map(|(_, c)| c).collect());
        true
    };

    for (pi, prep) in pair_prep.iter().enumerate() {
        if !push_slot(prep, Slot::Pair(pi), &mut meta, &mut lists) {
            return None;
        }
    }
    for (ti, prep) in triple_prep.iter().enumerate() {
        if !push_slot(prep, Slot::Triple(ti), &mut meta, &mut lists) {
            return None;
        }
    }
    for (qi, prep) in quad_prep.iter().enumerate() {
        if !push_slot(prep, Slot::Quad(qi), &mut meta, &mut lists) {
            return None;
        }
    }
    for (col, prep) in single_prep {
        if !push_slot(prep, Slot::Single(*col), &mut meta, &mut lists) {
            return None;
        }
    }
    {
        let bucket = &topseed_by_ends[li(w[c]) * 26 + li(s[c])];
        let mut cs: Vec<(u32, Cand)> = Vec::new();
        for word in bucket {
            let free = hist_excl(word, 7);
            if fits(&free, pool, blanks_left) {
                let sc = quick_score(prem, 'V', 0, c, word, &[7]);
                cs.push((sc, Cand { word: word.clone(), free }));
            }
        }
        if cs.is_empty() {
            return None;
        }
        by_score_desc(&mut cs);
        meta.push(Slot::TopSeed(c));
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
    board.lay('H', 14, 0, f).ok()?; // ×27 fill on the BOTTOM edge
    board.lay('H', 7, 0, &s[..SPINE_LEN]).ok()?;
    for (slot, word) in meta.iter().zip(chosen.iter()) {
        match *slot {
            Slot::Pair(pi) => {
                let (cl, cr) = lay.pairs[pi];
                board.lay('V', 7, cl, &word[0..8]).ok()?;
                board.lay('V', 7, cr, &word[8..16]).ok()?;
            }
            Slot::Triple(ti) => {
                let [c0, c1, c2] = lay.triples[ti];
                board.lay('V', 7, c0, &word[0..8]).ok()?;
                board.lay('V', 7, c1, &word[8..16]).ok()?;
                board.lay('V', 7, c2, &word[16..24]).ok()?;
            }
            Slot::Quad(qi) => {
                let [c0, c1, c2, c3] = lay.quads[qi];
                board.lay('V', 7, c0, &word[0..8]).ok()?;
                board.lay('V', 7, c1, &word[8..16]).ok()?;
                board.lay('V', 7, c2, &word[16..24]).ok()?;
                board.lay('V', 7, c3, &word[24..32]).ok()?;
            }
            Slot::Single(col) => {
                board.lay('V', 7, col, word).ok()?;
            }
            Slot::TopSeed(col) => {
                board.lay('V', 0, col, word).ok()?;
            }
        }
    }
    board.lay('H', 0, s_off, &w[s_off..s_off + 8]).ok()?; // ×3 build (top edge)
    board.lay('H', 0, 0, w).ok()?; // ×9 finish (top edge)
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

/// The plays of a contiguous descender run in its best legal order, read off the board:
/// per laid column, its vertical descender word plus (if it completes a width-≥2 run)
/// the transient rows-8..=14 incidental words. Shares `best_run_order` with the prep
/// scorer so the reported order is exactly the one scored.
fn run_words(
    prem: &Premiums,
    board: &Board,
    cols: &[usize],
    valid: &dyn Fn(&[u8]) -> bool,
    pn: &mut usize,
    out: &mut Vec<(String, Vec<Play>)>,
) {
    let words: Vec<Vec<u8>> = cols
        .iter()
        .map(|&c| (7..15).map(|r| board.letter_at(r, c).unwrap()).collect())
        .collect();
    let (steps, _) = best_run_order(prem, cols, &words, valid).expect("closure-accepted run has a legal order");
    let width = cols.len();
    for step in steps {
        let mut plays = vec![word_at(board, 'V', 7, step.col, 8, vec![0])];
        let tag = match step.run {
            None => format!("desc col {:<2} (width-{} run)", step.col, width),
            Some((lo, hi)) => {
                let len = hi - lo + 1;
                let reused: Vec<usize> = (lo..=hi).filter(|&j| j != step.col).map(|j| j - lo).collect();
                for p in 1..=7usize {
                    plays.push(word_at(board, 'H', 7 + p, lo, len, reused.clone()));
                }
                format!("desc col {:<2} (+7 {}-grams cols {}..{})", step.col, len, lo, hi)
            }
        };
        out.push((format!("P{:<2} {}", pn, tag), plays));
        *pn += 1;
    }
}

#[allow(clippy::too_many_arguments)]
fn all_words(
    prem: &Premiums,
    _bg: &Bigrams,
    valid: &dyn Fn(&[u8]) -> bool,
    board: &Board,
    op: usize,
    c: usize,
    s_off: usize,
    lay: &Layout,
) -> Vec<(String, Vec<Play>)> {
    let mut out: Vec<(String, Vec<Play>)> = Vec::new();
    out.push(("P1  opener".into(), vec![word_at(board, 'H', 7, op, 7, vec![])]));
    out.push((
        "P2  spine ext".into(),
        vec![word_at(board, 'H', 7, 0, SPINE_LEN, (op..op + 7).collect())],
    ));

    let mut pn = 3;
    for &col in &lay.singles {
        out.push((format!("P{:<2} desc col {:<2}", pn, col), vec![word_at(board, 'V', 7, col, 8, vec![0])]));
        pn += 1;
    }
    for &(cl, cr) in &lay.pairs {
        run_words(prem, board, &[cl, cr], valid, &mut pn, &mut out);
    }
    for t in &lay.triples {
        run_words(prem, board, t, valid, &mut pn, &mut out);
    }
    for q in &lay.quads {
        run_words(prem, board, q, valid, &mut pn, &mut out);
    }

    out.push(("P** ×27 FILL".into(), vec![word_at(board, 'H', 14, 0, 15, lay.desc.clone())]));
    out.push((format!("P** top-seed desc col {}", c), vec![word_at(board, 'V', 0, c, 8, vec![7])]));
    out.push((
        format!("P** ×3 build  cols {}..{}", s_off, s_off + 7),
        vec![word_at(board, 'H', 0, s_off, 8, vec![c - s_off])],
    ));
    out.push((
        "P** ×9 FINISH".into(),
        vec![word_at(board, 'H', 0, 0, 15, (s_off..s_off + 8).collect())],
    ));
    out
}

#[allow(clippy::too_many_arguments)]
fn score_and_report(
    prem: &Premiums,
    bg: &Bigrams,
    _tg: &Trigrams,
    _tt: &Tetragrams,
    board: &Board,
    f: &[u8],
    s: &[u8],
    w: &[u8],
    op: usize,
    c: usize,
    s_off: usize,
    lay: &Layout,
) -> (u32, String) {
    let _ = prem;
    let prem = board.premiums();
    // Validity for the play-order reader: 2/3/4-letter transient runs.
    let valid = {
        let lines = std::fs::read_to_string(CSW21).expect("read CSW21");
        let mut s2: HashSet<Vec<u8>> = HashSet::new();
        let mut s3: HashSet<Vec<u8>> = HashSet::new();
        let mut s4: HashSet<Vec<u8>> = HashSet::new();
        for l in lines.lines() {
            match l.len() {
                2 => {
                    s2.insert(l.bytes().collect());
                }
                3 => {
                    s3.insert(l.bytes().collect());
                }
                4 => {
                    s4.insert(l.bytes().collect());
                }
                _ => {}
            }
        }
        move |word: &[u8]| match word.len() {
            2 => s2.contains(word),
            3 => s3.contains(word),
            4 => s4.contains(word),
            _ => false,
        }
    };
    let turns = all_words(prem, bg, &valid, board, op, c, s_off, lay);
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
        "\n=== width-4 bottom-edge ×27+×9 PERFECT GAME — 14 plays, 98 tiles, {} blank(s) ===\n",
        blanks
    ));
    r.push_str(&format!(
        "LAYOUT seps {:?}  freed col {}  quads {:?}  triples {:?}  pairs {:?}  singles {:?}\n",
        lay.sep, lay.freed, lay.quads, lay.triples, lay.pairs, lay.singles
    ));
    r.push_str(&format!("FILL   row 14 : {}  ×27 (TWs {:?}, DL col {} captured / DL col {} freed)\n", sw(f), TW, lay.sep.iter().find(|&&c| c == 3 || c == 11).unwrap(), lay.freed));
    for q in &lay.quads {
        r.push_str(&format!(
            "QUAD   cols {:?} : fill {}{}{}{} (row-14 tetragram gate)\n",
            q, f[q[0]] as char, f[q[1]] as char, f[q[2]] as char, f[q[3]] as char
        ));
    }
    r.push_str(&format!("SPINE  row 7  : {}  opener {} (pos {}..={})\n", sw(s), sw(&s[op..op + 7]), op, op + 6));
    r.push_str(&format!(
        "FINISH row 0  : {}  ×9   build {} (cols {}..{}) seed col {}\n",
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
        r.push_str(&format!("  {:<48} = {}\n", l, v));
    }
    r.push_str(&format!("  {:<48} = {}\n", "14-PLAY PERFECT-GAME TOTAL", total));
    (total, r)
}
