//! Emit a concrete **perfect drawn game** report for one support witness: the
//! best drawing alternating schedule found by the ADR-0010 draw search, rendered
//! play-by-play with the P1/P2 colouring, running finals, and the end-game rack
//! bonus that the out-player (P2) banks. Writes Markdown to stdout.
//!
//! Run: cargo run --release --bin draw_report reports/pinwheel_5.json [> reports/draw829.md]

use scrabble_support::draw::Support;
use scrabble_support::game;

fn main() {
    let path = std::env::args().nth(1).expect("usage: draw_report <witness.json>");
    let name = path.rsplit('/').next().unwrap_or(&path).trim_end_matches(".json").to_string();
    let json = std::fs::read_to_string(&path).expect("read witness");
    let s = Support::from_witness_json(&json);
    assert_eq!(s.geoms.len(), 14, "expected a 14-turn support");

    let total = s.score_order(&(0..14).collect::<Vec<_>>()).total;
    // Exhaustive (no early-stop) so the reported draw is the exact maximum.
    let best = s.best_draw(u64::MAX, None, None).unwrap_or_else(|| {
        println!("# No perfect drawn game on {name}\n\nTotal {total} — no legal alternating schedule draws (see research/0032).");
        std::process::exit(0);
    });

    let (board, turns) = s.lay_order(&best.order);
    let g = game::score_game(&board, &turns);
    let sw = |b: &[u8]| String::from_utf8_lossy(b).into_owned();

    let mut out = String::new();
    out.push_str(&format!("# Perfect drawn game — {name} — common score **{}**\n\n", best.common));
    out.push_str(&format!(
        "A vanilla 2-player perfect game (m=14, K=7) whose two final scores are **equal**. \
         Strict alternation: **P1** plays the odd plays (1,3,…,13), **P2** the even (2,4,…,14). \
         P2 is the out-player and banks **2×** P1's leftover rack = {} point(s) \
         (vanilla going-out rule; ADR-0009/0010).\n\n",
        g.rack_bonus
    ));
    out.push_str(&format!(
        "- **final(P1) = {p1}**, **final(P2) = {p2} + {bonus} rack bonus = {p1}** ⇒ **DRAW at {p1}**\n",
        p1 = best.status.p1_sum, p2 = best.status.p2_sum, bonus = g.rack_bonus
    ));
    out.push_str(&format!(
        "- Board total {} = 2 × {} (zero balance tax — the full board splits evenly)\n\n",
        g.total, best.common
    ));

    out.push_str("### Final board\n```\n");
    out.push_str(&board.render(&g.blanked));
    out.push_str("```\n_lowercase = blank tile (scores 0)._\n\n");

    out.push_str("### Schedule (legal alternating play order)\n\n");
    out.push_str("| # | player | word | dir | at (r,c) | score | P1 running | P2 running |\n");
    out.push_str("|--:|:------:|------|:---:|:--------:|------:|-----------:|-----------:|\n");
    let mut p1 = 0u32;
    let mut p2 = 0u32;
    for (k, (&t, (_, score))) in best.order.iter().zip(g.lines.iter()).enumerate() {
        let geom = s.geoms[t];
        let player = if k % 2 == 0 { "P1" } else { "P2" };
        if k % 2 == 0 {
            p1 += score;
        } else {
            p2 += score;
        }
        out.push_str(&format!(
            "| {} | {} | **{}** | {} | ({},{}) | {} | {} | {} |\n",
            k + 1, player, sw(&s.word(t)), geom.dir, geom.row, geom.col, score, p1, p2
        ));
    }
    out.push_str(&format!(
        "| | P2 | _end-game rack bonus_ | | | {} | {} | {} |\n",
        g.rack_bonus, p1, p2 + g.rack_bonus
    ));
    out.push_str(&format!(
        "\n**final(P1) = {} = final(P2) = {} + {} = {}.** Drawn game.\n",
        p1, p2, g.rack_bonus, p2 + g.rack_bonus
    ));

    print!("{out}");
}
