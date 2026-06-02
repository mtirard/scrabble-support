//! Realise a clean crossing-tree topology into actual CSW21 words with a real
//! score. The pure pieces here — per-turn scoring and candidate prefiltering —
//! are the same ones the incremental Clingo driver (added on top) relies on.
//!
//! Scoring is the real Scrabble rule (port of `scrabble/v2-topology` helpers.wl
//! `computeTurnScore`): premiums apply to *newly placed* tiles only; the single
//! overlap tile is reused, so it scores face value with no multiplier and does
//! not contribute to the word multiplier; +50 bingo bonus every turn.

use crate::premium::Premiums;
use crate::topology::{Turn, Word};
use crate::words::{li, VALUES};

/// Board cells a word occupies, in word order.
pub fn word_cells(word: &Word) -> Vec<(usize, usize)> {
    (0..word.length)
        .map(|i| match word.direction {
            'H' => (word.row, word.col + i),
            'V' => (word.row + i, word.col),
            d => panic!("bad direction {d}"),
        })
        .collect()
}

/// Board cells a turn's played word occupies, in word order.
pub fn turn_cells(turn: &Turn) -> Vec<(usize, usize)> {
    word_cells(&turn.word)
}

/// Premium-aware score of one `word` with letters `letters`, *without* the bingo
/// bonus. `blanks` lists 0-based positions that are blank tiles (score 0).
/// Reused cells (`word.overlaps`) score face value with no letter/word
/// multiplier and do not contribute to the word multiplier — they are tiles
/// already on the board, paid for once when first laid. `letters` must have
/// length `word.length` and be uppercase ASCII.
pub fn word_score(prem: &Premiums, word: &Word, letters: &str, blanks: &[usize]) -> u32 {
    let cells = word_cells(word);
    let bytes = letters.as_bytes();
    debug_assert_eq!(bytes.len(), word.length);

    let mut base = 0u32;
    let mut word_mult = 1u32;
    for (i, &(r, c)) in cells.iter().enumerate() {
        let val = if blanks.contains(&i) {
            0
        } else {
            VALUES[li(bytes[i])]
        };
        if word.overlaps.iter().any(|o| o.index - 1 == i) {
            // Reused tile: face value, no letter or word multiplier.
            base += val;
            continue;
        }
        // Newly placed tile: letter then word premiums apply.
        let letter_mult = if prem.tl.get(r, c) {
            3
        } else if prem.dl.get(r, c) {
            2
        } else {
            1
        };
        base += val * letter_mult;
        if prem.tw.get(r, c) {
            word_mult *= 3;
        } else if prem.dw.get(r, c) {
            word_mult *= 2;
        }
    }
    base * word_mult
}

/// Score of playing `letters` on `turn`: the played word's score plus the +50
/// bingo bonus (one per play). Parallel-adjacency cross-words would add their
/// own `word_score` terms here.
pub fn turn_score(prem: &Premiums, turn: &Turn, letters: &str, blanks: &[usize]) -> u32 {
    word_score(prem, &turn.word, letters, blanks) + 50
}

/// Keep only words satisfying every `(0-based position, letter byte)` pin — the
/// letters a turn's word is already forced to carry by its committed crossing
/// neighbours. Mirrors V2's `filterWordsByConstraints` (which cut pools 65–94%).
pub fn filter_candidates<'a>(words: &'a [String], fixed: &[(usize, u8)]) -> Vec<&'a str> {
    words
        .iter()
        .filter(|w| {
            let b = w.as_bytes();
            fixed.iter().all(|&(pos, ch)| b[pos] == ch)
        })
        .map(String::as_str)
        .collect()
}
