//! Spike: the BOTTOM-EDGE ×27 lever (docs/research/0030). The board has full D4
//! premium symmetry (`premium.rs`), so flipping the ×27 fill from the top edge (row
//! 0) to the bottom edge (row 14) keeps the premium GEOMETRY identical — but words
//! are DIRECTIONAL. A vertical descender reads top-to-bottom, so a vertical flip
//! (row r ↔ 14−r) reverses every descender's letter order:
//!   * Top-×27 (0026–0029): a descender reads [fill@row0 … spine@row7], so it needs
//!     a word with `W[0]=fill`, `W[7]=spine`.
//!   * Bottom-×27 (here): the descender hangs spine(row7)→fill(row14), still read
//!     top-to-bottom, so it needs `W[0]=spine`, `W[7]=fill` — a DIFFERENT dictionary
//!     slice (a word's reversal is rarely a word). The horizontal fill/spine/finish
//!     words are unchanged by a V-flip; only the vertical descenders flip. So the
//!     reachable descenders, triple/pair blocks, spine-compatibilities, and which
//!     fills pass the gates all differ ⇒ possibly a different/better optimum.
//!
//! THE REVERSED-WORD-SLICE TRICK. We reuse the existing `Slab`/`TripleSlab` kernels
//! by feeding them `rev8 = {reverse(w) : w ∈ w8}`. A bottom descender `D` (reads
//! spine→fill, `D[0]=spine`, `D[7]=fill`) has reverse `R=rev(D)` with `R[0]=fill`,
//! `R[7]=spine` — exactly the TOP-×27 shape the kernels expect. For `R` to be a legal
//! placement `D=rev(R)` must be a real CSW21 word ⇒ feed the kernels `rev8` (so `R`
//! ranges over reverses of words). The kernels' guarantees then carry over verbatim:
//!   * Interior validity: reversing both columns maps row r↔7−r, so the SET of
//!     interior incidental rows 1..=6 is unchanged ⇒ the kernel's bigram/trigram
//!     interior validation is identical.
//!   * Fill gate: fill letters = `D[7]` = `R[0]` = the kernel's "tops" ⇒ the existing
//!     `trigrams.ok(f[t0],f[t1],f[t2])` top-trigram gate is byte-for-byte correct.
//!   * Foot = spine: `R[7]=D[0]=spine` ⇒ existing feet-vs-spine matching is correct.
//!   * Free histogram: `hist_excl(D,0)` (exclude the spine endpoint) = `hist_excl(R,7)`
//!     as multisets ⇒ free-tile bookkeeping is unchanged in magnitude.
//! What changes is only the BOARD GEOMETRY: lay `D=rev(R)` vertically at rows 7..=14
//! (reused position 0 = spine), the fill at row 14, the ×9 finish at row 0, the ×9
//! seed descender at rows 0..=7 (a TOP descender now, reused position 7 = spine), and
//! the horizontal incidental rows mirror from 0..=6 to **8..=14** (row 14 = the new
//! fill transient). Singles/seed buckets re-key to the mirrored endpoints.
//!
//! Carries Lever 1 (research/0029): each Descender triple is scored in its best
//! FEASIBLE play order — outer-first (7 trigrams), left-to-right (the seven (c0,c1)
//! bigrams + the trigrams), right-to-left (the (c1,c2) bigrams) — now at rows 8..=14
//! via `x27::pair_rows_ok_bottom`. Seeds the B&B at the top-edge record **2867** and
//! reports only games that BEAT it. Honest outcome: bottom-×27 might win or be a
//! clean negative ("a different slice but tops out ≤2867") — either is publishable.
//! Run: cargo run --release --bin spike_x27_bottom [CSW21_path] [min_triples]

use scrabble_support::board::{place_blanks, Board, Play, TileId};
use scrabble_support::fill_closure::{solve_budget, Cand};
use scrabble_support::premium::Premiums;
use scrabble_support::words::{li, WordList, BAG, VALUES};
use scrabble_support::x27::{pair_rows_ok_bottom, Bigrams, Slab, TripleSlab, Trigrams};
use std::collections::{HashMap, HashSet};

const CSW21: &str = "/Users/mtirard/Developer/scrabble/CSW21.txt";
const TW: [usize; 3] = [0, 7, 14];
const SPINE_LEN: usize = 14;
const BLANKS: i32 = 2;

