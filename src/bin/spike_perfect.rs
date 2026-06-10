//! Spike: finalise the four-×9 "H" into a 14-play PERFECT GAME (feasibility).
//!
//! "Perfect game" = exactly 14 plays, every play a bingo (7 new tiles, +50),
//! 98 tiles placed, 2 left in the bag. The four-×9 "H" core (0019) supplies the
//! first 9 plays (A opener+merge+fill, B build+fill, C build+fill, D build+fill,
//! 63 tiles incl. the 6 merge-scaffold tiles); five HORIZONTAL 8-letter fillers
//! on the "safe" interior rows add the last 35 tiles → 14 plays / 98 tiles.
//!
//! The support family is FIXED and incidental-word-free BY CONSTRUCTION, so
//! legality collapses to "is each played word in CSW21?" + a final no-incidental
//! run-scan. The binding constraint is bag CLOSURE: the four ×9 words greedily
//! soak up rare consonants, leaving a vowel-heavy remainder that the 6 fill words
//! (1 merge ×7 + 5 fillers ×8) must consume EXACTLY (±2 blanks, −2 discards).
//! So the frame is NOT sacred: we co-optimise frame and fillers, taking the first
//! frame whose leftover the fill solver (`fill_closure`) can close.
//!
//! Geometry is validated letter-independently (occupancy run-scan) and cached per
//! (merge_col, mpos); only the multiset closure varies per frame.
//!
//! Run:  cargo run --release --bin spike_perfect [CSW21_path]

use scrabble_support::fill_closure::{self, Cand, Slot};
use scrabble_support::premium::Premiums;
use scrabble_support::topology::{Overlap, Word};
use scrabble_support::words::{li, BAG};
use std::collections::{HashMap, HashSet};

const CSW21: &str = "/Users/mtirard/Developer/scrabble/CSW21.txt";
const BLANKS: i32 = 2;

// ---- tile-id scheme (shared with spike_four_x9; a blank zeroes a tile
// everywhere it appears) ----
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

/// One scored word instance (geometry + per-position tile id, for blanks).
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

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
enum Side {
    L, // cols 0..=7, B[r] reused at col 7 (pin_pos 7)
    R, // cols 7..=14, B[r] reused at col 7 (pin_pos 0)
}

#[derive(Clone)]
struct Layout {
    mpos: usize,             // in-line position of (7,merge_col) in the merge word
    fillers: Vec<(usize, Side)>, // 5 (row, side)
}

/// Letter-independent structural check: with the frame + a merge scaffold at
/// `merge_col` (in-line pos `mpos`) + the given fillers, the ONLY maximal runs
/// (len ≥ 2) on the board are the 4 frame lines, the col-7 word, the 7-letter
/// merge word, and the 5 filler words — i.e. NO incidental cross-words form.
fn geometry_ok(merge_col: usize, lay: &Layout) -> bool {
    let top = 7 - lay.mpos;
    let mut occ = [[false; 15]; 15];
    // frame: row 0, row 7, row 14, col 7
    for c in 0..15 {
        occ[0][c] = true;
        occ[7][c] = true;
        occ[14][c] = true;
        occ[c][7] = true;
    }
    // merge scaffold: col merge_col, rows top..=top+6 (incl row 7 in-line)
    for p in 0..7 {
        occ[top + p][merge_col] = true;
    }
    // fillers
    for &(r, side) in &lay.fillers {
        let (lo, hi) = match side {
            Side::L => (0usize, 7usize),
            Side::R => (7usize, 14usize),
        };
        for c in lo..=hi {
            occ[r][c] = true;
        }
    }

    // expected maximal runs (len ≥ 2), as ('H'|'V', row/col, start, len)
    let mut expected: HashSet<(char, usize, usize, usize)> = HashSet::new();
    expected.insert(('H', 0, 0, 15));
    expected.insert(('H', 7, 0, 15));
    expected.insert(('H', 14, 0, 15));
    expected.insert(('V', 7, 0, 15));
    expected.insert(('V', merge_col, top, 7));
    for &(r, side) in &lay.fillers {
        match side {
            Side::L => expected.insert(('H', r, 0, 8)),
            Side::R => expected.insert(('H', r, 7, 8)),
        };
    }

    // actual maximal runs
    let mut actual: HashSet<(char, usize, usize, usize)> = HashSet::new();
    for r in 0..15 {
        let mut c = 0;
        while c < 15 {
            if occ[r][c] {
                let start = c;
                while c < 15 && occ[r][c] {
                    c += 1;
                }
                if c - start >= 2 {
                    actual.insert(('H', r, start, c - start));
                }
            } else {
                c += 1;
            }
        }
    }
    for c in 0..15 {
        let mut r = 0;
        while r < 15 {
            if occ[r][c] {
                let start = r;
                while r < 15 && occ[r][c] {
                    r += 1;
                }
                if r - start >= 2 {
                    actual.insert(('V', c, start, r - start));
                }
            } else {
                r += 1;
            }
        }
    }
    actual == expected
}

