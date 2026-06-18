//! Score the YouTube 1010-1010 board in its REAL video play order, with the two
//! pieces `game::score_game` lacks: (1) full perpendicular cross-word scoring, and
//! (2) the deferred opener — YOHIMBE (7 tiles, through centre) opens; its trailing
//! S is laid later by CALOTTES, whose play then scores the completed YOHIMBES as a
//! cross-word. Reuses the real engine throughout: `Board::lay` (auto reuse-derive),
//! `Play::word_score` -> `fill::word_score`, `place_blanks`, `Board::rack_bonus`.
//!
//! Run: cargo run --release --bin youtube_score
//!      [reports/youtube_1010.json reports/youtube_play_order.md]

use scrabble_support::board::{place_blanks, Board, Play, TileId};
use scrabble_support::draw::Support;
use scrabble_support::words::BLANKS;
use std::collections::HashSet;

/// Read a Play straight off the board: letters + tile ids from the cells, with
/// `reused` the positions already occupied before this lay (caller supplies them).
fn play_at(b: &Board, dir: char, row: usize, col: usize, len: usize, reused: Vec<usize>) -> Play {
    let mut letters = Vec::with_capacity(len);
    let mut tiles = Vec::with_capacity(len);
    for i in 0..len {
        let (r, c) = if dir == 'H' { (row, col + i) } else { (row + i, col) };
        letters.push(b.letter_at(r, c).expect("occupied"));
        tiles.push(b.id_at(r, c).expect("occupied"));
    }
    Play { dir, row, col, letters, reused, tiles }
}

/// The perpendicular cross-word a freshly-placed tile at (r,c) completes, if any
/// (length >= 2). The new tile is the only new position; all others are reused.
fn cross_word(b: &Board, r: usize, c: usize, main_dir: char) -> Option<Play> {
    let cdir = if main_dir == 'H' { 'V' } else { 'H' };
    let (mut s, mut e) = (if cdir == 'V' { r } else { c }, if cdir == 'V' { r } else { c });
    let occ = |rr: usize, cc: usize| b.letter_at(rr, cc).is_some();
    if cdir == 'V' {
        while s > 0 && occ(s - 1, c) { s -= 1; }
        while e + 1 < 15 && occ(e + 1, c) { e += 1; }
        if e == s { return None; }
        let new_pos = r - s;
        let reused = (0..=e - s).filter(|&i| i != new_pos).collect();
        Some(play_at(b, 'V', s, c, e - s + 1, reused))
    } else {
        while s > 0 && occ(r, s - 1) { s -= 1; }
        while e + 1 < 15 && occ(r, e + 1) { e += 1; }
        if e == s { return None; }
        let new_pos = c - s;
        let reused = (0..=e - s).filter(|&i| i != new_pos).collect();
        Some(play_at(b, 'H', r, s, e - s + 1, reused))
    }
}

/// Lay `order` (turn indices) with the opener `defer`red to 7 tiles, returning the
/// board and, per play, (main Play, [cross Plays], new_tile_count).
fn lay_real(
    s: &Support,
    order: &[usize],
    defer: &dyn Fn(usize) -> usize, // turn index -> #cells to actually lay this turn
) -> (Board, Vec<(Play, Vec<Play>, usize)>) {
    let mut b = Board::standard();
    let mut plays = Vec::new();
    for &t in order {
        let g = s.geoms[t];
        let lay_len = defer(t);
        let word = s.word(t);
        // which cells are new (empty) BEFORE this lay
        let cells = g.cells();
        let new_cells: Vec<(usize, usize)> =
            cells[..lay_len].iter().copied().filter(|&(r, c)| b.letter_at(r, c).is_none()).collect();
        let main = b.lay(g.dir, g.row, g.col, &word[..lay_len]).expect("legal");
        let crosses: Vec<Play> =
            new_cells.iter().filter_map(|&(r, c)| cross_word(&b, r, c, g.dir)).collect();
        plays.push((main, crosses, new_cells.len()));
    }
    (b, plays)
}

fn score(
    b: &Board,
    plays: &[(Play, Vec<Play>, usize)],
    blanked: &HashSet<TileId>,
) -> (u32, Vec<u32>) {
    let prem = b.premiums();
    let mut lines = Vec::new();
    for (main, crosses, n_new) in plays {
        let mut v = main.word_score(prem, blanked);
        for x in crosses {
            v += x.word_score(prem, blanked);
        }
        if *n_new == 7 {
            v += 50;
        }
        lines.push(v);
    }
    (lines.iter().sum(), lines)
}

