//! Spike: a 3-wide descender TRIPLE in the ×27 perfect game (docs/research/0027).
//! Extends the 0026 layout-freeing maximiser (`spike_x27_layout.rs`) with the
//! ADR-0007-deferred 3-wide block kernel. A TRIPLE is three CONSECUTIVE top
//! columns whose every interior row (1..=6) is a valid 3-letter CSW21 word; it
//! scores 3-letter **Incidental words** instead of the 2-letter ones a Descender
//! pair forms — more points, and it can straddle the interior letter premiums
//! (TL at (1,5)/(5,5), DL at (2,6)/(6,6) for a {4,5,6} triple).
//!
//! WHY IT OPENS NEW LAYOUTS. 0026 needed BOTH halves to have a 2nd separator to
//! avoid any 3-run of tops ({3,x} left, {11,y} right, x∈{4,5,6}, y∈{8,9,10}). A
//! triple ABSORBS a freed separator: with the left run {4,5,6} deliberately kept
//! as a triple, the left needs only one separator (col 3), and the freed slot lets
//! the right break into singles — e.g. sep {3,9,11,13}: left = pair (1,2) + triple
//! (4,5,6), right = singles {8,10,12}. Still 8 tops / 4 separators / {3,11}⊆sep,
//! tile budget unchanged (a triple is still 3 vertical descenders, just coupled).
//!
//! THE ROW-0 TRIGRAM GATE (the dominant risk). The middle descender of the triple
//! is laid LAST (OUTER-FIRST order: cols c0, c2, then c1); the two OUTER columns
//! are non-adjacent so they form no mutual incidental, and the middle completes
//! all six interior rows at once — only TRIGRAMS must be valid, never bigrams. But
//! the middle play also forms the triple's ROW-0 run transiently from the descender
//! TOPS (= the fill's letters at the triple columns), before the ×27 fill exists.
//! So the FILL's three letters at the triple columns must themselves form a valid
//! CSW21 trigram. (Triage, docs/research/0027: the top left-triple-gated fill is
//! DEMYTHOLOGIZING, generalized UB 1373 — ABOVE the 0026 champion's 1346, so the
//! gate forfeits no fill value on the left; tops THO have 3883 reachable feet.)
//!
//! SEARCH (as 0026): fills by descending generalized fill-UB with B&B; for each
//! fill, each compatible triple layout (pair gate, triple row-0 trigram gate,
//! single feet, pair/triple feet block-reachable); each compatible spine; finishes
//! by ×9-UB; bottom col c ∈ sep; build offset. The whole closure (pair + triple +
//! singles + bottom descender) is re-solved per attempt against the leftover bag.
//! The expensive block enumeration (pair `blocks_for_corners`, triple
//! `blocks_for_corners`) is hoisted to ONCE per spine; `best` is seeded so the B&B
//! prunes from attempt one.
//! Run: cargo run --release --bin spike_x27_triple [CSW21_path]

use scrabble_support::board::{place_blanks, Board, Play, TileId};
use scrabble_support::fill_closure::{solve_budget, Cand};
use scrabble_support::premium::Premiums;
use scrabble_support::words::{li, WordList, BAG, VALUES};
use scrabble_support::x27::{Bigrams, Slab, TripleSlab, Trigrams};
use std::collections::{HashMap, HashSet};

const CSW21: &str = "/Users/mtirard/Developer/scrabble/CSW21.txt";
const TW: [usize; 3] = [0, 7, 14];
const SPINE_LEN: usize = 14;
const BLANKS: i32 = 2;

const CORNER_BUDGET: u64 = 400_000;
/// Per-attempt exact-cover budget (cf. 0026). Heuristic: a closure either appears
/// quickly or we abandon it. Raise for completeness, lower for speed.
const SOLVE_BUDGET: u64 = 300_000;
/// DFS-node budget for the (heavier) 3-wide block enumeration.
const TRIPLE_BUDGET: u64 = 2_000_000;
/// Compatible spines tried per (fill, layout).
const MAX_SPINES: usize = 250;
/// `best` is seeded so the B&B prunes from attempt one. Set BELOW the 0026 record
/// (2783) so the spike SURFACES the best triple game even if it falls a little
/// short — the point is to MEASURE the triple lever, not just beat the record.
const SEED_BEST: u32 = 2600;
/// Finishes tried per spine, swept in descending ×9 UB with B&B.
const MAX_FINISHES: usize = 30_000;
/// Heuristic UB on the 12 plays that are NEITHER the ×27 fill NOR the ×9 finish.
/// Bumped above 0026's 1150 because a triple's 3-letter incidentals add to this
/// term; kept an UPPER bound so the B&B never prunes a reachable game.
const OTHER12_UB: u32 = 1250;

