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
