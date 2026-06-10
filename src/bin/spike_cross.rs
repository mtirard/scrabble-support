//! Spike: the "+" of two crossing 15-letter x9 words (row 7 and column 7),
//! built by 5 plays in `Family::Geometric` (collinear merges, multi-word turns).
//! Reuses the engine scorer (`fill::word_score`, `Premiums`, `words::VALUES`) so
//! the numbers are the engine's, not a re-implementation. Parametrises over all
//! placements of plays 1-5 and bag-couples the two words (<=2 blanks over 35 tiles).
//!
//! Run:  cargo run --release --bin spike_cross [CSW21_path]

use scrabble_support::premium::Premiums;
use scrabble_support::topology::{Overlap, Word};
use scrabble_support::words::{li, VALUES};
use std::collections::HashSet;

const CSW21: &str = "/Users/mtirard/Developer/scrabble/CSW21.txt";

// English tile bag (counts), 2 blanks cover deficits.
const BAG: [u32; 26] = [
    9, 2, 2, 4, 12, 2, 3, 2, 9, 1, 1, 4, 2, 6, 8, 2, 1, 6, 4, 6, 4, 2, 2, 1, 2, 1,
];
const BLANKS: u32 = 2;

/// One scored word instance: its geometry + the physical tile-id behind each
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

// ---- bag feasibility + optimal (<=2) blank placement over a tile set ----
// tiles: (id, letter). Returns Some(blanked_ids) if coverable with <=2 blanks,
// blanking the cheapest-by-`cost` occurrences of each deficit letter.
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
            // blank the `deficit` lowest-cost occurrences of this letter
            let mut ids = by_letter[l].clone();
            ids.sort_by_key(|&id| cost(id));
            for &id in ids.iter().take(deficit as usize) {
                blanked.insert(id);
            }
        }
    }
    if need <= BLANKS {
        Some(blanked)
    } else {
        None
    }
}

// finish word (15 letters) on a line, interior block [s,s+7] reused.
fn finish_inst(w: &[u8], s: usize, dir: char, tiles: Vec<u32>) -> WordInst {
    WordInst {
        dir,
        row: if dir == 'H' { 7 } else { 0 },
        col: if dir == 'H' { 0 } else { 7 },
        letters: w.to_vec(),
        reused: (s..=s + 7).collect(),
        tiles,
    }
}

