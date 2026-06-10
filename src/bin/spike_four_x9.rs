//! Spike: the four-×9 "H" — four interlocking 15-letter ×9 words capturing all
//! eight triple-word squares in nine plays, in `Family::Geometric`.
//!
//!   row 7  (A): TWs (7,0),(7,14)              ×9   3 plays: opener + merge + fill
//!   col 7  (B): TWs (0,7),(14,7); centre=A[7] ×9   2 plays: build + fill
//!   row 0  (C): TWs (0,0),(0,14); (0,7)=B[0]  ×9   2 plays: build + fill
//!   row 14 (D): TWs (14,0),(14,14);(14,7)=B[14]×9  2 plays: build + fill
//!
//! Edge rows are ×9 not ×27: their middle TW ((0,7)/(14,7)) is consumed by col 7
//! as its own end TW, so it is *reused* (face value) on the edge-row finish.
//!
//! Interlock: B fixes the three centre letters its partners must carry —
//!   A[7]=B[7] (centre), C[7]=B[0] (top), D[7]=B[14] (bottom).
//!
//! Reuses the engine scorer (`fill::word_score`, `Premiums`, `words::VALUES`):
//! no scorer re-implementation. Builds on `src/bin/spike_cross.rs` (the 1094 "+"
//! cross), generalised to four lines + edge-row geometry + interior merge.
//!
//! Run:  cargo run --release --bin spike_four_x9 [CSW21_path]

use scrabble_support::premium::Premiums;
use scrabble_support::topology::{Overlap, Word};
use scrabble_support::words::{li, VALUES};
use std::collections::HashSet;

const CSW21: &str = "/Users/mtirard/Developer/scrabble/CSW21.txt";

// English tile bag (counts); blanks cover deficits, ≤2 total.
const BAG: [u32; 26] = [
    9, 2, 2, 4, 12, 2, 3, 2, 9, 1, 1, 4, 2, 6, 8, 2, 1, 6, 4, 6, 4, 2, 2, 1, 2, 1,
];
const BLANKS: u32 = 2;

// ---- tile-id scheme (a blank zeroes a tile everywhere it appears) ----
// A row7  col c -> c            (centre is id 7)
// B col7  row r -> r==7?7:100+r (B[0]=100, B[14]=114; centre shared as id 7)
// C row0  col c -> c==7?100:200+c (C[7] is the (0,7) cell = B[0] = id 100)
// D row14 col c -> c==7?114:300+c (D[7] is the (14,7) cell = B[14] = id 114)
// merge scaffold -> 400 + i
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

