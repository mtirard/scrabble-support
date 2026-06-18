//! Probe a support witness whose turn array is not itself a legal lay order
//! (e.g. the YouTube 1010 board, which has two 7-cell words so there is no
//! unique opener). Sizes the legal-schedule space, then runs the exact draw
//! search and prints the board total, best common draw, and the schedule.
//!
//! Run: cargo run --release --bin draw_probe reports/youtube_1010.json

use scrabble_support::draw::Support;
use scrabble_support::game;

fn main() {
    let path = std::env::args().nth(1).expect("usage: draw_probe <witness.json>");
    let json = std::fs::read_to_string(&path).expect("read witness");
    let s = Support::from_witness_json(&json);
    println!("turns: {}  seven-cell words: {}", s.geoms.len(), s.geoms.iter().filter(|g| g.len == 7).count());

    let (count, capped) = s.count_orders(50_000_000);
    println!("legal alternating schedules: {count}{}", if capped { "+ (capped)" } else { "" });

    let best = match s.best_draw(u64::MAX, None, None) {
        Some(b) => b,
        None => {
            println!("NO drawing schedule on this geometry.");
            return;
        }
    };
    let (board, turns) = s.lay_order(&best.order);
    let g = game::score_game(&board, &turns);
    println!("board total = {}  (= 2 x {} would be a perfect even split)", g.total, g.total / 2);
    println!("best common draw = {}   p1={} p2={} rack_bonus={}", best.common, best.status.p1_sum, best.status.p2_sum, g.rack_bonus);
    println!("is_draw = {}", best.status.is_draw);
    println!("\nschedule (P1 = odd plays, P2 = even):");
    for (k, (&t, (_, sc))) in best.order.iter().zip(g.lines.iter()).enumerate() {
        let gm = s.geoms[t];
        let w = String::from_utf8_lossy(&s.word(t)).into_owned();
        println!("  {:>2} {} {:<10} {} ({},{}) len{} -> {}", k + 1, if k % 2 == 0 { "P1" } else { "P2" }, w, gm.dir, gm.row, gm.col, gm.len, sc);
    }
    println!("\nfinal board:\n{}", board.render(&g.blanked));
}