fn main() {
    let prem = Premiums::standard();
    let by_len = load_words();
    let w15 = &by_len[&15];
    let w8: HashSet<Vec<u8>> = by_len[&8].iter().cloned().collect();
    let w7: HashSet<Vec<u8>> = by_len[&7].iter().cloned().collect();
    eprintln!("15->{}  8->{}  7->{}", w15.len(), w8.len(), w7.len());

    // ---------- prevalence: how common are line-fillable 15-letter words? ----------
    // block-capable: some interior 8-substring is a word (enough for an INHERITED line —
    //   col 7, row 0, row 14 — whose crossing tile is supplied by an earlier word).
    // opener-capable: also has a valid 7-opener (needed for row 7, which has no inherited tile).
    let (mut block_cap, mut opener_cap) = (0u32, 0u32);
    let mut centre_block = [0u32; 26];
    let mut centre_opener = [0u32; 26];
    for w in w15 {
        let (mut hb, mut ho) = (false, false);
        for s in 1..=6usize {
            if w8.contains(&w[s..s + 8]) {
                hb = true;
                if w7.contains(&w[s..s + 7]) || w7.contains(&w[s + 1..s + 8]) {
                    ho = true;
                }
            }
        }
        if hb {
            block_cap += 1;
            centre_block[li(w[7])] += 1;
        }
        if ho {
            opener_cap += 1;
            centre_opener[li(w[7])] += 1;
        }
    }
    let cross_letters = (0..26).filter(|&l| centre_opener[l] > 0 && centre_block[l] > 0).count();
    eprintln!(
        "prevalence: block-capable {}/{}  opener-capable {}/{}  cross-feasible centre letters {}/26",
        block_cap,
        w15.len(),
        opener_cap,
        w15.len(),
        cross_letters
    );
    eprint!("centre-letter (pos7) histogram of block-capable words: ");
    for l in 0..26 {
        if centre_block[l] > 0 {
            eprint!("{}={} ", (b'A' + l as u8) as char, centre_block[l]);
        }
    }
    eprintln!();

    // ---------- row-A candidates: (word, s, opener_col, merge_col, p1, p3, centre) ----------
    struct ACand {
        w: Vec<u8>,
        s: usize,
        opener_col: usize,
        merge_col: usize,
        p3: u32,
    }
    // tile ids: row-7 col c -> c (0..14)
    let row_tiles: Vec<u32> = (0..15).collect();
    let mut a_by_centre: std::collections::HashMap<u8, Vec<ACand>> = Default::default();
    let mut best_p3 = 0;
    for w in w15 {
        for s in 1..=6usize {
            if !w8.contains(&w[s..s + 8]) {
                continue;
            }
            // two opener alignments inside the 8-block; the other end is the merge tile
            for &(op, opcol, mcol) in &[
                (&w[s..s + 7], s, s + 7),       // left opener, merge at right end
                (&w[s + 1..s + 8], s + 1, s),   // right opener, merge at left end
            ] {
                if !w7.contains(op) {
                    continue;
                }
                let p3 = finish_inst(w, s, 'H', row_tiles.clone()).score(&prem, &HashSet::new()) + 50;
                best_p3 = best_p3.max(p3);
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

    // ---------- col-B candidates: (word, s, p4, p5, centre) ----------
    struct BCand {
        w: Vec<u8>,
        s: usize,
        p5: u32,
    }
    // tile ids: col-7 row 7 -> 7 (shared centre); row r!=7 -> 100+r
    let col_tile = |r: usize| -> u32 { if r == 7 { 7 } else { 100 + r as u32 } };
    let col_tiles: Vec<u32> = (0..15).map(col_tile).collect();
    let mut b_by_centre: std::collections::HashMap<u8, Vec<BCand>> = Default::default();
    let mut best_p5 = 0;
    for w in w15 {
        for s in 1..=6usize {
            if !w8.contains(&w[s..s + 8]) {
                continue;
            }
            let p5 = finish_inst(w, s, 'V', col_tiles.clone()).score(&prem, &HashSet::new()) + 50;
            best_p5 = best_p5.max(p5);
            b_by_centre.entry(w[7]).or_default().push(BCand {
                w: w.clone(),
                s,
                p5,
            });
        }
    }

    // keep top-K per centre by the dominant x9 term
    const K: usize = 4000;
    for v in a_by_centre.values_mut() {
        v.sort_by(|a, b| b.p3.cmp(&a.p3));
        v.truncate(K);
    }
    for v in b_by_centre.values_mut() {
        v.sort_by(|a, b| b.p5.cmp(&a.p5));
        v.truncate(K);
    }

    eprintln!(
        "idealised single-word ceilings: row-A x9 = {}, col-B x9 = {}",
        best_p3, best_p5
    );

    // ---------- couple A x B over shared centre + bag (excluding the merge scaffold for now) ----------
    let mut best: Option<(u32, &ACand, &BCand, HashSet<u32>)> = None;
    for (centre, av) in &a_by_centre {
        let Some(bv) = b_by_centre.get(centre) else { continue };
        for a in av {
            for b in bv {
                // physical tiles of A (row 15) + B (col 14, centre shared) for bag
                let mut tiles: Vec<(u32, u8)> = (0..15).map(|c| (c as u32, a.w[c])).collect();
                for r in 0..15 {
                    if r != 7 {
                        tiles.push((100 + r as u32, b.w[r]));
                    }
                }
                // cost(id) for blank placement = the tile's value times a coarse leverage
                // proxy (x9 if it sits on a row/col-7 line, else face) so blanks avoid the
                // big multiplier tiles. Final score is recomputed exactly below.
                let cost = |id: u32| -> u32 {
                    let (b_, lev) = if id < 15 {
                        (a.w[id as usize], 9)
                    } else {
                        (b.w[(id - 100) as usize], 9)
                    };
                    val(b_) * lev
                };
                let Some(blanked) = place_blanks(&tiles, &cost) else { continue };
                // exact recompute of P1,P3,P4,P5 with these blanks
                let p1 = WordInst {
                    dir: 'H',
                    row: 7,
                    col: a.opener_col,
                    letters: a.w[a.opener_col..a.opener_col + 7].to_vec(),
                    reused: vec![],
                    tiles: (a.opener_col..a.opener_col + 7).map(|c| c as u32).collect(),
                }
                .score(&prem, &blanked)
                    + 50;
                let p3 = finish_inst(&a.w, a.s, 'H', row_tiles.clone()).score(&prem, &blanked) + 50;
                let cp = 7 - b.s;
                let p4 = WordInst {
                    dir: 'V',
                    row: b.s,
                    col: 7,
                    letters: b.w[b.s..b.s + 8].to_vec(),
                    reused: vec![cp],
                    tiles: (b.s..b.s + 8).map(col_tile).collect(),
                }
                .score(&prem, &blanked)
                    + 50;
                let p5 = finish_inst(&b.w, b.s, 'V', col_tiles.clone()).score(&prem, &blanked) + 50;
                let total = p1 + p3 + p4 + p5;
                if best.as_ref().map_or(true, |(bt, ..)| total > *bt) {
                    best = Some((total, a, b, blanked));
                }
            }
        }
    }

    let (core_total, a, b, _) = best.expect("a coupled cross exists");
    println!("\n=== best 5-play cross (core P1+P3+P4+P5, merge P2 added below) ===");
    println!("row-A word: {}  s={}", String::from_utf8_lossy(&a.w), a.s);
    println!("col-B word: {}  s={}", String::from_utf8_lossy(&b.w), b.s);
    println!("shared centre letter: {}", a.w[7] as char);

    // ---------- P2: the row-7 merge — best bag-compatible vertical 7-word ----------
    // merge tile sits at (7, merge_col) carrying letter a.w[merge_col]; the vertical
    // word has that letter at one end (down: top; up: bottom). 6 off-row tiles are scaffold.
    let mc = a.merge_col;
    let ml = a.w[mc];
    // fixed bag from A+B with their blanks (recompute the demand to subtract)
    let mut base_tiles: Vec<(u32, u8)> = (0..15).map(|c| (c as u32, a.w[c])).collect();
    for r in 0..15 {
        if r != 7 {
            base_tiles.push((100 + r as u32, b.w[r]));
        }
    }
    // helpers to recompute A/B plays under a blank set (for global merge objective)
    let score_a_b = |blanked: &HashSet<u32>| -> (u32, u32, u32, u32) {
        let p1 = WordInst {
            dir: 'H',
            row: 7,
            col: a.opener_col,
            letters: a.w[a.opener_col..a.opener_col + 7].to_vec(),
            reused: vec![],
            tiles: (a.opener_col..a.opener_col + 7).map(|c| c as u32).collect(),
        }
        .score(&prem, blanked)
            + 50;
        let p3 = finish_inst(&a.w, a.s, 'H', row_tiles.clone()).score(&prem, blanked) + 50;
        let cp = 7 - b.s;
        let p4 = WordInst {
            dir: 'V',
            row: b.s,
            col: 7,
            letters: b.w[b.s..b.s + 8].to_vec(),
            reused: vec![cp],
            tiles: (b.s..b.s + 8).map(col_tile).collect(),
        }
        .score(&prem, blanked)
            + 50;
        let p5 = finish_inst(&b.w, b.s, 'V', col_tiles.clone()).score(&prem, blanked) + 50;
        (p1, p3, p4, p5)
    };

    // pick the merge word that maximises the GLOBAL 5-play total (so a merge whose
    // rare letters collide with A/B's premium tiles is penalised, not rewarded).
    let mut best_merge: Option<(u32, Vec<u8>, char, HashSet<u32>)> = None;
    for vw in &by_len[&7] {
        // down: rows 7..13, merge letter at position 0 (top). up: rows 1..7, letter at position 6 (bottom).
        for (dir_down, mlpos, rows0) in [(true, 0usize, 7usize), (false, 6usize, 1usize)] {
            if vw[mlpos] != ml {
                continue;
            }
            let r7pos = if dir_down { 0 } else { 6 };
            // full 35-tile bag = A+B base + 6 scaffold tiles
            let mut tiles = base_tiles.clone();
            let mut tid = 200u32;
            for p in 0..7 {
                if p == r7pos {
                    continue;
                }
                tiles.push((tid, vw[p]));
                tid += 1;
            }
            // blank cost: x9 leverage for the two main lines, face for scaffold,
            // so blanks fall on scaffold/low-value tiles before premium ones.
            let aw = a.w.clone();
            let bw = b.w.clone();
            let cost = move |id: u32| -> u32 {
                if id < 15 {
                    val(aw[id as usize]) * 9
                } else if id < 115 {
                    val(bw[(id - 100) as usize]) * 9
                } else {
                    0
                }
            };
            let Some(blanked) = place_blanks(&tiles, &cost) else { continue };
            // vertical word tile ids: row-7 cell = merge tile (id=mc), others 200+
            let mut vtiles = vec![0u32; 7];
            let mut t = 200u32;
            for p in 0..7 {
                vtiles[p] = if p == r7pos {
                    mc as u32
                } else {
                    let x = t;
                    t += 1;
                    x
                };
            }
            let vinst = WordInst {
                dir: 'V',
                row: rows0,
                col: mc,
                letters: vw.clone(),
                reused: vec![],
                tiles: vtiles,
            };
            let s = a.s;
            let block_positions: Vec<usize> = (0..8).filter(|&p| s + p != mc).collect();
            let ext = WordInst {
                dir: 'H',
                row: 7,
                col: s,
                letters: a.w[s..s + 8].to_vec(),
                reused: block_positions,
                tiles: (s..s + 8).map(|c| c as u32).collect(),
            };
            let p2 = vinst.score(&prem, &blanked) + ext.score(&prem, &blanked) + 50;
            let (p1, p3, p4, p5) = score_a_b(&blanked);
            let total = p1 + p2 + p3 + p4 + p5;
            if best_merge.as_ref().map_or(true, |(bt, ..)| total > *bt) {
                best_merge = Some((total, vw.clone(), if dir_down { 'd' } else { 'u' }, blanked));
            }
        }
    }

    let (_gt, vw, vdir, blanked) = best_merge.expect("a bag-compatible merge word exists");

    // recompute P2 (merge turn = vertical word + extended 8-block) under final blanks
    let r7pos = if vdir == 'd' { 0 } else { 6 };
    let rows0 = if vdir == 'd' { 7 } else { 1 };
    let mut vtiles = vec![0u32; 7];
    let mut t = 200u32;
    for p in 0..7 {
        vtiles[p] = if p == r7pos {
            mc as u32
        } else {
            let x = t;
            t += 1;
            x
        };
    }
    let p2 = WordInst {
        dir: 'V',
        row: rows0,
        col: mc,
        letters: vw.clone(),
        reused: vec![],
        tiles: vtiles,
    }
    .score(&prem, &blanked)
        + {
            let bp: Vec<usize> = (0..8).filter(|&p| a.s + p != mc).collect();
            WordInst {
                dir: 'H',
                row: 7,
                col: a.s,
                letters: a.w[a.s..a.s + 8].to_vec(),
                reused: bp,
                tiles: (a.s..a.s + 8).map(|c| c as u32).collect(),
            }
            .score(&prem, &blanked)
        }
        + 50;

    // recompute every play with the FINAL 35-tile blank set, for a consistent report
    let p1 = WordInst {
        dir: 'H',
        row: 7,
        col: a.opener_col,
        letters: a.w[a.opener_col..a.opener_col + 7].to_vec(),
        reused: vec![],
        tiles: (a.opener_col..a.opener_col + 7).map(|c| c as u32).collect(),
    }
    .score(&prem, &blanked)
        + 50;
    let p3 = finish_inst(&a.w, a.s, 'H', row_tiles.clone()).score(&prem, &blanked) + 50;
    let cp = 7 - b.s;
    let p4 = WordInst {
        dir: 'V',
        row: b.s,
        col: 7,
        letters: b.w[b.s..b.s + 8].to_vec(),
        reused: vec![cp],
        tiles: (b.s..b.s + 8).map(col_tile).collect(),
    }
    .score(&prem, &blanked)
        + 50;
    let p5 = finish_inst(&b.w, b.s, 'V', col_tiles.clone()).score(&prem, &blanked) + 50;

    let blanked_letters: Vec<String> = {
        let mut v: Vec<String> = blanked
            .iter()
            .map(|&id| {
                let (line, ch) = if id < 15 {
                    (format!("row7 c{}", id), a.w[id as usize] as char)
                } else if id < 100 + 15 {
                    (format!("col7 r{}", id - 100), b.w[(id - 100) as usize] as char)
                } else {
                    (format!("scaffold #{}", id - 200), '?')
                };
                format!("{} ({})", line, ch)
            })
            .collect();
        v.sort();
        v
    };

    println!(
        "P2 merge: {} ({})",
        String::from_utf8_lossy(&vw),
        if vdir == 'd' { "down" } else { "up" }
    );
    println!("merge_col = {}, opener_col = {}", a.merge_col, a.opener_col);
    println!("blanks ({}/2): {:?}", blanked.len(), blanked_letters);
    println!("\nP1 (opener)     = {}", p1);
    println!("P2 (merge turn) = {}", p2);
    println!("P3 (row x9)     = {}", p3);
    println!("P4 (col build)  = {}", p4);
    println!("P5 (col x9)     = {}", p5);
    println!("\n5-PLAY CROSS TOTAL = {}", p1 + p2 + p3 + p4 + p5);
    println!("(core P1+P3+P4+P5 ranked under A+B-only blanks = {})", core_total);

    // ---------- render the final board (blanks shown lowercase) ----------
    let mut grid = [[b'.'; 15]; 15];
    let put = |grid: &mut [[u8; 15]; 15], r: usize, c: usize, ch: u8, id: u32| {
        grid[r][c] = if blanked.contains(&id) {
            ch.to_ascii_lowercase()
        } else {
            ch
        };
    };
    for c in 0..15 {
        put(&mut grid, 7, c, a.w[c], c as u32);
    }
    for r in 0..15 {
        put(&mut grid, r, 7, b.w[r], col_tile(r));
    }
    // merge word on column mc
    let mut tid = 200u32;
    for p in 0..7 {
        let r = if vdir == 'd' { 7 + p } else { 1 + p };
        if r == 7 {
            continue; // merge tile already on row 7
        }
        put(&mut grid, r, mc, vw[p], tid);
        tid += 1;
    }
    println!("\n### Final board\n```");
    print!("   ");
    for c in 0..15 {
        print!("{:>3}", c);
    }
    println!();
    for r in 0..15 {
        print!("{:>2} ", r);
        for c in 0..15 {
            print!("  {}", grid[r][c] as char);
        }
        println!();
    }
    println!("```");
}
