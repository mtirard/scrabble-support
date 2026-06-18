//! Whole-game scoring: composes the per-turn word scores, the per-turn `+50`
//! bingo, score-aware blank resolution, and the ADR-0009 end-game rack bonus into
//! the final score of a completed perfect game — the project's actual output.
//!
//! This is the module RFC-0001 extracts from the eight copy-pasted spike scorers.
//! It returns **data, not strings**: callers keep their own report formatting and
//! geometry (`all_words`). The rack bonus is **unconditional** — there is no
//! opt-out, by design (see RFC-0001): a completed game always banks it, so the
//! "score a finished game without the bonus" drift the bins fell into is made
//! unrepresentable here.

use crate::board::{place_blanks, Board, Play, TileId};
use crate::words::BLANKS;
use std::collections::{HashMap, HashSet};

/// The scored result of a completed perfect game.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct GameScore {
    /// Per-turn `(label, score)`, in schedule order: `Σ word_scores + 50`.
    pub lines: Vec<(String, u32)>,
    /// `Σ lines + rack_bonus` — the rack bonus is always folded in.
    pub total: u32,
    /// ADR-0009 end-game rack bonus, unconditional for a completed game.
    pub rack_bonus: u32,
    /// The ≤2 resolved blanks (score-aware), for render + validation.
    pub blanked: HashSet<TileId>,
}

/// Score a completed perfect game, resolving the ≤2 blanks score-aware (the
/// premium-maximising placement). The rack bonus is ALWAYS applied — there is no
/// opt-out, by design (RFC-0001). Delegates to [`score_game_with_blanks`] for the
/// scoring itself, so the two paths can never drift.
pub fn score_game(board: &Board, turns: &[(String, Vec<Play>)]) -> GameScore {
    let flat: Vec<Play> = turns.iter().flat_map(|(_, ws)| ws.iter().cloned()).collect();
    let blanked = score_aware_blanks(board, &flat);
    score_game_with_blanks(board, turns, &blanked)
}

/// Score a completed perfect game with the blanks supplied AS GIVEN (no score-aware
/// re-derivation) — for a game whose actual blank placement is known and is *not*
/// the premium-maximising one (e.g. a reconstructed real game). Each turn scores
/// `Σ word_scores + 50`; the end-game rack bonus is **doubled** — the out-player
/// banks twice the opponent's leftover rack (vanilla going-out rule) — and always
/// folded into `total`.
pub fn score_game_with_blanks(
    board: &Board,
    turns: &[(String, Vec<Play>)],
    blanked: &HashSet<TileId>,
) -> GameScore {
    let prem = board.premiums();
    let mut total = 0u32;
    let lines: Vec<(String, u32)> = turns
        .iter()
        .map(|(label, words)| {
            let v: u32 = words.iter().map(|w| w.word_score(prem, blanked)).sum::<u32>() + 50;
            total += v;
            (label.clone(), v)
        })
        .collect();

    let rack_bonus = 2 * board.rack_bonus(blanked);
    total += rack_bonus;

    GameScore { lines, total, rack_bonus, blanked: blanked.clone() }
}

/// The draw analysis of a scored game under the ADR-0010 fixed-alternation
/// schedule (P1 = odd plays 1,3,…; P2 = even plays 2,4,…).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct DrawStatus {
    /// `final(P1) == final(P2)`, i.e. `p1_sum == p2_sum + rack_bonus` (P2 goes
    /// out on play 14 and banks P1's leftover rack — ADR-0010).
    pub is_draw: bool,
    /// P1's play-sum: the odd plays (1,3,…,13) = even 0-based line indices.
    pub p1_sum: u32,
    /// P2's play-sum: the even plays (2,4,…,14) = odd 0-based line indices.
    pub p2_sum: u32,
    /// `total` even ⇒ an even split of `Σ finals` into two equal scores can exist.
    pub parity_feasible: bool,
}

/// Split a scored game by schedule parity (P1 = odd plays, P2 = even plays) for
/// the ADR-0010 draw search. The end-game rack bonus is banked by P2 (it goes out
/// on the final, even, play), so a draw is `p1_sum == p2_sum + rack_bonus`.
pub fn analyse_draw(score: &GameScore) -> DrawStatus {
    let mut p1_sum = 0u32;
    let mut p2_sum = 0u32;
    for (i, (_, v)) in score.lines.iter().enumerate() {
        if i % 2 == 0 {
            p1_sum += v; // play 1,3,… (P1)
        } else {
            p2_sum += v; // play 2,4,… (P2)
        }
    }
    DrawStatus {
        is_draw: p1_sum == p2_sum + score.rack_bonus,
        p1_sum,
        p2_sum,
        parity_feasible: score.total.is_multiple_of(2),
    }
}