type Hist = [u8; 26];
/// A pool-independent prepared closure candidate: (greedy score, word, free hist).
/// For a pair the word is the 16-byte left|right; for a triple the 24-byte
/// c0|c1|c2; for a single the bare 8-byte descender.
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
/// pairs, the (optional) descender triple of 3 consecutive top columns, and the
/// single top columns. The 8 top columns are exactly pairs∪triple∪singles.
#[derive(Clone)]
struct Layout {
    sep: Vec<usize>,
    pairs: Vec<(usize, usize)>,
    triple: Option<[usize; 3]>,
    singles: Vec<usize>,
    desc: Vec<usize>,
}

/// Derive a layout from a 4-element separator set (must contain 3 and 11): scan
/// each half {1..6}/{8..13} for maximal runs of consecutive top columns; a run of
/// 1 is a single, 2 a pair, 3 the triple. Reject (return None) any run ≥4 (no
/// kernel) or a second run of 3 (only one triple kernel here).
fn derive_layout(sep: &[usize]) -> Option<Layout> {
    let sset: HashSet<usize> = sep.iter().copied().collect();
    let mut pairs = Vec::new();
    let mut singles = Vec::new();
    let mut triple: Option<[usize; 3]> = None;
    for half in [[1usize, 2, 3, 4, 5, 6], [8, 9, 10, 11, 12, 13]] {
        let mut run: Vec<usize> = Vec::new();
        let mut flush = |run: &mut Vec<usize>| -> Option<()> {
            match run.len() {
                0 => {}
                1 => singles.push(run[0]),
                2 => pairs.push((run[0], run[1])),
                3 => {
                    if triple.is_some() {
                        return None; // a second triple needs a 2nd kernel
                    }
                    triple = Some([run[0], run[1], run[2]]);
                }
                _ => return None, // run ≥4: no block kernel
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
        .chain(triple.iter().flatten().copied())
        .chain(singles.iter().copied())
        .collect();
    desc.sort_unstable();
    Some(Layout { sep, pairs, triple, singles, desc })
}

/// All triple-bearing layouts: separator sets {3, 11, p, q} with p<q drawn from
/// the other top-eligible columns, that derive to a layout with exactly one
/// triple. (The no-triple layouts are 0026's domain — `spike_x27_layout.rs`.)
fn triple_layouts() -> Vec<Layout> {
    let elig: Vec<usize> = vec![1, 2, 4, 5, 6, 8, 9, 10, 12, 13];
    let mut v = Vec::new();
    for i in 0..elig.len() {
        for j in (i + 1)..elig.len() {
            let sep = vec![3, 11, elig[i], elig[j]];
            if let Some(lay) = derive_layout(&sep) {
                if lay.triple.is_some() {
                    v.push(lay);
                }
            }
        }
    }
    v
}

/// Generalized fill UB: both DLs (cols 3, 11) sit on fill-NEW tiles in every layout
/// here, so each doubles its letter before the ×27. A true UB on the realised fill.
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

/// Valid build offsets for finish `w` and descender col `c`.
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
    Triple,         // the layout's triple (one per layout)
    Single(usize),  // column
    Bottom(usize),  // the row-14 descender column c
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

    let mut single_cands: Vec<Vec<Vec<u8>>> = vec![Vec::new(); 26 * 26];
    let mut single_feet: Vec<[bool; 26]> = vec![[false; 26]; 26];
    let mut bottom_by_ends: Vec<Vec<Vec<u8>>> = vec![Vec::new(); 26 * 26];
    for w in w8 {
        single_cands[li(w[0]) * 26 + li(w[7])].push(w.clone());
        single_feet[li(w[0])][li(w[7])] = true;
        bottom_by_ends[li(w[0]) * 26 + li(w[7])].push(w.clone());
    }
    let slab = Slab::new(w8, bigrams);
    let tslab = TripleSlab::new(w8, trigrams.clone());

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

    let layouts = triple_layouts();
    eprintln!(
        "fills {}  spines(with opener) {}  finishes(with build) {}  triple-layouts {}  top fill UB {}  top finish UB {}",
        fills.len(),
        spines.len(),
        finishes.len(),
        layouts.len(),
        fills.first().map(|f| fill_play_ub(f)).unwrap_or(0),
        finishes.first().map(|w| finish_play_ub(w)).unwrap_or(0),
    );
    for lay in &layouts {
        eprintln!(
            "  layout sep {:?}  triple {:?}  pairs {:?}  singles {:?}",
            lay.sep, lay.triple, lay.pairs, lay.singles
        );
    }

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
            let tri = lay.triple.unwrap();
            // row-0 trigram gate on the fill (the dominant transient risk).
            if !trigrams.ok(f[tri[0]], f[tri[1]], f[tri[2]]) {
                continue;
            }
            // row-0 pair-top gate (every pair the layout creates).
            if !lay.pairs.iter().all(|&(cl, cr)| bg.ok(f[cl], f[cr])) {
                continue;
            }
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
            // triple feet set (cached by top trigram).
            let tops = [f[tri[0]], f[tri[1]], f[tri[2]]];
            let tfeet = tfeet_cache
                .entry(tops)
                .or_insert_with(|| tslab.feet_for_top(tops, TRIPLE_BUDGET).into_iter().collect())
                .clone();
            if tfeet.is_empty() {
                continue;
            }

            // fill-new committed tiles: row 0 at TW ∪ sep.
            let mut fill_committed: Hist = [0u8; 26];
            for &col in TW.iter().chain(lay.sep.iter()) {
                fill_committed[li(f[col])] += 1;
            }

            let mut tried = 0usize;
            for (s, _op) in &spines {
                if tried >= MAX_SPINES {
                    break;
                }
                if !lay
                    .pairs
                    .iter()
                    .zip(&feet_sets)
                    .all(|(&(cl, cr), fs)| fs.contains(&(s[cl], s[cr])))
                {
                    continue;
                }
                if !tfeet.contains(&[s[tri[0]], s[tri[1]], s[tri[2]]]) {
                    continue;
                }
                if !lay.singles.iter().all(|&c| single_feet[li(f[c])][li(s[c])]) {
                    continue;
                }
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

                // Hoist the expensive block enumeration ONCE per spine.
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
                // the triple block list (24-byte c0|c1|c2 words; free excludes 3 feet).
                let triple_prep: Vec<PrepCand> = {
                    let feet = [s[tri[0]], s[tri[1]], s[tri[2]]];
                    let mut cs: Vec<PrepCand> = Vec::new();
                    for b in tslab.blocks_for_corners(tops, feet, TRIPLE_BUDGET) {
                        let free = add(
                            &add(&hist_excl(&b.words[0], 7), &hist_excl(&b.words[1], 7)),
                            &hist_excl(&b.words[2], 7),
                        );
                        let sc = triple_greedy_score(&prem, tri, &b.words);
                        let mut word = b.words[0].clone();
                        word.extend_from_slice(&b.words[1]);
                        word.extend_from_slice(&b.words[2]);
                        cs.push((sc, word, free));
                    }
                    cs
                };
                if triple_prep.is_empty() {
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
                                &triple_prep,
                                &single_prep,
                                &pool,
                                blanks_left,
                                &bottom_by_ends,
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
                                let (total, report) =
                                    score_and_report(&b, f, s, w, op, c, s_off, lay);
                                if best.as_ref().map_or(true, |(bs, _)| total > *bs) {
                                    eprintln!(
                                        "  best {} (fill {} {}  sep {:?}  triple {:?}  finish {}  c={} s={})",
                                        total,
                                        String::from_utf8_lossy(f),
                                        f_ub,
                                        lay.sep,
                                        lay.triple.unwrap(),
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
            println!("NO triple ×27+×9 perfect game beats the seed {}", SEED_BEST);
        }
        Some((total, report)) => {
            println!("{}", report);
            println!(
                "\n=== BEST triple ×27+×9 perfect game found: {} (0026 record 2783) ===",
                total
            );
        }
        None => unreachable!(),
    }
}

/// Greedy ordering score for a triple block: the 3 vertical descenders plus the
/// 7 row-0..=6 horizontal 3-letter incidentals the middle (last-laid) descender
/// forms (outer-first: c0, c2 placed, then c1 completes every row). Used only to
/// order closure candidates; the authoritative score is in `score_and_report`.
fn triple_greedy_score(prem: &Premiums, tri: [usize; 3], words: &[Vec<u8>; 3]) -> u32 {
    let [c0, c1, c2] = tri;
    let mut sc = quick_score(prem, 'V', 0, c0, &words[0], &[7])
        + quick_score(prem, 'V', 0, c1, &words[1], &[7])
        + quick_score(prem, 'V', 0, c2, &words[2], &[7]);
    for r in 0..=6 {
        let w3 = [words[0][r], words[1][r], words[2][r]];
        sc += quick_score(prem, 'H', r, c0, &w3, &[0, 2]);
    }
    sc
}

/// Build the closure slots from the per-spine prepared candidate lists (filtered
/// here by the leftover pool), run the multiset exact cover, and on success return
/// the realised board.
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
    triple_prep: &[PrepCand],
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
    {
        let mut cs: Vec<(u32, Cand)> = triple_prep
            .iter()
            .filter(|(_, _, free)| fits(free, pool, blanks_left))
            .map(|(sc, word, free)| (*sc, Cand { word: word.clone(), free: *free }))
            .collect();
        if cs.is_empty() {
            return None;
        }
        by_score_desc(&mut cs);
        meta.push(Slot::Triple);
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
            Slot::Triple => {
                let [c0, c1, c2] = lay.triple.unwrap();
                board.lay('V', 0, c0, &word[0..8]).ok()?;
                board.lay('V', 0, c1, &word[8..16]).ok()?;
                board.lay('V', 0, c2, &word[16..24]).ok()?;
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
/// the singles, the pairs (left plain + right with its rows-0..=6 2-letter
/// incidentals), the TRIPLE (two outer columns plain + the middle column with its
/// rows-0..=6 3-letter incidentals — outer-first play order), the ×27 fill, then
/// the row-14 edge. Always 14 turns (2·npairs + 3 + nsingles = 8 descender turns).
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
    if let Some([c0, c1, c2]) = lay.triple {
        // outer-first: the two non-adjacent outer columns first (no incidentals),
        // then the middle column completes every rows-0..=6 3-letter incidental.
        out.push((
            format!("P{:<2} desc col {:<2} (triple outer)", pn, c0),
            vec![word_at(board, 'V', 0, c0, 8, vec![7])],
        ));
        pn += 1;
        out.push((
            format!("P{:<2} desc col {:<2} (triple outer)", pn, c2),
            vec![word_at(board, 'V', 0, c2, 8, vec![7])],
        ));
        pn += 1;
        let mut words = vec![word_at(board, 'V', 0, c1, 8, vec![7])];
        for r in 0..=6 {
            words.push(word_at(board, 'H', r, c0, 3, vec![0, 2]));
        }
        out.push((format!("P{:<2} desc col {:<2} (triple middle +incidentals)", pn, c1), words));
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
        "\n=== triple ×27+×9 PERFECT GAME — 14 plays, 98 tiles, {} blank(s) ===\n",
        blanks
    ));
    r.push_str(&format!(
        "LAYOUT seps {:?}  triple {:?}  pairs {:?}  singles {:?}\n",
        lay.sep,
        lay.triple.unwrap(),
        lay.pairs,
        lay.singles
    ));
    r.push_str(&format!("FILL   row 0  : {}  ×27 (TWs {:?}, DLs cols 3,11 fill-new)\n", sw(f), TW));
    let tri = lay.triple.unwrap();
    r.push_str(&format!(
        "TRIPLE cols {:?} : tops {}{}{} (row-0 trigram gate) outer-first c0={},c2={},mid c1={}\n",
        tri, f[tri[0]] as char, f[tri[1]] as char, f[tri[2]] as char, tri[0], tri[2], tri[1]
    ));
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
        r.push_str(&format!("  {:<40} = {}\n", l, v));
    }
    r.push_str(&format!("  {:<40} = {}\n", "14-PLAY PERFECT-GAME TOTAL", total));
    (total, r)
}