/// Optimal forced-blank total + split for an already-laid board: brute every
/// (A-cell, S-cell) blank pair, return (max_total, p1, p2) over the order.
fn best_blanks(b: &Board, plays: &[(Play, Vec<Play>, usize)]) -> (u32, u32, u32) {
    let a_cells = cells_of_letter(b, b'A');
    let s_cells = cells_of_letter(b, b'S');
    let mut best = (0u32, 0u32, 0u32);
    for &(ar, ac) in &a_cells {
        for &(sr, sc) in &s_cells {
            let mut bl = HashSet::new();
            bl.insert(b.id_at(ar, ac).unwrap());
            bl.insert(b.id_at(sr, sc).unwrap());
            if place_blanks(&b.tiles(), BLANKS, &|id| if bl.contains(&id) { 0 } else { 1 }).is_none() {
                continue;
            }
            let (tot, lines) = score(b, plays, &bl);
            if tot > best.0 {
                let p1: u32 = lines.iter().step_by(2).sum();
                let p2: u32 = lines.iter().skip(1).step_by(2).sum();
                best = (tot, p1, p2);
            }
        }
    }
    best
}

/// DFS over all legal lay-7 orders (YOHIMBES laid as its 7-cell YOHIMBE so it can
/// open). For each, score defer+cross with optimal blanks; track the best total
/// and any final 1010/1010 draw (P2 banks rack 6).
fn search(s: &Support) {
    let yoh = (0..s.geoms.len()).find(|&t| s.word(t) == b"YOHIMBES").unwrap();
    let defer = |t: usize| if t == yoh { 7 } else { s.geoms[t].len };
    // cell-set per turn (YOHIMBES drops its trailing S so the opener lays 7)
    let cellset: Vec<Vec<(usize, usize)>> =
        (0..s.geoms.len()).map(|t| s.geoms[t].cells()[..defer(t)].to_vec()).collect();

    let m = s.geoms.len();
    let mut covered = [[0u16; 15]; 15];
    let mut placed = vec![false; m];
    let mut order = Vec::with_capacity(m);
    let mut stats = (0u64, 0u32, 0u32, 0u32, 0u64); // orders, max_total, mt_p1, mt_p2, draws@1010

    fn dfs(
        s: &Support,
        cellset: &[Vec<(usize, usize)>],
        defer: &dyn Fn(usize) -> usize,
        covered: &mut [[u16; 15]; 15],
        placed: &mut [bool],
        order: &mut Vec<usize>,
        st: &mut (u64, u32, u32, u32, u64),
    ) {
        let m = cellset.len();
        if order.len() == m {
            st.0 += 1;
            let (b, plays) = lay_real(s, order, defer);
            let (tot, p1, p2) = best_blanks(&b, &plays);
            if tot > st.1 {
                st.1 = tot;
                st.2 = p1;
                st.3 = p2;
            }
            if p1 == 1010 && p2 + 6 == 1010 {
                st.4 += 1;
            }
            return;
        }
        for t in 0..m {
            if placed[t] {
                continue;
            }
            let cov = cellset[t].iter().filter(|&&(r, c)| covered[r][c] > 0).count();
            if cov != cellset[t].len() - 7 {
                continue;
            }
            placed[t] = true;
            for &(r, c) in &cellset[t] {
                covered[r][c] += 1;
            }
            order.push(t);
            dfs(s, cellset, defer, covered, placed, order, st);
            order.pop();
            for &(r, c) in &cellset[t] {
                covered[r][c] -= 1;
            }
            placed[t] = false;
        }
    }
    dfs(s, &cellset, &defer, &mut covered, &mut placed, &mut order, &mut stats);
    println!("legal orders: {}", stats.0);
    println!("MAX board total over all orders = {}  (P1={} P2={})", stats.1, stats.2, stats.3);
    println!("orders that finish 1010/1010 (rack 6 to P2): {}", stats.4);
    println!("=> need board total 2014 (P1 1010, P2 1004) for a 2020 tie; max achievable = {}", stats.1);
}