const CORNER_BUDGET: u64 = 400_000;
const SOLVE_BUDGET: u64 = 300_000;
const TRIPLE_BUDGET: u64 = 2_000_000;
const MAX_SPINES: usize = 250;
/// Seeded at the top-edge record (research/0029) so the B&B prunes from attempt one
/// and the spike reports only bottom-×27 games that BEAT 2867 — surfacing whether
/// the directional-word asymmetry yields a higher optimum on the bottom edge.
const SEED_BEST: u32 = 2867;
const MAX_FINISHES: usize = 30_000;
/// Heuristic UB on the 12 non-fill, non-finish plays (kept ≥ achievable). Matches
/// 0029's value; the bottom edge has the same incidental structure (≤two triples,
/// each up to +7 bigrams) so the achievable other-12 total is the same magnitude.
const OTHER12_UB: u32 = 1350;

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

/// One separator layout: the 4 separator columns (incl. 3 and 11), the descender
/// pairs, 0..=2 descender triples (each 3 consecutive top columns), and the single
/// top columns. The 8 top columns are exactly pairs∪triples∪singles. (Geometry is
/// column-only, hence V-flip invariant — identical to the top-edge spike.)
#[derive(Clone)]
struct Layout {
    sep: Vec<usize>,
    pairs: Vec<(usize, usize)>,
    triples: Vec<[usize; 3]>,
    singles: Vec<usize>,
    desc: Vec<usize>,
}

