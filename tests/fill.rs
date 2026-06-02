//! Dictionary-filler core: tile-bag helpers, candidate prefiltering, and real
//! Scrabble scoring. Scores are cross-checked against the known per-turn values
//! of the reference game `scrabble/v2-topology/4L4OidxbYl09QWsaGaY3.json`.

use scrabble_support::fill::{filter_candidates, turn_score, word_score};
use scrabble_support::premium::Premiums;
use scrabble_support::topology::{Overlap, Turn, Word};
use scrabble_support::words::{fits_in_bag, WordList};

fn opener(direction: char, row: usize, col: usize, len: usize) -> Turn {
    Turn { id: 1, word: Word { direction, row, col, length: len, overlaps: vec![] } }
}

fn crossing(direction: char, row: usize, col: usize, len: usize, index: usize) -> Turn {
    Turn {
        id: 2,
        word: Word {
            direction,
            row,
            col,
            length: len,
            // cross_turn/index are irrelevant to scoring (only `index` matters here).
            overlaps: vec![Overlap { index, cross_turn: 1, cross_index: 1 }],
        },
    }
}

#[test]
fn scores_match_the_reference_game() {
    let prem = Premiums::standard();

    // Turn 1: TEXASES, H from (7,1), no overlap. X on the DL at (7,3), the final
    // S on the centre DW star at (7,7) → (1+1+8*2+1+1+1+1)*2 + 50 = 94.
    let texases = opener('H', 7, 1, 7);
    assert_eq!(turn_score(&prem, &texases, "TEXASES", &[]), 94);

    // Turn 2: ACALEPHE, V from (7,4), overlap index 1 (the reused A). One DW at
    // (10,4) → (1 + 3+1+1+1+3+4+1)*2 + 50 = 80.
    let acalephe = crossing('V', 7, 4, 8, 1);
    assert_eq!(turn_score(&prem, &acalephe, "ACALEPHE", &[]), 80);

    // Turn 3: COWBERRY, H from (14,0), overlap index 5 (the reused E). Both ends
    // on TW (14,0) and (14,7), B on DL (14,3) → (3+1+4+3*2+1+1+1+4 reused E=1)*9
    // wait: base = 3+1+4+6+1+1+4 (new) + 1 (reused E) = 21; ×3×3 + 50 = 239.
    let cowberry = crossing('H', 14, 0, 8, 5);
    assert_eq!(turn_score(&prem, &cowberry, "COWBERRY", &[]), 239);
}

#[test]
fn word_score_treats_every_overlap_as_reused() {
    let prem = Premiums::standard();
    // COWBERRY on the bottom row, cols 0..=7, but with BOTH triple-word ends
    // (14,0) and (14,7) REUSED — they are crossings into earlier perpendicular
    // words. A reused tile scores face value and contributes NO word multiplier,
    // so unlike the all-new COWBERRY (×9 → 239) the word mult collapses to 1.
    // C reused(3) + O(1) + W(4) + B on DL (3×2=6) + E(1) + R(1) + R(1) + Y reused(4)
    // = 21, ×1 = 21. (word_score excludes the +50 bingo.)
    let w = Word {
        direction: 'H',
        row: 14,
        col: 0,
        length: 8,
        overlaps: vec![
            Overlap { index: 1, cross_turn: 1, cross_index: 1 },
            Overlap { index: 8, cross_turn: 2, cross_index: 1 },
        ],
    };
    assert_eq!(word_score(&prem, &w, "COWBERRY", &[]), 21);
}

#[test]
fn blanks_score_zero_at_their_position() {
    let prem = Premiums::standard();
    let texases = opener('H', 7, 1, 7);
    // Blanking the X (position 2) removes its doubled 16 from the base: the rest
    // is (1+1+0+1+1+1+1)=6, ×2 (centre DW) + 50 = 62.
    assert_eq!(turn_score(&prem, &texases, "TEXASES", &[2]), 62);
}

#[test]
fn fits_in_bag_rejects_only_the_impossible() {
    assert!(fits_in_bag("TEXASES")); // 3 S? no: S,S = 2 <= 4
    assert!(fits_in_bag("ACALEPHE"));
    // 3 Z's: bag has 1 Z + 2 blanks = 3, so still possible.
    assert!(fits_in_bag("ZZZ"));
    // 4 Z's: impossible even with both blanks.
    assert!(!fits_in_bag("ZZZZ"));
}

#[test]
fn candidate_filter_pins_letters() {
    let words = WordList::from_lines(
        ["ACALEPHE", "ABALONES", "BACKBEAT", "zzzz", "TOOLONGGG"].into_iter(),
        &[8],
    );
    let pool = words.of_len(8);
    assert!(pool.contains(&"ACALEPHE".to_string()));
    assert!(pool.contains(&"ABALONES".to_string()));
    assert!(pool.contains(&"BACKBEAT".to_string()));
    assert_eq!(pool.len(), 3, "lowercase and wrong-length dropped");

    // Pin position 0 to 'A' and position 1 to 'B' → only ABALONES.
    let got = filter_candidates(pool, &[(0, b'A'), (1, b'B')]);
    assert_eq!(got, vec!["ABALONES"]);
}