/// One scored word instance: geometry + the physical tile-id behind each
/// position (so a blank zeroes that tile everywhere it appears).
struct WordInst {
    dir: char,
    row: usize,
    col: usize,
    letters: Vec<u8>,
    reused: Vec<usize>, // 0-based positions reused (face value, no premium)
    tiles: Vec<u32>,    // physical tile id per position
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

fn val(b: u8) -> u32 {
    VALUES[li(b)]
}

fn load_words() -> std::collections::HashMap<usize, Vec<Vec<u8>>> {
    let path = std::env::args().nth(1).unwrap_or_else(|| CSW21.to_string());
    let text = std::fs::read_to_string(&path).expect("read CSW21");
    let mut by_len: std::collections::HashMap<usize, Vec<Vec<u8>>> = Default::default();
    for line in text.lines() {
        let w = line.trim();
        if w.is_empty() || !w.bytes().all(|b| b.is_ascii_uppercase()) {
            continue;
        }
        by_len.entry(w.len()).or_default().push(w.bytes().collect());
    }
    by_len
}

/// Optimal (≤2) blank placement over a tile set. `tiles`: (id, letter), each id
/// once. Blanks the cheapest-by-`cost` occurrences of each deficit letter.
fn place_blanks(tiles: &[(u32, u8)], cost: &dyn Fn(u32) -> u32) -> Option<HashSet<u32>> {
    let mut by_letter: [Vec<u32>; 26] = Default::default();
    for &(id, b) in tiles {
        by_letter[li(b)].push(id);
    }
    let mut blanked = HashSet::new();
    let mut need = 0u32;
    for l in 0..26 {
        let demand = by_letter[l].len() as u32;
        if demand > BAG[l] {
            let deficit = demand - BAG[l];
            need += deficit;
            let mut ids = by_letter[l].clone();
            ids.sort_by_key(|&id| cost(id));
            for &id in ids.iter().take(deficit as usize) {
                blanked.insert(id);
            }
        }
    }
    (need <= BLANKS).then_some(blanked)
}

/// 15-letter ×9 finish on a line: interior block [s,s+7] reused, ends new.
fn finish(dir: char, row: usize, col: usize, w: &[u8], s: usize, tiles: Vec<u32>) -> WordInst {
    WordInst { dir, row, col, letters: w.to_vec(), reused: (s..=s + 7).collect(), tiles }
}

fn main() {
    let prem = Premiums::standard();
    let by_len = load_words();
    let w15 = &by_len[&15];
    let w8: HashSet<Vec<u8>> = by_len[&8].iter().cloned().collect();
    let w7set: HashSet<Vec<u8>> = by_len[&7].iter().cloned().collect();
    eprintln!("15->{}  8->{}  7->{}", w15.len(), w8.len(), w7set.len());

    // ---- candidate pools, indexed by centre letter (word position 7) ----
    // Block-capable (some interior 8-substring is a word) → an INHERITED line
    // (col 7, row 0, row 14). For each (word, s) store its standalone ×9 score.
    // Opener-capable (also has a valid 7-opener) → row 7 (no inherited tile).
    let a_tiles: Vec<u32> = (0..15).map(a_id).collect();
    let col_tiles: Vec<u32> = (0..15).map(b_id).collect();

    // A (row 7): opener-capable. opener_col / merge_col per alignment; merge_col
    // must avoid {6,7,8} (a vertical scaffold there would touch col 7).
    #[derive(Clone)]
    struct ACand {
        w: Vec<u8>,
        s: usize,
        opener_col: usize,
        merge_col: usize,
        p3: u32, // standalone row-7 ×9 (+50)
    }
    let mut a_by_centre: std::collections::HashMap<u8, Vec<ACand>> = Default::default();

    // Block-capable pool (for B/C/D): (word, s, standalone ×9 +50), by centre.
    #[derive(Clone)]
    struct BlockCand {
        w: Vec<u8>,
        s: usize,
        x9: u32,
    }
    let mut block_by_centre: std::collections::HashMap<u8, Vec<BlockCand>> = Default::default();
    let mut block_all: Vec<BlockCand> = Vec::new(); // B enumerates this

    for w in w15 {
        let mut block_s: Vec<usize> = Vec::new();
        for s in 1..=6usize {
            if w8.contains(&w[s..s + 8]) {
                block_s.push(s);
            }
        }
        if block_s.is_empty() {
            continue;
        }
        // block-capable: use the row-0 finish (any line; premiums identical) to rank.
        for &s in &block_s {
            let c_ids: Vec<u32> = (0..15).map(c_id).collect();
            let x9 = finish('H', 0, 0, w, s, c_ids).score(&prem, &HashSet::new()) + 50;
            let bc = BlockCand { w: w.clone(), s, x9 };
            block_by_centre.entry(w[7]).or_default().push(bc.clone());
            block_all.push(bc);
        }
        // opener-capable alignments (row 7): for each block s, the two openers.
        for &s in &block_s {
            for &(op, opcol, mcol) in &[
                (&w[s..s + 7], s, s + 7),     // left opener, merge at right end
                (&w[s + 1..s + 8], s + 1, s), // right opener, merge at left end
            ] {
                if !w7set.contains(op) {
                    continue;
                }
                if matches!(mcol, 6 | 7 | 8) {
                    continue; // scaffold at merge_col would touch col 7
                }
                let p3 = finish('H', 7, 0, w, s, a_tiles.clone()).score(&prem, &HashSet::new()) + 50;
                a_by_centre.entry(w[7]).or_default().push(ACand {
                    w: w.clone(),
                    s,
                    opener_col: opcol,
                    merge_col: mcol,
                    p3,
                });
            }
        }
    }

    // keep top-K per centre by standalone ×9
    const KA: usize = 64;
    const KCD: usize = 64;
    for v in a_by_centre.values_mut() {
        v.sort_by(|x, y| y.p3.cmp(&x.p3));
        v.truncate(KA);
    }
    for v in block_by_centre.values_mut() {
        v.sort_by(|x, y| y.x9.cmp(&x.x9));
        v.truncate(KCD);
    }
    eprintln!(
        "pools: A(opener) centres={}  block centres={}  block instances={}",
        a_by_centre.len(),
        block_by_centre.len(),
        block_all.len()
    );

    // cost proxy for blank placement: a line tile's face value × its DL/TL letter
    // multiplier × 9 (the ×9 leverage); scaffold tiles ~2. So blanks fall on the
    // cheapest duplicate of a scarce letter (e.g. a non-DL Q before a DL Q).
    let lett_mult = |r: usize, c: usize| -> u32 {
        if prem.tl.get(r, c) {
            3
        } else if prem.dl.get(r, c) {
            2
        } else {
            1
        }
    };

    // ---- core coupling: pick B, then best A/C/D for the fixed centres ----
    // Rank by the seven non-merge plays (P1,P3,P4,P5,P6,P7,P8,P9) under a blank
    // placement over the 57 core tiles. Keep the top combos; finalise merge after.
    #[derive(Clone)]
    struct Combo {
        a: ACand,
        b: BlockCand,
        c: BlockCand,
        d: BlockCand,
        core: u32,
    }
    let mut top: Vec<Combo> = Vec::new();
    const KEEP: usize = 120;

    // core score of a fixed (a,b,c,d) under a given blank set (P2 merge excluded).
    let core_plays = |a: &ACand, b: &BlockCand, c: &BlockCand, d: &BlockCand, bl: &HashSet<u32>| -> u32 {
        // P1 opener (row 7)
        let p1 = WordInst {
            dir: 'H',
            row: 7,
            col: a.opener_col,
            letters: a.w[a.opener_col..a.opener_col + 7].to_vec(),
            reused: vec![],
            tiles: (a.opener_col..a.opener_col + 7).map(|c| a_id(c)).collect(),
        }
        .score(&prem, bl)
            + 50;
        // P3 row-7 ×9
        let p3 = finish('H', 7, 0, &a.w, a.s, a_tiles.clone()).score(&prem, bl) + 50;
        // P4 col-7 build (8-block, centre reused)
        let cp = 7 - b.s;
        let p4 = WordInst {
            dir: 'V',
            row: b.s,
            col: 7,
            letters: b.w[b.s..b.s + 8].to_vec(),
            reused: vec![cp],
            tiles: (b.s..b.s + 8).map(b_id).collect(),
        }
        .score(&prem, bl)
            + 50;
        // P5 col-7 ×9
        let p5 = finish('V', 0, 7, &b.w, b.s, col_tiles.clone()).score(&prem, bl) + 50;
        // P6 row-0 build (8-block, (0,7) reused)
        let c_ids: Vec<u32> = (0..15).map(c_id).collect();
        let p6 = WordInst {
            dir: 'H',
            row: 0,
            col: c.s,
            letters: c.w[c.s..c.s + 8].to_vec(),
            reused: vec![7 - c.s],
            tiles: (c.s..c.s + 8).map(c_id).collect(),
        }
        .score(&prem, bl)
            + 50;
        // P7 row-0 ×9
        let p7 = finish('H', 0, 0, &c.w, c.s, c_ids).score(&prem, bl) + 50;
        // P8 row-14 build (8-block, (14,7) reused)
        let d_ids: Vec<u32> = (0..15).map(d_id).collect();
        let p8 = WordInst {
            dir: 'H',
            row: 14,
            col: d.s,
            letters: d.w[d.s..d.s + 8].to_vec(),
            reused: vec![7 - d.s],
            tiles: (d.s..d.s + 8).map(d_id).collect(),
        }
        .score(&prem, bl)
            + 50;
        // P9 row-14 ×9
        let p9 = finish('H', 14, 0, &d.w, d.s, d_ids).score(&prem, bl) + 50;
        p1 + p3 + p4 + p5 + p6 + p7 + p8 + p9
    };

    // core tiles (57) of a combo, as (id, letter)
    let core_tiles = |a: &ACand, b: &BlockCand, c: &BlockCand, d: &BlockCand| -> Vec<(u32, u8)> {
        let mut t: Vec<(u32, u8)> = Vec::with_capacity(57);
        for col in 0..15 {
            t.push((a_id(col), a.w[col]));
        }
        for r in 0..15 {
            if r != 7 {
                t.push((b_id(r), b.w[r]));
            }
        }
        for col in 0..15 {
            if col != 7 {
                t.push((c_id(col), c.w[col]));
            }
        }
        for col in 0..15 {
            if col != 7 {
                t.push((d_id(col), d.w[col]));
            }
        }
        t
    };
    // cost of a core tile id (DL/TL aware × 9)
    let core_cost = |a: &ACand, b: &BlockCand, c: &BlockCand, d: &BlockCand| {
        let aw = a.w.clone();
        let bw = b.w.clone();
        let cw = c.w.clone();
        let dw = d.w.clone();
        move |id: u32| -> u32 {
            let (letter, r, col) = if id < 15 {
                (aw[id as usize], 7usize, id as usize)
            } else if (100..115).contains(&id) {
                let r = (id - 100) as usize;
                (bw[r], r, 7)
            } else if (200..215).contains(&id) {
                let col = (id - 200) as usize;
                (cw[col], 0, col)
            } else {
                let col = (id - 300) as usize;
                (dw[col], 14, col)
            };
            val(letter) * lett_mult(r, col) * 9
        }
    };

    for b in &block_all {
        let ca = b.w[7]; // A centre
        let cc = b.w[0]; // C centre = B top
        let cd = b.w[14]; // D centre = B bottom
        let (Some(av), Some(cv), Some(dv)) =
            (a_by_centre.get(&ca), block_by_centre.get(&cc), block_by_centre.get(&cd))
        else {
            continue;
        };
        for a in av {
            for c in cv {
                for d in dv {
                    let tiles = core_tiles(a, b, c, d);
                    let cost = core_cost(a, b, c, d);
                    let Some(bl) = place_blanks(&tiles, &cost) else { continue };
                    let core = core_plays(a, b, c, d, &bl);
                    if top.len() < KEEP {
                        top.push(Combo {
                            a: a.clone(),
                            b: b.clone(),
                            c: c.clone(),
                            d: d.clone(),
                            core,
                        });
                        if top.len() == KEEP {
                            top.sort_by(|x, y| y.core.cmp(&x.core));
                        }
                    } else if core > top[KEEP - 1].core {
                        top[KEEP - 1] = Combo {
                            a: a.clone(),
                            b: b.clone(),
                            c: c.clone(),
                            d: d.clone(),
                            core,
                        };
                        top.sort_by(|x, y| y.core.cmp(&x.core));
                    }
                }
            }
        }
    }
    top.sort_by(|x, y| y.core.cmp(&x.core));
    if top.is_empty() {
        println!("NO FEASIBLE four-×9 core found (no bag-legal interlocking combo).");
        return;
    }
    eprintln!("kept {} core combos; best core (no merge) = {}", top.len(), top[0].core);

    // ---- finalise: for each kept combo choose the merge word (interior in-line
    // position 1..5 to keep the scaffold off the edge rows) maximising the GLOBAL
    // 9-play total under a re-placed ≤2-blank set, then take the best combo. ----
    let w7words = &by_len[&7];

    struct Final {
        combo: Combo,
        vw: Vec<u8>,
        mpos: usize, // in-line position of (7,merge_col) within the vertical word
        scores: [u32; 9],
        blanked: HashSet<u32>,
    }
    let mut best_final: Option<Final> = None;

    for combo in &top {
        let a = &combo.a;
        let b = &combo.b;
        let c = &combo.c;
        let d = &combo.d;
        let mc = a.merge_col;
        let ml = a.w[mc];
        let base_tiles = core_tiles(a, b, c, d);

        for vw in w7words {
            for mpos in 1..=5usize {
                if vw[mpos] != ml {
                    continue;
                }
                // scaffold tiles (the 6 non-in-line positions); rows in [2,12].
                let top_row = 7 - mpos;
                let mut tiles = base_tiles.clone();
                let mut vtiles = vec![0u32; 7];
                let mut sid = 400u32;
                for p in 0..7 {
                    if p == mpos {
                        vtiles[p] = a_id(mc); // in-line merge tile is A's tile
                    } else {
                        vtiles[p] = sid;
                        tiles.push((sid, vw[p]));
                        sid += 1;
                    }
                }
                // blank cost: core tiles via core_cost; scaffold ~ face×2.
                let cc = core_cost(a, b, c, d);
                let vwc = vw.clone();
                let cost = move |id: u32| -> u32 {
                    if id >= 400 {
                        val(vwc[(id - 400) as usize % 7]) * 2
                    } else {
                        cc(id)
                    }
                };
                let Some(bl) = place_blanks(&tiles, &cost) else { continue };

                // P2 = vertical merge word + completed 8-block (ext), +50.
                let vinst = WordInst {
                    dir: 'V',
                    row: top_row,
                    col: mc,
                    letters: vw.clone(),
                    reused: vec![],
                    tiles: vtiles.clone(),
                };
                let block_positions: Vec<usize> = (0..8).filter(|&p| a.s + p != mc).collect();
                let ext = WordInst {
                    dir: 'H',
                    row: 7,
                    col: a.s,
                    letters: a.w[a.s..a.s + 8].to_vec(),
                    reused: block_positions,
                    tiles: (a.s..a.s + 8).map(a_id).collect(),
                };
                let p2 = vinst.score(&prem, &bl) + ext.score(&prem, &bl) + 50;
                let core = core_plays(a, b, c, d, &bl);
                let total = core + p2;
                let better = best_final.as_ref().map_or(true, |f| {
                    total > f.scores.iter().sum::<u32>()
                });
                if better {
                    // recompute the nine plays individually for the report
                    let p1 = WordInst {
                        dir: 'H',
                        row: 7,
                        col: a.opener_col,
                        letters: a.w[a.opener_col..a.opener_col + 7].to_vec(),
                        reused: vec![],
                        tiles: (a.opener_col..a.opener_col + 7).map(a_id).collect(),
                    }
                    .score(&prem, &bl)
                        + 50;
                    let p3 = finish('H', 7, 0, &a.w, a.s, a_tiles.clone()).score(&prem, &bl) + 50;
                    let cp = 7 - b.s;
                    let p4 = WordInst {
                        dir: 'V',
                        row: b.s,
                        col: 7,
                        letters: b.w[b.s..b.s + 8].to_vec(),
                        reused: vec![cp],
                        tiles: (b.s..b.s + 8).map(b_id).collect(),
                    }
                    .score(&prem, &bl)
                        + 50;
                    let p5 = finish('V', 0, 7, &b.w, b.s, col_tiles.clone()).score(&prem, &bl) + 50;
                    let c_ids: Vec<u32> = (0..15).map(c_id).collect();
                    let p6 = WordInst {
                        dir: 'H',
                        row: 0,
                        col: c.s,
                        letters: c.w[c.s..c.s + 8].to_vec(),
                        reused: vec![7 - c.s],
                        tiles: (c.s..c.s + 8).map(c_id).collect(),
                    }
                    .score(&prem, &bl)
                        + 50;
                    let p7 = finish('H', 0, 0, &c.w, c.s, c_ids).score(&prem, &bl) + 50;
                    let d_ids: Vec<u32> = (0..15).map(d_id).collect();
                    let p8 = WordInst {
                        dir: 'H',
                        row: 14,
                        col: d.s,
                        letters: d.w[d.s..d.s + 8].to_vec(),
                        reused: vec![7 - d.s],
                        tiles: (d.s..d.s + 8).map(d_id).collect(),
                    }
                    .score(&prem, &bl)
                        + 50;
                    let p9 = finish('H', 14, 0, &d.w, d.s, d_ids).score(&prem, &bl) + 50;
                    debug_assert_eq!(p1 + p3 + p4 + p5 + p6 + p7 + p8 + p9, core);
                    best_final = Some(Final {
                        combo: combo.clone(),
                        vw: vw.clone(),
                        mpos,
                        scores: [p1, p2, p3, p4, p5, p6, p7, p8, p9],
                        blanked: bl,
                    });
                }
            }
        }
    }

    let Some(f) = best_final else {
        println!("Core combos found but NO bag-legal merge word for any → not buildable as-is.");
        return;
    };
    let a = &f.combo.a;
    let b = &f.combo.b;
    let c = &f.combo.c;
    let d = &f.combo.d;
    let total: u32 = f.scores.iter().sum();

    // ---- assert the geometry: the four lines meet only at the 3 crossings ----
    assert!(!matches!(a.merge_col, 6 | 7 | 8), "merge_col touches col 7");
    assert!((1..=5).contains(&f.mpos), "merge in-line pos must avoid edge rows");
    assert_eq!(a.w[7], b.w[7], "centre A[7]=B[7]");
    assert_eq!(c.w[7], b.w[0], "C[7]=B[0]");
    assert_eq!(d.w[7], b.w[14], "D[7]=B[14]");

    println!("\n=== four-×9 'H' — nine plays, all 8 TWs ===");
    println!("A row7  : {}  s={}  opener_col={} merge_col={}", S(&a.w), a.s, a.opener_col, a.merge_col);
    println!("B col7  : {}  s={}", S(&b.w), b.s);
    println!("C row0  : {}  s={}", S(&c.w), c.s);
    println!("D row14 : {}  s={}", S(&d.w), d.s);
    println!(
        "centres: A[7]=B[7]={}  C[7]=B[0]={}  D[7]=B[14]={}",
        a.w[7] as char, b.w[0] as char, b.w[14] as char
    );
    println!("merge   : {}  in-line pos {} (rows {}..{})", S(&f.vw), f.mpos, 7 - f.mpos, 7 - f.mpos + 6);

    let bl = &f.blanked;
    let blanked_desc: Vec<String> = {
        let mut v: Vec<String> = bl
            .iter()
            .map(|&id| {
                if id < 15 {
                    format!("row7 c{} ({})", id, a.w[id as usize] as char)
                } else if (100..115).contains(&id) {
                    format!("col7 r{} ({})", id - 100, b.w[(id - 100) as usize] as char)
                } else if (200..215).contains(&id) {
                    format!("row0 c{} ({})", id - 200, c.w[(id - 200) as usize] as char)
                } else if (300..315).contains(&id) {
                    format!("row14 c{} ({})", id - 300, d.w[(id - 300) as usize] as char)
                } else {
                    format!("scaffold #{}", id - 400)
                }
            })
            .collect();
        v.sort();
        v
    };
    println!("blanks ({}/2): {:?}", bl.len(), blanked_desc);

    let labels = ["P1 opener   ", "P2 merge    ", "P3 row7 ×9  ", "P4 col7 build",
                  "P5 col7 ×9  ", "P6 row0 build", "P7 row0 ×9  ", "P8 row14 build", "P9 row14 ×9 "];
    println!();
    for (l, s) in labels.iter().zip(f.scores.iter()) {
        println!("{} = {}", l, s);
    }
    println!("\nNINE-PLAY TOTAL = {}", total);

    // ---- render the board (blanks lowercase) ----
    let mut grid = [[b'.'; 15]; 15];
    let put = |grid: &mut [[u8; 15]; 15], r: usize, col: usize, ch: u8, id: u32| {
        grid[r][col] = if bl.contains(&id) { ch.to_ascii_lowercase() } else { ch };
    };
    for col in 0..15 {
        put(&mut grid, 7, col, a.w[col], a_id(col));
    }
    for r in 0..15 {
        put(&mut grid, r, 7, b.w[r], b_id(r));
    }
    for col in 0..15 {
        put(&mut grid, 0, col, c.w[col], c_id(col));
        put(&mut grid, 14, col, d.w[col], d_id(col));
    }
    let mc = a.merge_col;
    let mut sid = 400u32;
    for p in 0..7 {
        let r = (7 - f.mpos) + p;
        if p == f.mpos {
            continue; // in-line tile already drawn (row 7)
        }
        put(&mut grid, r, mc, f.vw[p], sid);
        sid += 1;
    }
    println!("\n### Board\n```");
    print!("   ");
    for col in 0..15 {
        print!("{:>3}", col);
    }
    println!();
    for r in 0..15 {
        print!("{:>2} ", r);
        for col in 0..15 {
            print!("  {}", grid[r][col] as char);
        }
        println!();
    }
    println!("```");
}

#[allow(non_snake_case)]
fn S(w: &[u8]) -> String {
    String::from_utf8_lossy(w).into_owned()
}