/// Derive a layout from a 4-element separator set (must contain 3 and 11): scan
/// each half for maximal runs of consecutive top columns; 1→single, 2→pair,
/// 3→triple. Reject any run ≥4 (impossible while {3,11}⊆sep, but guarded).
fn derive_layout(sep: &[usize]) -> Option<Layout> {
    let sset: HashSet<usize> = sep.iter().copied().collect();
    let mut pairs = Vec::new();
    let mut triples: Vec<[usize; 3]> = Vec::new();
    let mut singles = Vec::new();
    for half in [[1usize, 2, 3, 4, 5, 6], [8, 9, 10, 11, 12, 13]] {
        let mut run: Vec<usize> = Vec::new();
        let mut flush = |run: &mut Vec<usize>| -> Option<()> {
            match run.len() {
                0 => {}
                1 => singles.push(run[0]),
                2 => pairs.push((run[0], run[1])),
                3 => triples.push([run[0], run[1], run[2]]),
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
        .chain(singles.iter().copied())
        .collect();
    desc.sort_unstable();
    Some(Layout { sep, pairs, triples, singles, desc })
}

/// All separator placements {3, 11} + 2 free among the other 10 non-TW columns
/// (C(10,2) = 45), each derived to its pair/triple/single partition.
fn all_layouts() -> Vec<Layout> {
    let elig: Vec<usize> = vec![1, 2, 4, 5, 6, 8, 9, 10, 12, 13];
    let mut v = Vec::new();
    for i in 0..elig.len() {
        for j in (i + 1)..elig.len() {
            if let Some(lay) = derive_layout(&[3, 11, elig[i], elig[j]]) {
                v.push(lay);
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
    Pair(usize),    // index into layout.pairs
    Triple(usize),  // index into layout.triples
    Single(usize),  // column
    TopSeed(usize), // the row-0 (×9 finish) seed descender column c
}

fn main() {
    let prem = Premiums::standard();
    let path = std::env::args().nth(1).unwrap_or_else(|| CSW21.to_string());
    let by_len = load_by_len(&path, &[2, 3, 7, 8, 14, 15]);
    let all = std::fs::read_to_string(&path).expect("read CSW21");
    let lines: Vec<&str> = all.lines().collect();
    let bigrams = Bigrams::from_words(&lines);
    let trigrams = Trigrams::from_words(&lines);
    let bg = bigrams.clone();

    let w8 = &by_len[&8];
    let w7set: HashSet<Vec<u8>> = by_len[&7].iter().cloned().collect();
    let w8set: HashSet<Vec<u8>> = w8.iter().cloned().collect();
    let w14set: HashSet<Vec<u8>> = by_len[&14].iter().cloned().collect();
    let w15set: HashSet<Vec<u8>> = by_len[&15].iter().cloned().collect();
    let w2set: HashSet<Vec<u8>> = by_len[&2].iter().cloned().collect();
    let w3set: HashSet<Vec<u8>> = by_len.get(&3).cloned().unwrap_or_default().into_iter().collect();

    // Bottom singles are real descenders D (D[0]=spine, D[7]=fill), keyed by
    // (fill, spine) so the gate index [f[col]][s[col]] is unchanged from the top
    // spike. The TOP-SEED descender E (E[0]=finish@row0, E[7]=spine@row7) is keyed
    // by (finish, spine). Both store the board-oriented word directly (no reverse —
    // a single descender has no interior gate, so any real word with the right
    // endpoints is admissible; reversing could yield a non-word).
    let mut single_cands: Vec<Vec<Vec<u8>>> = vec![Vec::new(); 26 * 26];
    let mut single_feet: Vec<[bool; 26]> = vec![[false; 26]; 26];
    let mut topseed_by_ends: Vec<Vec<Vec<u8>>> = vec![Vec::new(); 26 * 26];
    for w in w8 {
        single_cands[li(w[7]) * 26 + li(w[0])].push(w.clone()); // [fill][spine]
        single_feet[li(w[7])][li(w[0])] = true;
        topseed_by_ends[li(w[0]) * 26 + li(w[7])].push(w.clone()); // [finish][spine]
    }
    // Pair/triple kernels over the REVERSED word slice (see file header): a kernel
    // word R has R[0]=fill, R[7]=spine; the placed descender is D=rev(R).
    let rev: Vec<Vec<u8>> = w8.iter().map(|w| rev8(w)).collect();
    let slab = Slab::new(&rev, bigrams);
    let tslab = TripleSlab::new(&rev, trigrams.clone());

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

    // Optional 2nd arg: minimum #triples a layout must have to be swept (default 0
    // = full sweep). The bottom edge is a DIFFERENT slice from the top, so unlike
    // 0029 we do NOT assume 0-triple layouts top out below the seed — sweep all.
    let min_triples: usize = std::env::args().nth(2).and_then(|a| a.parse().ok()).unwrap_or(0);
    let layouts: Vec<Layout> = all_layouts().into_iter().filter(|l| l.triples.len() >= min_triples).collect();
    let two_triple = layouts.iter().filter(|l| l.triples.len() == 2).count();
    let one_triple = layouts.iter().filter(|l| l.triples.len() == 1).count();
    let no_triple = layouts.iter().filter(|l| l.triples.is_empty()).count();
    eprintln!(
        "fills {}  spines {}  finishes {}  layouts {} (0-tri {}, 1-tri {}, 2-tri {})  top fill UB {}  top finish UB {}",
        fills.len(),
        spines.len(),
        finishes.len(),
        layouts.len(),
        no_triple,
        one_triple,
        two_triple,
        fills.first().map(|f| fill_play_ub(f)).unwrap_or(0),
        finishes.first().map(|w| finish_play_ub(w)).unwrap_or(0),
    );

    let mut feet_cache: HashMap<(u8, u8), HashSet<(u8, u8)>> = HashMap::new();
    let mut tfeet_cache: HashMap<[u8; 3], HashSet<[u8; 3]>> = HashMap::new();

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
            // fill (row-14) trigram gate on every triple, bigram gate on every pair.
            // The fill letters are the descender FEET (D[7], row 14) = the kernel's
            // tops (R[0]) ⇒ same gate on `f` indexed by column as the top spike.
            if !lay.triples.iter().all(|t| trigrams.ok(f[t[0]], f[t[1]], f[t[2]])) {
                continue;
            }
            if !lay.pairs.iter().all(|&(cl, cr)| bg.ok(f[cl], f[cr])) {
                continue;
            }
            if !lay.singles.iter().all(|&c| single_feet[li(f[c])] != [false; 26]) {
                continue;
            }
            // The kernel (over rev8) takes the fill letters as "tops" and returns the
            // reachable spine feet — exactly the bottom geometry's (fill→spine) map.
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

                // Pair prep: the kernel block words are R (fill→spine); reverse each
                // to the board-oriented descender D=rev(R) (spine→fill) for placement.
                // Free tiles exclude the spine endpoint D[0]; vertical score is the
                // V word at rows 7..=14 reusing position 0 (spine).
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
                        let sc = triple_greedy_score(&prem, &bg, *t, &d);
                        let mut word = d[0].clone();
                        word.extend_from_slice(&d[1]);
                        word.extend_from_slice(&d[2]);
                        cs.push((sc, word, free));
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
                                &single_prep,
                                &pool,
                                blanks_left,
                                &topseed_by_ends,
                            ) {
                                let in_dict = |word: &[u8]| -> bool {
                                    match word.len() {
                                        2 => w2set.contains(word),
                                        3 => w3set.contains(word),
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
                                let (total, report) = score_and_report(&bg, &b, f, s, w, op, c, s_off, lay);
                                if best.as_ref().map_or(true, |(bs, _)| total > *bs) {
                                    eprintln!(
                                        "  best {} (fill {} {}  sep {:?}  triples {:?}  pairs {:?}  finish {}  c={} s={})",
                                        total,
                                        String::from_utf8_lossy(f),
                                        f_ub,
                                        lay.sep,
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
            println!("NO bottom-edge ×27+×9 perfect game beats the top-edge record ({})", SEED_BEST);
        }
        Some((total, report)) => {
            println!("{}", report);
            println!("\n=== BEST bottom-edge ×27+×9 perfect game found: {} (top-edge record 2867) ===", total);
        }
        None => unreachable!(),
    }
}

/// Play-order tag for a triple: 0 = outer-first (trigrams only), 1 = left-to-right
/// (the (c0,c1) bigrams then the trigrams), 2 = right-to-left (the (c1,c2) bigrams
/// then the trigrams). Identical to the top-edge spike — only the row range the
/// incidentals occupy changes (8..=14 here vs 0..=6 there).
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
enum TripleOrder {
    OuterFirst,
    LeftToRight,
    RightToLeft,
}

/// The total rows-8..=14 horizontal *incidental* score of a BOTTOM triple in a given
/// play order, given its three board-oriented descender words D (spine→fill, so the
/// incidental at board row 7+p reads the descenders' position p). Outer-first: 7
/// trigrams (middle the last-laid tile). Left-to-right: 7 (c0,c1) bigrams (new tile
/// c1) + 7 trigrams (new tile c2). Right-to-left: 7 (c1,c2) bigrams (new tile c1) + 7
/// trigrams (new tile c0). Rows 8..=13 are interiors; row 14 (position 7) is the fill
/// transient. The vertical descenders score the same in every order.
fn order_incidental(prem: &Premiums, tri: [usize; 3], words: &[Vec<u8>; 3], ord: TripleOrder) -> u32 {
    let [c0, c1, _c2] = tri;
    let tri3 = |reused: &[usize]| -> u32 {
        (1..=7)
            .map(|p| quick_score(prem, 'H', 7 + p, c0, &[words[0][p], words[1][p], words[2][p]], reused))
            .sum()
    };
    match ord {
        TripleOrder::OuterFirst => tri3(&[0, 2]),
        TripleOrder::LeftToRight => {
            let big: u32 = (1..=7)
                .map(|p| quick_score(prem, 'H', 7 + p, c0, &[words[0][p], words[1][p]], &[0]))
                .sum();
            big + tri3(&[0, 1])
        }
        TripleOrder::RightToLeft => {
            let big: u32 = (1..=7)
                .map(|p| quick_score(prem, 'H', 7 + p, c1, &[words[1][p], words[2][p]], &[1]))
                .sum();
            big + tri3(&[1, 2])
        }
    }
}

/// The highest-scoring FEASIBLE play order for a bottom triple and its incidental
/// score. Outer-first is always feasible (its trigrams are guaranteed by the
/// `TripleSlab` over rev8 + the fill-row-14 trigram gate). Left-to-right needs its
/// (c0,c1) column pair to be a valid bigram at every board row 8..=14
/// (`pair_rows_ok_bottom`, including the row-14 fill transient = position 7),
/// right-to-left its (c1,c2) pair.
fn triple_best_order(
    prem: &Premiums,
    bg: &Bigrams,
    tri: [usize; 3],
    words: &[Vec<u8>; 3],
) -> (TripleOrder, u32) {
    let mut best = (TripleOrder::OuterFirst, order_incidental(prem, tri, words, TripleOrder::OuterFirst));
    if pair_rows_ok_bottom(&words[0], &words[1], bg) {
        let sc = order_incidental(prem, tri, words, TripleOrder::LeftToRight);
        if sc > best.1 {
            best = (TripleOrder::LeftToRight, sc);
        }
    }
    if pair_rows_ok_bottom(&words[1], &words[2], bg) {
        let sc = order_incidental(prem, tri, words, TripleOrder::RightToLeft);
        if sc > best.1 {
            best = (TripleOrder::RightToLeft, sc);
        }
    }
    best
}

/// Greedy ordering score for a bottom triple block: the 3 vertical descenders (rows
/// 7..=14, reused position 0 = spine) plus the best feasible play order's rows-8..=14
/// horizontal incidentals. Orders closure candidates only.
fn triple_greedy_score(prem: &Premiums, bg: &Bigrams, tri: [usize; 3], words: &[Vec<u8>; 3]) -> u32 {
    let [c0, c1, c2] = tri;
    let verts = quick_score(prem, 'V', 7, c0, &words[0], &[0])
        + quick_score(prem, 'V', 7, c1, &words[1], &[0])
        + quick_score(prem, 'V', 7, c2, &words[2], &[0]);
    verts + triple_best_order(prem, bg, tri, words).1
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
    for (col, prep) in single_prep {
        if !push_slot(prep, Slot::Single(*col), &mut meta, &mut lists) {
            return None;
        }
    }
    {
        // Top-seed descender E (rows 0..=7, reused position 7 = spine): E[0]=finish
        // (row 0, =w[c]), E[7]=spine (=s[c]). Free tiles exclude the spine endpoint.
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

/// Every scoreable word on the realised BOTTOM-edge board, in turn order: opener,
/// spine ext, singles, pairs (left plain + right with rows-8..=14 2-letter
/// incidentals), each TRIPLE in its best feasible play order (outer-first ⇒ 7
/// trigrams; left-to-right ⇒ 7 (c0,c1) bigrams then 7 trigrams; right-to-left ⇒ 7
/// (c1,c2) bigrams then 7 trigrams) at rows 8..=14, the ×27 fill (row 14), then the
/// row-0 finish edge. The descenders hang rows 7..=14 (reused position 0 = spine);
/// the ×9 seed is a TOP descender at rows 0..=7 (reused position 7 = spine).
fn all_words(prem: &Premiums, bg: &Bigrams, board: &Board, op: usize, c: usize, s_off: usize, lay: &Layout) -> Vec<(String, Vec<Play>)> {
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
        out.push((format!("P{:<2} desc col {:<2}", pn, cl), vec![word_at(board, 'V', 7, cl, 8, vec![0])]));
        pn += 1;
        let mut words = vec![word_at(board, 'V', 7, cr, 8, vec![0])];
        for p in 1..=7 {
            words.push(word_at(board, 'H', 7 + p, cl, 2, vec![0]));
        }
        out.push((format!("P{:<2} desc col {:<2} (+incidentals)", pn, cr), words));
        pn += 1;
    }
    for &[c0, c1, c2] in &lay.triples {
        let tw: [Vec<u8>; 3] = [
            (7..15).map(|r| board.letter_at(r, c0).unwrap()).collect(),
            (7..15).map(|r| board.letter_at(r, c1).unwrap()).collect(),
            (7..15).map(|r| board.letter_at(r, c2).unwrap()).collect(),
        ];
        let (ord, _) = triple_best_order(prem, bg, [c0, c1, c2], &tw);
        match ord {
            TripleOrder::OuterFirst => {
                // c0, c2 (no incidentals), then middle c1 forms the 7 trigrams.
                out.push((format!("P{:<2} desc col {:<2} (triple outer-first)", pn, c0), vec![word_at(board, 'V', 7, c0, 8, vec![0])]));
                pn += 1;
                out.push((format!("P{:<2} desc col {:<2} (triple outer-first)", pn, c2), vec![word_at(board, 'V', 7, c2, 8, vec![0])]));
                pn += 1;
                let mut words = vec![word_at(board, 'V', 7, c1, 8, vec![0])];
                for p in 1..=7 {
                    words.push(word_at(board, 'H', 7 + p, c0, 3, vec![0, 2]));
                }
                out.push((format!("P{:<2} desc col {:<2} (triple middle +7 trigrams)", pn, c1), words));
                pn += 1;
            }
            TripleOrder::LeftToRight => {
                // c0 (no incidentals), c1 forms the 7 (c0,c1) bigrams, c2 the 7 trigrams.
                out.push((format!("P{:<2} desc col {:<2} (triple L→R first)", pn, c0), vec![word_at(board, 'V', 7, c0, 8, vec![0])]));
                pn += 1;
                let mut mid = vec![word_at(board, 'V', 7, c1, 8, vec![0])];
                for p in 1..=7 {
                    mid.push(word_at(board, 'H', 7 + p, c0, 2, vec![0]));
                }
                out.push((format!("P{:<2} desc col {:<2} (triple mid +7 bigrams {},{})", pn, c1, c0, c1), mid));
                pn += 1;
                let mut last = vec![word_at(board, 'V', 7, c2, 8, vec![0])];
                for p in 1..=7 {
                    last.push(word_at(board, 'H', 7 + p, c0, 3, vec![0, 1]));
                }
                out.push((format!("P{:<2} desc col {:<2} (triple last +7 trigrams)", pn, c2), last));
                pn += 1;
            }
            TripleOrder::RightToLeft => {
                // c2 (no incidentals), c1 forms the 7 (c1,c2) bigrams, c0 the 7 trigrams.
                out.push((format!("P{:<2} desc col {:<2} (triple R→L first)", pn, c2), vec![word_at(board, 'V', 7, c2, 8, vec![0])]));
                pn += 1;
                let mut mid = vec![word_at(board, 'V', 7, c1, 8, vec![0])];
                for p in 1..=7 {
                    mid.push(word_at(board, 'H', 7 + p, c1, 2, vec![1]));
                }
                out.push((format!("P{:<2} desc col {:<2} (triple mid +7 bigrams {},{})", pn, c1, c1, c2), mid));
                pn += 1;
                let mut last = vec![word_at(board, 'V', 7, c0, 8, vec![0])];
                for p in 1..=7 {
                    last.push(word_at(board, 'H', 7 + p, c0, 3, vec![1, 2]));
                }
                out.push((format!("P{:<2} desc col {:<2} (triple last +7 trigrams)", pn, c0), last));
                pn += 1;
            }
        }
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
    bg: &Bigrams,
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
    let turns = all_words(prem, bg, board, op, c, s_off, lay);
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
    // End-of-game rack bonus: laying the 98th tile empties our rack, so we add the
    // face value of the two tiles left on the opponent's rack — exactly BAG minus
    // the placed letters (a placed blank scores 0, so leaving both blanks unplaced
    // would forfeit this term). Vanilla single-count, no doubling.
    let rack = board.rack_bonus(&blanked);
    total += rack;
    lines.push(("END-GAME RACK BONUS (unplaced opp. tiles)".to_string(), rack));

    let mut r = String::new();
    let blanks: usize = blanked.len();
    r.push_str(&format!(
        "\n=== bottom-edge ×27+×9 PERFECT GAME — 14 plays, 98 tiles, {} blank(s) ===\n",
        blanks
    ));
    r.push_str(&format!(
        "LAYOUT seps {:?}  triple {:?}  pairs {:?}  singles {:?}\n",
        lay.sep,
        lay.triples,
        lay.pairs,
        lay.singles
    ));
    r.push_str(&format!("FILL   row 14 : {}  ×27 (TWs {:?}, DLs cols 3,11 fill-new)\n", sw(f), TW));
    for t in &lay.triples {
        let [c0, c1, c2] = *t;
        let tw: [Vec<u8>; 3] = [
            (7..15).map(|rr| board.letter_at(rr, c0).unwrap()).collect(),
            (7..15).map(|rr| board.letter_at(rr, c1).unwrap()).collect(),
            (7..15).map(|rr| board.letter_at(rr, c2).unwrap()).collect(),
        ];
        let (ord, _) = triple_best_order(prem, bg, *t, &tw);
        // ORDER tag + the transient gates the oracle must re-check for this triple:
        // the row-14 fill trigram always; plus, for a bigram order, that column
        // pair's rows 8..=14 bigrams.
        let gate = match ord {
            TripleOrder::OuterFirst => "trigrams only (row-14 trigram + 6 interior)".to_string(),
            TripleOrder::LeftToRight => format!("+ (c0,c1)=({},{}) bigrams rows 8..14", c0, c1),
            TripleOrder::RightToLeft => format!("+ (c1,c2)=({},{}) bigrams rows 8..14", c1, c2),
        };
        r.push_str(&format!(
            "TRIPLE cols {:?} : fill {}{}{} (row-14 trigram gate)  ORDER {:?}  {}\n",
            t, f[t[0]] as char, f[t[1]] as char, f[t[2]] as char, ord, gate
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
        r.push_str(&format!("  {:<44} = {}\n", l, v));
    }
    r.push_str(&format!("  {:<44} = {}\n", "14-PLAY PERFECT-GAME TOTAL", total));
    (total, r)
}