/// Move the canonical score-aware blank resolution here from the spike bins: for
/// each placed tile, the premium value it would forfeit if turned into a blank;
/// [`place_blanks`] then blanks the ≤2 deficit letters' lowest-cost occurrences.
fn score_aware_blanks(board: &Board, plays: &[Play]) -> HashSet<TileId> {
    let prem = board.premiums();
    let nb = HashSet::new();
    let mut loss: HashMap<TileId, u32> = HashMap::new();
    for play in plays {
        let base = play.word_score(prem, &nb);
        for &t in &play.tiles {
            let one: HashSet<TileId> = [t].into_iter().collect();
            let drop = base - play.word_score(prem, &one);
            *loss.entry(t).or_insert(0) += drop;
        }
    }
    place_blanks(&board.tiles(), BLANKS, &|id| *loss.get(&id).unwrap_or(&0))
        .expect("a completed perfect game lays ≤2 blanks' worth of deficit")
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn single_turn_scores_word_plus_bingo_plus_unconditional_rack_bonus() {
        // "AB" on two premium-free centre-row cells: word_score 1+3 = 4, +50 bingo.
        let mut b = Board::standard();
        let p = b.lay('H', 7, 1, b"AB").unwrap();
        let turns = vec![("opener".to_string(), vec![p])];

        let g = score_game(&b, &turns);

        // Rack bonus = 2× (full 187-point bag minus the 4 placed points) = 2×183 = 366.
        assert_eq!(g.rack_bonus, 2 * 183, "out-player banks 2× the unplaced bag face value");
        assert_eq!(g.lines, vec![("opener".to_string(), 54)]);
        assert_eq!(g.total, 54 + 2 * 183);
    }

    #[test]
    fn score_game_with_blanks_banks_double_the_specified_leftover_rack() {
        // The out-player banks TWICE the opponent's leftover rack (vanilla going-out
        // rule). "AB" alone leaves 187-4 face value unplaced; banked at ×2 = 366.
        // The blanks are taken AS GIVEN here (no score-aware re-derivation): an empty
        // set means both bag letters score in full.
        let mut b = Board::standard();
        let p = b.lay('H', 7, 1, b"AB").unwrap();
        let turns = vec![("opener".to_string(), vec![p])];

        let g = score_game_with_blanks(&b, &turns, &HashSet::new());

        assert_eq!(g.rack_bonus, 2 * (187 - 4), "out-player banks 2× the leftover rack");
        assert_eq!(g.lines, vec![("opener".to_string(), 54)]);
        assert_eq!(g.total, 54 + 2 * (187 - 4));
    }

    #[test]
    fn placed_blank_scores_zero_in_both_word_and_rack_bonus() {
        // Two turns, all on premium-free centre-row cells (cols {0,3,7,11,14} carry
        // premiums; 1,2,4,5 are plain). "ZZ" needs 2 Z tiles but the bag holds 1, so
        // one Z is forced to a blank — it must score 0 in its word *and* leave the
        // bag's single real Z unplaced.
        let mut b = Board::standard();
        let p1 = b.lay('H', 7, 1, b"AB").unwrap();
        let p2 = b.lay('H', 7, 4, b"ZZ").unwrap();
        let turns = vec![("ab".to_string(), vec![p1]), ("zz".to_string(), vec![p2])];

        let g = score_game(&b, &turns);

        assert_eq!(g.blanked.len(), 1, "exactly one Z forced to a blank");
        // "ZZ": one Z blanked (0) + one real Z (10), +50 bingo = 60.
        assert_eq!(g.lines, vec![("ab".to_string(), 54), ("zz".to_string(), 60)]);
        // Placed face value: A1 + B3 + one real Z10 = 14 (blanked Z excluded); the
        // out-player banks 2× the (187 − 14) leftover.
        assert_eq!(g.rack_bonus, 2 * (187 - 14));
        assert_eq!(g.total, 54 + 60 + 2 * (187 - 14));
    }

    fn scored(lines: &[u32], rack_bonus: u32) -> GameScore {
        let lines: Vec<(String, u32)> =
            lines.iter().enumerate().map(|(i, &v)| (format!("play{}", i + 1), v)).collect();
        let total = lines.iter().map(|(_, v)| v).sum::<u32>() + rack_bonus;
        GameScore { lines, total, rack_bonus, blanked: HashSet::new() }
    }

    #[test]
    fn analyse_draw_splits_odd_even_plays_with_bonus_on_p2() {
        // P1 (plays 1,3 ⇒ idx 0,2) = 10+0; P2 (play 2 ⇒ idx 1) = 4; bonus 6.
        // final(P1)=10, final(P2)=4+6=10 ⇒ a draw. total 20 even ⇒ feasible.
        let g = scored(&[10, 4, 0], 6);
        let d = analyse_draw(&g);

        assert_eq!(d.p1_sum, 10);
        assert_eq!(d.p2_sum, 4);
        assert!(d.is_draw, "p1_sum == p2_sum + rack_bonus");
        assert!(d.parity_feasible, "total 20 is even");
    }

    /// Read a `Play` straight off the board: letters + tile ids from the cells,
    /// `reused` supplied explicitly (mirrors the spike bins' `word_at`).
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

    /// Reconstruct the bottom-edge 2921 record board from its rendered grid
    /// (reports/spike_x27_bottom.md) and its 14 turns in the all_words layout
    /// (sep [1,3,8,11] ⇒ single col2, pairs (9,10)+(12,13), triple [4,5,6]
    /// OuterFirst; finish seed col 11, build cols 6..13). Pins the project's
    /// headline output through the extracted scorer, rack bonus included.
    #[test]
    fn bottom_edge_record_scores_2921() {
        let mut b = Board::standard();
        b.lay('H', 14, 0, b"OXYPHENBUTAZONE").unwrap(); // ×27 fill
        b.lay('H', 7, 0, b"QUARTERMASTERS").unwrap(); // spine
        b.lay('H', 0, 0, b"BRACHYPINAKOIDS").unwrap(); // ×9 finish
        for (col, word) in [
            (2, b"ANTILOGY"),
            (4, b"TABOULEH"),
            (5, b"EJECTIVE"),
            (6, b"RIGAUDON"),
            (9, b"SOLIDEST"),
            (10, b"TRIFOLIA"),
            (12, b"RENEGADO"),
            (13, b"SEAWOMEN"),
        ] {
            b.lay('V', 7, col, word).unwrap();
        }
        b.lay('V', 0, 11, b"OVERFINE").unwrap(); // top-seed descender
        assert_eq!(b.tiles().len(), 98, "a perfect game lays 98 tiles");

        // Incidentals: a pair's right column lays 7 two-letter cross-words (rows
        // 8..=14); the OuterFirst triple's middle column lays 7 trigrams.
        let pair_inc = |b: &Board, cl: usize| (1..=7).map(|p| word_at(b, 'H', 7 + p, cl, 2, vec![0])).collect::<Vec<_>>();
        let tri_inc = |b: &Board| (1..=7).map(|p| word_at(b, 'H', 7 + p, 4, 3, vec![0, 2])).collect::<Vec<_>>();

        let mut turns: Vec<(String, Vec<Play>)> = vec![
            ("P1  opener".into(), vec![word_at(&b, 'H', 7, 7, 7, vec![])]),
            ("P2  spine ext".into(), vec![word_at(&b, 'H', 7, 0, 14, (7..14).collect())]),
            ("P3  single col 2".into(), vec![word_at(&b, 'V', 7, 2, 8, vec![0])]),
            ("P4  pair col 9".into(), vec![word_at(&b, 'V', 7, 9, 8, vec![0])]),
        ];
        let mut p5 = vec![word_at(&b, 'V', 7, 10, 8, vec![0])];
        p5.extend(pair_inc(&b, 9));
        turns.push(("P5  pair col 10 (+inc)".into(), p5));
        turns.push(("P6  pair col 12".into(), vec![word_at(&b, 'V', 7, 12, 8, vec![0])]));
        let mut p7 = vec![word_at(&b, 'V', 7, 13, 8, vec![0])];
        p7.extend(pair_inc(&b, 12));
        turns.push(("P7  pair col 13 (+inc)".into(), p7));
        turns.push(("P8  triple col 4".into(), vec![word_at(&b, 'V', 7, 4, 8, vec![0])]));
        turns.push(("P9  triple col 6".into(), vec![word_at(&b, 'V', 7, 6, 8, vec![0])]));
        let mut p10 = vec![word_at(&b, 'V', 7, 5, 8, vec![0])];
        p10.extend(tri_inc(&b));
        turns.push(("P10 triple col 5 (+7 trigrams)".into(), p10));
        turns.push(("P** ×27 FILL".into(), vec![word_at(&b, 'H', 14, 0, 15, vec![2, 4, 5, 6, 9, 10, 12, 13])]));
        turns.push(("P** top-seed col 11".into(), vec![word_at(&b, 'V', 0, 11, 8, vec![7])]));
        turns.push(("P** ×3 build".into(), vec![word_at(&b, 'H', 0, 6, 8, vec![5])]));
        turns.push(("P** ×9 FINISH".into(), vec![word_at(&b, 'H', 0, 0, 15, (6..14).collect())]));
        assert_eq!(turns.len(), 14, "14 plays");

        let g = score_game(&b, &turns);

        // Every per-turn score matches the published report, line for line.
        let scores: Vec<u32> = g.lines.iter().map(|(_, v)| *v).collect();
        assert_eq!(scores, vec![70, 128, 76, 62, 94, 72, 106, 70, 63, 127, 1508, 80, 95, 365]);
        // Leftover T(1)+W(4) = 5 face value; the out-player banks it doubled = 10.
        assert_eq!(g.rack_bonus, 2 * 5, "2× leftover T(1)+W(4), both blanks placed");
        assert_eq!(g.total, 2926, "2916 play-sum + 10 doubled rack bonus");
    }

    #[test]
    fn analyse_draw_parity_gate_rejects_odd_total() {
        // total = 10+5+6 = 21 (odd) ⇒ no even split can exist; not a draw either.
        let g = scored(&[10, 5], 6);
        let d = analyse_draw(&g);

        assert!(!d.parity_feasible, "odd total is parity-locked out");
        assert!(!d.is_draw);
    }
}