/// Brute-force every choice of the 2 unplayed (rack) tiles out of the 100-tile
/// bag. For each, the other 98 must tile the board using <=2 blanks; the blanks
/// fall on the deficit letters (their cells brute-forced); rack = face value of
/// the 2 unplayed tiles. Report any (leftover, blanks) giving a 1010/1010 draw.
fn brute_rack(s: &Support) {
    use scrabble_support::words::{BAG, VALUES};
    let yoh = (0..s.geoms.len()).find(|&t| s.word(t) == b"YOHIMBES").unwrap();
    let defer = |t: usize| if t == yoh { 7 } else { s.geoms[t].len };
    let (b, plays) = lay_real(s, &(0..s.geoms.len()).collect::<Vec<_>>(), &defer); // any order to read glyphs
    // re-lay in REAL order for scoring
    let order: Vec<usize> = std::fs::read_to_string("reports/youtube_play_order.md")
        .expect("order").lines().map(str::trim).filter(|l| !l.is_empty())
        .map(|w| (0..s.geoms.len()).find(|&t| String::from_utf8(s.word(t)).unwrap() == w).unwrap())
        .collect();
    let (b, plays) = lay_real(s, &order, &defer);

    // board glyph counts G[L]
    let mut g = [0u32; 26];
    for &(_, ch) in &b.tiles() {
        g[(ch - b'A') as usize] += 1;
    }
    // cells by letter (for blank placement)
    let cells: Vec<Vec<(usize, usize)>> =
        (0..26).map(|l| cells_of_letter(&b, b'A' + l as u8)).collect();

    let mut feasible = 0u64;
    let mut hits = 0u64;
    let mut best_draw_common = 0u32; // best p1 where p1==p2+rack
    // 27 "letters": 0..26 real, 26 = blank
    for l1 in 0..27usize {
        for l2 in l1..27 {
            // leftover multiset
            let mut left_real = [0u32; 26];
            let mut left_blank = 0u32;
            for &l in &[l1, l2] {
                if l == 26 { left_blank += 1 } else { left_real[l] += 1 }
            }
            // feasibility: available real = BAG - leftover_real >= 0; deficit covered by blanks
            if (0..26).any(|l| left_real[l] > BAG[l] as u32) { continue; }
            let deficit: u32 = (0..26)
                .map(|l| g[l].saturating_sub(BAG[l] as u32 - left_real[l]))
                .sum();
            let blanks_to_place = 2 - left_blank;
            if deficit != blanks_to_place { continue; }
            feasible += 1;
            let rack: u32 = (0..26).map(|l| left_real[l] * VALUES[l]).sum();
            // letters that must be blanked, with counts
            let blank_letters: Vec<(usize, u32)> = (0..26)
                .map(|l| (l, g[l].saturating_sub(BAG[l] as u32 - left_real[l])))
                .filter(|&(_, d)| d > 0)
                .collect();
            // enumerate blank-cell choices (small: at most 2 letters, few cells each)
            let combos = blank_cell_combos(&b, &blank_letters, &cells);
            let mut best_here = (0u32, 0u32, 0u32);
            for bl in &combos {
                let (tot, lines) = score(&b, &plays, bl);
                let p1: u32 = lines.iter().step_by(2).sum();
                let p2: u32 = lines.iter().skip(1).step_by(2).sum();
                if p1 == p2 + rack {
                    if p1 == 1010 { hits += 1; }
                    if p1 > best_draw_common { best_draw_common = p1; }
                }
                if tot > best_here.0 { best_here = (tot, p1, p2); }
            }
            let leftover_str = |l: usize| if l == 26 { "blank".to_string() } else { ((b'A' + l as u8) as char).to_string() };
            println!(
                "leftover {{{}, {}}} rack={:>2}  best total={} (P1={} P2={}) -> final P2={}",
                leftover_str(l1), leftover_str(l2), rack,
                best_here.0, best_here.1, best_here.2, best_here.2 + rack
            );
        }
    }
    println!("\nfeasible leftover choices (of C(102,2)): {feasible}");
    println!("choices that finish 1010/1010: {hits}");
    println!("best achievable common draw score: {best_draw_common}");
}

/// All ways to pick the blank cells: for each (letter, count) choose `count`
/// distinct cells of that letter; cartesian-product across letters.
fn blank_cell_combos(
    b: &Board,
    blank_letters: &[(usize, u32)],
    cells: &[Vec<(usize, usize)>],
) -> Vec<HashSet<TileId>> {
    // only single-blank-per-letter cases arise here (deficit 1 on A and on S),
    // but handle counts generally via simple recursion over letters.
    fn rec(
        i: usize,
        bl: &[(usize, u32)],
        cells: &[Vec<(usize, usize)>],
        cur: &mut Vec<(usize, usize)>,
        out: &mut Vec<Vec<(usize, usize)>>,
    ) {
        if i == bl.len() {
            out.push(cur.clone());
            return;
        }
        let (l, cnt) = bl[i];
        // choose `cnt` cells from cells[l] (cnt is 1 or 2 here)
        let cs = &cells[l];
        if cnt == 1 {
            for &c in cs {
                cur.push(c);
                rec(i + 1, bl, cells, cur, out);
                cur.pop();
            }
        } else {
            for a in 0..cs.len() {
                for bb in a + 1..cs.len() {
                    cur.push(cs[a]);
                    cur.push(cs[bb]);
                    rec(i + 1, bl, cells, cur, out);
                    cur.pop();
                    cur.pop();
                }
            }
        }
    }
    let mut out = Vec::new();
    rec(0, blank_letters, cells, &mut Vec::new(), &mut out);
    out.into_iter()
        .map(|v| v.into_iter().map(|(r, c)| b.id_at(r, c).unwrap()).collect())
        .collect()
}