/// All structurally-valid layouts for a given merge_col, over mpos∈1..=5 and
/// filler sets of 5 rows (from the safe rows) with all side assignments. Cached.
fn valid_layouts(merge_col: usize) -> Vec<Layout> {
    const SAFE: [usize; 8] = [2, 3, 4, 5, 9, 10, 11, 12];
    let mut out = Vec::new();
    // choose 5 of 8 safe rows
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
    out
}

fn pin_pos(side: Side) -> usize {
    match side {
        Side::L => 7,
        Side::R => 0,
    }
}

fn main() {
    let prem = Premiums::standard();
    let by_len = load_words();
    let w15 = &by_len[&15];
    let w8set: HashSet<Vec<u8>> = by_len[&8].iter().cloned().collect();
    let w7set: HashSet<Vec<u8>> = by_len[&7].iter().cloned().collect();
    let w15set: HashSet<Vec<u8>> = w15.iter().cloned().collect();
    eprintln!("15->{}  8->{}  7->{}", w15.len(), w8set.len(), w7set.len());

    // ---- pin buckets (frame-independent): 8-words by (end-pin pos, letter),
    // 7-words by (interior-pin pos 1..=5, letter). Strings for fill_closure. ----
    let s8: Vec<String> = by_len[&8].iter().map(|w| String::from_utf8_lossy(w).into_owned()).collect();
    let s7: Vec<String> = by_len[&7].iter().map(|w| String::from_utf8_lossy(w).into_owned()).collect();
    // buck8[pos∈{0,7} mapped to 0/1][letter] ; buck7[pos∈1..=5 -> 0..5][letter]
    let mut buck8: Vec<Vec<Vec<String>>> = vec![vec![Vec::new(); 26]; 2];
    for w in &s8 {
        let b = w.as_bytes();
        buck8[0][li(b[0])].push(w.clone());
        buck8[1][li(b[7])].push(w.clone());
    }
    let mut buck7: Vec<Vec<Vec<String>>> = vec![vec![Vec::new(); 26]; 6];
    for w in &s7 {
        let b = w.as_bytes();
        for pos in 1..=5usize {
            buck7[pos][li(b[pos])].push(w.clone());
        }
    }
    let buck8_at = |pos: usize, letter: u8| -> &[String] {
        &buck8[if pos == 0 { 0 } else { 1 }][li(letter)]
    };
    let buck7_at = |pos: usize, letter: u8| -> &[String] { &buck7[pos][li(letter)] };

    // ---- frame candidate pools (from spike_four_x9 / 0018) ----
    // block-capable: some interior 8-substring (offset s∈1..=6) is a word.
    // opener-capable (row 7, A): a block s plus a valid 7-opener; merge_col ∉{6,7,8}.
    #[derive(Clone)]
    struct ACand {
        w: Vec<u8>,
        s: usize,
        opener_col: usize,
        merge_col: usize,
    }
    #[derive(Clone)]
    struct BlockCand {
        w: Vec<u8>,
        s: usize,
    }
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
            let bc = BlockCand { w: w.clone(), s };
            block_by_centre.entry(w[7]).or_default().push(bc.clone());
            block_all.push(bc);
            for &(op, opcol, mcol) in &[
                (&w[s..s + 7], s, s + 7),
                (&w[s + 1..s + 8], s + 1, s),
            ] {
                if !w7set.contains(op) || matches!(mcol, 6 | 7 | 8) {
                    continue;
                }
                a_by_centre.entry(w[7]).or_default().push(ACand {
                    w: w.clone(),
                    s,
                    opener_col: opcol,
                    merge_col: mcol,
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

    // cache valid layouts per merge_col (∈ 1..=5, 9..=13)
    let mut layouts_by_mc: HashMap<usize, Vec<Layout>> = Default::default();
    for mc in [1, 2, 3, 4, 5, 9, 10, 11, 12, 13] {
        layouts_by_mc.insert(mc, valid_layouts(mc));
    }
    eprintln!(
        "valid layouts per merge_col: {:?}",
        [1, 2, 3, 4, 5, 9, 10, 11, 12, 13]
            .iter()
            .map(|mc| (mc, layouts_by_mc[mc].len()))
            .collect::<Vec<_>>()
    );

    // ---- frame search: first frame whose leftover the fill solver can close ----
    let mut frames_tried = 0u64;
    let mut closures_attempted = 0u64;

    // frame letter histogram (57 cells) of (a,b,c,d): all four words minus the 3
    // shared col-7 crossings.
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

    'search: for (bi, b) in block_all.iter().enumerate() {
        if bi % 200 == 0 {
            eprintln!(
                "  B {}/{}  frames={} closures={}",
                bi,
                block_all.len(),
                frames_tried,
                closures_attempted
            );
        }
        let (Some(av), Some(cv), Some(dv)) = (
            a_by_centre.get(&b.w[7]),
            block_by_centre.get(&b.w[0]),
            block_by_centre.get(&b.w[14]),
        ) else {
            continue;
        };
        for a in av {
            let layouts = &layouts_by_mc[&a.merge_col];
            if layouts.is_empty() {
                continue;
            }
            for c in cv {
                for d in dv {
                    frames_tried += 1;
                    let fh = frame_hist(a, b, c, d);
                    // require the 57-tile frame to fit the bag with 0 blanks
                    if (0..26).any(|l| fh[l] > BAG[l] as i32) {
                        continue;
                    }
                    let leftover: [i32; 26] = std::array::from_fn(|l| BAG[l] as i32 - fh[l]);

                    // merge pin letter = A[merge_col]
                    let merge_letter = a.w[a.merge_col];

                    for lay in layouts {
                        // build the 6 slots + their candidate lists
                        let merge_slot = Slot {
                            len: 7,
                            pin_pos: lay.mpos,
                            pin_letter: merge_letter,
                        };
                        let mut slots: Vec<Slot> = vec![merge_slot];
                        for &(r, side) in &lay.fillers {
                            slots.push(Slot {
                                len: 8,
                                pin_pos: pin_pos(side),
                                pin_letter: b.w[r],
                            });
                        }
                        // prepare candidate lists (prefiltered to tileable)
                        let mut cands: Vec<Vec<Cand>> = Vec::with_capacity(6);
                        let mc_cands =
                            fill_closure::prepare(buck7_at(lay.mpos, merge_letter), &slots[0], &leftover, BLANKS);
                        if mc_cands.is_empty() {
                            continue;
                        }
                        cands.push(mc_cands);

                        // filler candidate lists, aligned to slots[1..]
                        let mut empty = false;
                        for s in &slots[1..] {
                            let cs = fill_closure::prepare(
                                buck8_at(s.pin_pos, s.pin_letter),
                                s,
                                &leftover,
                                BLANKS,
                            );
                            if cs.is_empty() {
                                empty = true;
                                break;
                            }
                            cands.push(cs);
                        }
                        if empty {
                            continue;
                        }

                        // fail-first: order by ascending candidate count, keep a
                        // permutation to map the solution back to slot order.
                        let mut order: Vec<usize> = (0..cands.len()).collect();
                        order.sort_by_key(|&i| cands[i].len());
                        let ordered: Vec<Vec<Cand>> =
                            order.iter().map(|&i| cands[i].clone()).collect();

                        closures_attempted += 1;
                        if let Some(words_ord) = fill_closure::solve(leftover, BLANKS, &ordered) {
                            // map back to slot order
                            let mut words = vec![Vec::new(); cands.len()];
                            for (oi, &si) in order.iter().enumerate() {
                                words[si] = words_ord[oi].clone();
                            }
                            // FOUND. Validate fully and emit.
                            emit(
                                &prem, &a.w, &b.w, &c.w, &d.w, a.s, b.s, c.s, d.s,
                                a.opener_col, a.merge_col, lay, &words, &w7set, &w8set, &w15set,
                            );
                            eprintln!(
                                "DONE: frames_tried={} closures_attempted={}",
                                frames_tried, closures_attempted
                            );
                            break 'search;
                        }
                    }
                }
            }
        }
    }
    eprintln!(
        "search ended. frames_tried={} closures_attempted={}",
        frames_tried, closures_attempted
    );
}

#[allow(clippy::too_many_arguments)]
fn emit(
    prem: &Premiums,
    a: &[u8],
    b: &[u8],
    c: &[u8],
    d: &[u8],
    a_s: usize,
    b_s: usize,
    c_s: usize,
    d_s: usize,
    opener_col: usize,
    merge_col: usize,
    lay: &Layout,
    fill_words: &[Vec<u8>], // [merge(7), filler0..4(8)]
    w7set: &HashSet<Vec<u8>>,
    w8set: &HashSet<Vec<u8>>,
    w15set: &HashSet<Vec<u8>>,
) {
    let merge = &fill_words[0];
    let fillers: Vec<&Vec<u8>> = fill_words[1..].iter().collect();
    let top = 7 - lay.mpos;

    // ---- dictionary legality of every played word ----
    assert!(w15set.contains(a), "A not a word");
    assert!(w15set.contains(b), "B not a word");
    assert!(w15set.contains(c), "C not a word");
    assert!(w15set.contains(d), "D not a word");
    assert!(w7set.contains(&a[opener_col..opener_col + 7].to_vec()), "opener");
    assert!(w8set.contains(&a[a_s..a_s + 8].to_vec()), "A block");
    assert!(w8set.contains(&b[b_s..b_s + 8].to_vec()), "B block");
    assert!(w8set.contains(&c[c_s..c_s + 8].to_vec()), "C block");
    assert!(w8set.contains(&d[d_s..d_s + 8].to_vec()), "D block");
    assert!(w7set.contains(merge), "merge not a word");
    assert_eq!(merge[lay.mpos], a[merge_col], "merge in-line pin = A[merge_col]");
    for (i, &(r, side)) in lay.fillers.iter().enumerate() {
        assert!(w8set.contains(fillers[i]), "filler not a word");
        let pp = if side == Side::L { 7 } else { 0 };
        assert_eq!(fillers[i][pp], b[r], "filler end pin = B[r]");
    }

    // ---- build the board with tile ids (for blanks) ----
    let mut grid = [[0u8; 15]; 15]; // letter or 0
    let mut tid = [[0u32; 15]; 15];
    fn put(
        g: &mut [[u8; 15]; 15],
        t: &mut [[u32; 15]; 15],
        r: usize,
        c: usize,
        ch: u8,
        id: u32,
    ) {
        g[r][c] = ch;
        t[r][c] = id;
    }
    for col in 0..15 {
        put(&mut grid, &mut tid, 7, col, a[col], a_id(col));
    }
    for r in 0..15 {
        put(&mut grid, &mut tid, r, 7, b[r], b_id(r));
    }
    for col in 0..15 {
        put(&mut grid, &mut tid, 0, col, c[col], c_id(col));
        put(&mut grid, &mut tid, 14, col, d[col], d_id(col));
    }
    // merge scaffold (col merge_col, rows top..top+6; row7 is the in-line A tile)
    let mut sid = 400u32;
    for p in 0..7 {
        let r = top + p;
        if r == 7 {
            continue; // in-line tile already placed by A
        }
        put(&mut grid, &mut tid, r, merge_col, merge[p], sid);
        sid += 1;
    }
    // fillers (7 new tiles each; col 7 reuses B[r])
    let mut fsid = 500u32;
    for (i, &(r, side)) in lay.fillers.iter().enumerate() {
        let (lo, _hi) = match side {
            Side::L => (0usize, 7usize),
            Side::R => (7usize, 14usize),
        };
        for (p, &ch) in fillers[i].iter().enumerate() {
            let col = lo + p;
            if col == 7 {
                continue; // reuse B[r]
            }
            put(&mut grid, &mut tid, r, col, ch, fsid);
            fsid += 1;
        }
    }

    // ---- no-incidental run-scan over the FINAL board (letters present) ----
    // (geometry was pre-validated, but re-assert against the realised board.)
    let occ = |r: usize, c: usize| grid[r][c] != 0;
    let mut placed = 0usize;
    for r in 0..15 {
        for c in 0..15 {
            if occ(r, c) {
                placed += 1;
            }
        }
    }
    assert_eq!(placed, 98, "must place exactly 98 tiles");

    // re-assert NO incidental words on the realised board: the only maximal runs
    // (len ≥ 2) are the 4 frame lines, the col-7 word, the merge word and the 5
    // fillers. (geometry_ok pre-validated the layout; this guards the realiser.)
    {
        let mut expected: HashSet<(char, usize, usize, usize)> = HashSet::new();
        expected.insert(('H', 0, 0, 15));
        expected.insert(('H', 7, 0, 15));
        expected.insert(('H', 14, 0, 15));
        expected.insert(('V', 7, 0, 15));
        expected.insert(('V', merge_col, top, 7));
        for &(r, side) in &lay.fillers {
            match side {
                Side::L => expected.insert(('H', r, 0, 8)),
                Side::R => expected.insert(('H', r, 7, 8)),
            };
        }
        let mut actual: HashSet<(char, usize, usize, usize)> = HashSet::new();
        for r in 0..15 {
            let mut c = 0;
            while c < 15 {
                if occ(r, c) {
                    let st = c;
                    while c < 15 && occ(r, c) {
                        c += 1;
                    }
                    if c - st >= 2 {
                        actual.insert(('H', r, st, c - st));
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
                        actual.insert(('V', c, st, r - st));
                    }
                } else {
                    r += 1;
                }
            }
        }
        assert_eq!(actual, expected, "incidental word detected on realised board");
    }

    // ---- blank assignment over the 98 placed tiles (≤2) ----
    let mut hist = [0i32; 26];
    let mut by_letter_ids: Vec<Vec<u32>> = vec![Vec::new(); 26];
    {
        let mut seen: HashSet<u32> = HashSet::new();
        for r in 0..15 {
            for c in 0..15 {
                if occ(r, c) {
                    let id = tid[r][c];
                    if seen.insert(id) {
                        hist[li(grid[r][c])] += 1;
                        by_letter_ids[li(grid[r][c])].push(id);
                    }
                }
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
    assert!(blanks_used <= BLANKS, "needs {} blanks (>2)", blanks_used);

    // ---- score the 14 plays (engine scorer) ----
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

    // P1 opener
    let p1 = WordInst {
        dir: 'H',
        row: 7,
        col: opener_col,
        letters: a[opener_col..opener_col + 7].to_vec(),
        reused: vec![],
        tiles: (opener_col..opener_col + 7).map(a_id).collect(),
    }
    .score(prem, &blanked)
        + 50;
    // P2 merge (vertical 7-word) + extended 8-block (only the new in-line tile new)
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
    let vinst = WordInst {
        dir: 'V',
        row: top,
        col: merge_col,
        letters: merge.clone(),
        reused: vec![],
        tiles: vtiles,
    };
    let block_positions: Vec<usize> = (0..8).filter(|&p| a_s + p != merge_col).collect();
    let ext = WordInst {
        dir: 'H',
        row: 7,
        col: a_s,
        letters: a[a_s..a_s + 8].to_vec(),
        reused: block_positions,
        tiles: (a_s..a_s + 8).map(a_id).collect(),
    };
    let p2 = vinst.score(prem, &blanked) + ext.score(prem, &blanked) + 50;
    // P3 row-7 ×9
    let p3 = finish('H', 7, 0, a, a_s, a_tiles.clone()).score(prem, &blanked) + 50;
    // P4 col-7 build
    let p4 = WordInst {
        dir: 'V',
        row: b_s,
        col: 7,
        letters: b[b_s..b_s + 8].to_vec(),
        reused: vec![7 - b_s],
        tiles: (b_s..b_s + 8).map(b_id).collect(),
    }
    .score(prem, &blanked)
        + 50;
    // P5 col-7 ×9
    let p5 = finish('V', 0, 7, b, b_s, col_tiles.clone()).score(prem, &blanked) + 50;
    // P6 row-0 build
    let p6 = WordInst {
        dir: 'H',
        row: 0,
        col: c_s,
        letters: c[c_s..c_s + 8].to_vec(),
        reused: vec![7 - c_s],
        tiles: (c_s..c_s + 8).map(c_id).collect(),
    }
    .score(prem, &blanked)
        + 50;
    // P7 row-0 ×9
    let p7 = finish('H', 0, 0, c, c_s, c_ids.clone()).score(prem, &blanked) + 50;
    // P8 row-14 build
    let p8 = WordInst {
        dir: 'H',
        row: 14,
        col: d_s,
        letters: d[d_s..d_s + 8].to_vec(),
        reused: vec![7 - d_s],
        tiles: (d_s..d_s + 8).map(d_id).collect(),
    }
    .score(prem, &blanked)
        + 50;
    // P9 row-14 ×9
    let p9 = finish('H', 14, 0, d, d_s, d_ids.clone()).score(prem, &blanked) + 50;
    // P10..P14 fillers (8-letter, reuse B[r] at col 7)
    let mut fill_scores = Vec::new();
    let mut fsid2 = 500u32;
    for (i, &(r, side)) in lay.fillers.iter().enumerate() {
        let (lo, _hi, pp) = match side {
            Side::L => (0usize, 7usize, 7usize),
            Side::R => (7usize, 14usize, 0usize),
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
        let s = WordInst {
            dir: 'H',
            row: r,
            col: lo,
            letters: fillers[i].clone(),
            reused: vec![pp],
            tiles,
        }
        .score(prem, &blanked)
            + 50;
        fill_scores.push((r, side, s));
    }

    let total: u32 = p1 + p2 + p3 + p4 + p5 + p6 + p7 + p8 + p9
        + fill_scores.iter().map(|x| x.2).sum::<u32>();

    // ---- emit report ----
    let sw = |w: &[u8]| String::from_utf8_lossy(w).into_owned();
    println!("\n=== four-×9 'H' PERFECT GAME — 14 plays, 98 tiles, all 8 TWs ===");
    println!("A row7  : {}  s={} opener_col={} merge_col={}", sw(a), a_s, opener_col, merge_col);
    println!("B col7  : {}  s={}", sw(b), b_s);
    println!("C row0  : {}  s={}", sw(c), c_s);
    println!("D row14 : {}  s={}", sw(d), d_s);
    println!("merge   : {}  in-line pos {} (col {}, rows {}..{})", sw(merge), lay.mpos, merge_col, top, top + 6);
    println!("centres : A[7]=B[7]={}  C[7]=B[0]={}  D[7]=B[14]={}", a[7] as char, b[0] as char, b[14] as char);
    println!("blanks  : {}/2", blanks_used);
    println!("\nfillers (5 × 8-letter, safe rows):");
    for (i, &(r, side, s)) in fill_scores.iter().enumerate() {
        let sd = if side == Side::L { "L cols0-7" } else { "R cols7-14" };
        println!("  row {:>2} {:<10} {}  = {}", r, sd, sw(fillers[i]), s);
    }
    let labels = [
        ("P1  opener", p1),
        ("P2  merge", p2),
        ("P3  row7 ×9", p3),
        ("P4  col7 build", p4),
        ("P5  col7 ×9", p5),
        ("P6  row0 build", p6),
        ("P7  row0 ×9", p7),
        ("P8  row14 build", p8),
        ("P9  row14 ×9", p9),
    ];
    println!();
    for (l, s) in &labels {
        println!("{:<16} = {}", l, s);
    }
    for (i, (_r, _sd, s)) in fill_scores.iter().enumerate() {
        println!("{:<16} = {}", format!("P{:<2} filler", 10 + i), s);
    }
    println!("\n14-PLAY TOTAL = {}", total);

    // board (blanks lowercase)
    println!("\n### Board\n```");
    print!("   ");
    for col in 0..15 {
        print!("{:>3}", col);
    }
    println!();
    for r in 0..15 {
        print!("{:>2} ", r);
        for c in 0..15 {
            if grid[r][c] == 0 {
                print!("  .");
            } else {
                let ch = grid[r][c];
                let ch = if blanked.contains(&tid[r][c]) { ch.to_ascii_lowercase() } else { ch };
                print!("  {}", ch as char);
            }
        }
        println!();
    }
    println!("```");
}
