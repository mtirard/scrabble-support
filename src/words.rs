//! CSW21 dictionary plus the standard tile bag and tile point values — the
//! letter-level data the dictionary filler needs. Letters are indexed 0..26 for
//! A..Z. Mirrors the tables in `scrabble/v2-topology/helpers.wl`.

use std::collections::{HashMap, HashSet};
use std::fs;
use std::io;

/// Tile counts of the 98 letter tiles (the 2 blanks are tracked separately).
pub const BAG: [u8; 26] = [
    9, 2, 2, 4, 12, 2, 3, 2, 9, 1, 1, 4, 2, 6, 8, 2, 1, 6, 4, 6, 4, 2, 2, 1, 2, 1,
];
/// Point value of each letter tile.
pub const VALUES: [u32; 26] = [
    1, 3, 3, 2, 1, 4, 2, 4, 1, 8, 5, 1, 3, 1, 1, 3, 10, 1, 1, 1, 1, 4, 4, 8, 4, 10,
];
/// Number of blank tiles in the bag (wildcards: any letter, scores 0).
pub const BLANKS: u32 = 2;

/// Letter index of an uppercase ASCII byte (`b'A'` -> 0).
#[inline]
pub fn li(b: u8) -> usize {
    (b - b'A') as usize
}

/// Per-letter counts of a word, indexed 0..26.
pub fn counts(w: &str) -> [u8; 26] {
    let mut c = [0u8; 26];
    for b in w.bytes() {
        c[li(b)] += 1;
    }
    c
}

/// Could this word ever be placed, given the bag and 2 blanks? A word needing
/// more than `BAG[L] + BLANKS` of some letter is impossible regardless of the
/// rest of the game, so it never belongs in any candidate pool. (Looser than
/// V2's blank-free `fitsInBag`, but never wrongly excludes a blank-assisted
/// placement.)
pub fn fits_in_bag(w: &str) -> bool {
    counts(w)
        .iter()
        .enumerate()
        .all(|(i, &c)| c as u32 <= BAG[i] as u32 + BLANKS)
}

/// End-of-game rack bonus: the face value of the bag *letter* tiles left
/// unplaced when the game ends. `placed` is the per-letter count of bag letters
/// actually laid on the board, **blanks excluded** — a placed blank consumed no
/// bag letter (it scores 0 in its slot), and an unplaced blank scores 0 in the
/// rack. So the unplaced multiset is `BAG − placed` per letter, and the bonus is
/// `Σ unplaced[L] · VALUES[L]`.
///
/// This returns the **raw** leftover face value — the unplayed-rack sum, ×1. The
/// end-game *bonus* the out-player banks is **twice** this (vanilla WESPA/CSW &
/// NASPA/TWL going-out rule: the player who empties their rack adds double the
/// opponents' remaining tiles). The ×2 is applied once, at the game-score boundary
/// ([`crate::game::score_game_with_blanks`]), so this primitive stays a plain
/// face-value sum. A perfect game lays 98 tiles from a 100-tile bag, so when both
/// blanks are placed exactly two real letters remain and this is their face-value sum.
pub fn rack_bonus_from_placed(placed: &[u8; 26]) -> u32 {
    (0..26)
        .map(|i| u32::from(BAG[i].saturating_sub(placed[i])) * VALUES[i])
        .sum()
}

/// CSW21 words bucketed by length, pre-filtered to `fits_in_bag`.
pub struct WordList {
    by_len: HashMap<usize, Vec<String>>,
}

impl WordList {
    /// Load the dictionary file (one uppercase word per line), keeping only the
    /// requested lengths. Non-uppercase or out-of-bag words are dropped.
    pub fn load(path: &str, lengths: &[usize]) -> io::Result<WordList> {
        let text = fs::read_to_string(path)?;
        Ok(WordList::from_lines(text.lines(), lengths))
    }

    /// Build from an iterator of words (for tests and reuse).
    pub fn from_lines<'a, I: IntoIterator<Item = &'a str>>(lines: I, lengths: &[usize]) -> WordList {
        let want: HashSet<usize> = lengths.iter().copied().collect();
        let mut by_len: HashMap<usize, Vec<String>> = HashMap::new();
        for line in lines {
            let w = line.trim();
            if w.is_empty() || !want.contains(&w.len()) {
                continue;
            }
            if w.bytes().all(|b| b.is_ascii_uppercase()) && fits_in_bag(w) {
                by_len.entry(w.len()).or_default().push(w.to_string());
            }
        }
        WordList { by_len }
    }

    pub fn of_len(&self, n: usize) -> &[String] {
        self.by_len.get(&n).map(Vec::as_slice).unwrap_or(&[])
    }

    /// The requested lengths as a byte-bucket map (`length -> words as bytes`),
    /// the shape the construction spikes work in. Words keep their load order.
    pub fn by_len_bytes(&self, lengths: &[usize]) -> HashMap<usize, Vec<Vec<u8>>> {
        lengths
            .iter()
            .map(|&n| (n, self.of_len(n).iter().map(|w| w.as_bytes().to_vec()).collect()))
            .collect()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Both blanks placed and *all 98 real letters* laid ⇒ the 2 unplaced tiles
    /// are the blanks, which score 0. `placed == BAG`, so the bonus is 0.
    #[test]
    fn all_real_letters_placed_unplaced_are_blanks_scores_zero() {
        assert_eq!(rack_bonus_from_placed(&BAG), 0);
    }

    /// Leaving two high tiles (one Q, one Z) unplaced ⇒ their face values sum.
    /// VALUES[Q]=10, VALUES[Z]=10 ⇒ 20.
    #[test]
    fn two_high_letters_unplaced_sum_their_face_values() {
        let mut placed = BAG;
        placed[li(b'Q')] -= 1;
        placed[li(b'Z')] -= 1;
        assert_eq!(rack_bonus_from_placed(&placed), 20);
    }

    /// The realised 2916 board leaves exactly one `T` (1) and one `W` (4)
    /// unplaced ⇒ a rack bonus of 5. Anchors the general `BAG − placed`
    /// arithmetic to the record board's actual leftover multiset.
    #[test]
    fn record_board_leftovers_are_t_and_w() {
        let mut placed = BAG;
        placed[li(b'T')] -= 1;
        placed[li(b'W')] -= 1;
        assert_eq!(rack_bonus_from_placed(&placed), 5);
        assert_eq!(VALUES[li(b'T')] + VALUES[li(b'W')], 5);
    }

    /// Empty board ⇒ nothing placed ⇒ the whole bag is "unplaced". Sanity check
    /// on the multiset arithmetic: it equals Σ BAG[L]·VALUES[L].
    #[test]
    fn nothing_placed_sums_the_whole_bag() {
        let whole: u32 = (0..26).map(|i| u32::from(BAG[i]) * VALUES[i]).sum();
        assert_eq!(rack_bonus_from_placed(&[0u8; 26]), whole);
    }
}