fn main() {
    let args: Vec<String> = std::env::args().collect();
    if args.get(1).map(String::as_str) == Some("brute") {
        let s = Support::from_witness_json(
            &std::fs::read_to_string("reports/youtube_1010.json").expect("witness"),
        );
        brute_rack(&s);
        return;
    }
    if args.get(1).map(String::as_str) == Some("search") {
        let s = Support::from_witness_json(
            &std::fs::read_to_string("reports/youtube_1010.json").expect("witness"),
        );
        search(&s);
        return;
    }
    let witness = args.get(1).map_or("reports/youtube_1010.json", |s| s);
    let order_md = args.get(2).map_or("reports/youtube_play_order.md", |s| s);

    let s = Support::from_witness_json(&std::fs::read_to_string(witness).expect("witness"));
    // map word -> turn index
    let name = |t: usize| String::from_utf8(s.word(t)).unwrap();
    let idx = |w: &str| (0..s.geoms.len()).find(|&t| name(t) == w).unwrap_or_else(|| panic!("no {w}"));
    let order: Vec<usize> = std::fs::read_to_string(order_md)
        .expect("order")
        .lines()
        .map(str::trim)
        .filter(|l| !l.is_empty())
        .map(idx)
        .collect();
    assert_eq!(order.len(), s.geoms.len(), "order lists every word once");

    // The opener YOHIMBES lays only its first 7 cells (YOHIMBE); its S is deferred.
    let yoh = idx("YOHIMBES");
    let defer = |t: usize| if t == yoh { 7 } else { s.geoms[t].len };

    let (b, plays) = lay_real(&s, &order, &defer);

    // Blanks are forced: the board has one surplus A and one surplus S. Brute-force
    // all (A-cell, S-cell) blank choices and keep the MAX-scoring (provably optimal).
    let a_cells: Vec<(usize, usize)> = cells_of_letter(&b, b'A');
    let s_cells: Vec<(usize, usize)> = cells_of_letter(&b, b'S');
    let mut best: Option<(u32, HashSet<TileId>, Vec<u32>)> = None;
    for &(ar, ac) in &a_cells {
        for &(sr, sc) in &s_cells {
            let mut bl = HashSet::new();
            bl.insert(b.id_at(ar, ac).unwrap());
            bl.insert(b.id_at(sr, sc).unwrap());
            // a valid single-set placement still must clear the bag deficit
            if place_blanks(&b.tiles(), BLANKS, &|id| if bl.contains(&id) { 0 } else { 1 }).is_none() {
                continue;
            }
            let (tot, lines) = score(&b, &plays, &bl);
            if best.as_ref().map_or(true, |(t, _, _)| tot > *t) {
                best = Some((tot, bl, lines));
            }
        }
    }
    let (board_total, blanked, lines) = best.expect("a blank placement");
    let rack = b.rack_bonus(&blanked);

    let mut p1 = 0u32;
    let mut p2 = 0u32;
    println!("real video order — deferred-opener + cross-word scoring:\n");
    for (k, (&t, &v)) in order.iter().zip(lines.iter()).enumerate() {
        let who = if k % 2 == 0 { "P1" } else { "P2" };
        if k % 2 == 0 { p1 += v } else { p2 += v }
        println!("  {:>2} {} {:<10} -> {}", k + 1, who, name(t), v);
    }
    println!("\nboard total = {board_total}  (P1={p1}  P2={p2})");
    println!("rack bonus  = {rack}  (banked by P2, the out-player)");
    println!("FINAL: P1 = {p1}   P2 = {}   total = {}", p2 + rack, p1 + p2 + rack);
    println!("draw = {}", p1 == p2 + rack);
}

fn cells_of_letter(b: &Board, letter: u8) -> Vec<(usize, usize)> {
    let mut out = Vec::new();
    for r in 0..15 {
        for c in 0..15 {
            if b.letter_at(r, c) == Some(letter) {
                out.push((r, c));
            }
        }
    }
    out
}
