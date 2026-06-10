//! Bag-closure fill solver for the four-×9 "H" perfect-game finalisation
//! (docs/research/0020). The support family is FIXED (the "H" frame + a merge
//! word + five safe-row horizontal fillers), so closing the game into 14 bingo
//! plays reduces to a *geometry-free* multiset problem:
//!
//!   given the leftover tile multiset after the 57-cell frame, find 6 PINNED
//!   words — one 7-letter merge word with an INTERIOR pin (= `A[merge_col]`) and
//!   five 8-letter fillers with an END pin (= `B[r]`) — whose FREE positions
//!   (the non-pinned tiles, 6 + 5×7 = 41 in the real game) consume the leftover
//!   exactly, using at most `blanks` wildcards.
//!
//! A "pin" is a tile already on the board (a frame cell the fill word reuses); it
//! is NOT drawn from the pool. Only the free positions cost pool tiles. With
//! `free_total == pool_total` (the real game: 41 == 41) any success consumes the
//! whole pool up to blank substitutions, leaving exactly 2 tiles in the bag.

use crate::words::li;

/// A pinned word slot: a word of `len` whose `pin_pos` is forced to `pin_letter`
/// (a reused board tile). The other `len - 1` positions are free and draw pool.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Slot {
    pub len: usize,
    pub pin_pos: usize,
    pub pin_letter: u8, // uppercase ASCII
}

/// A prepared candidate for one slot: the word and its free-letter histogram.
#[derive(Clone, Debug)]
pub struct Cand {
    pub word: Vec<u8>,
    pub free: [u8; 26],
}

/// Free-letter histogram of `word` under `slot` (word letters minus the pinned,
/// reused position), or `None` if the word's length/pin don't match the slot.
pub fn free_hist(word: &[u8], slot: &Slot) -> Option<[u8; 26]> {
    if word.len() != slot.len || word[slot.pin_pos] != slot.pin_letter {
        return None;
    }
    let mut h = [0u8; 26];
    for (i, &b) in word.iter().enumerate() {
        if i != slot.pin_pos {
            h[li(b)] += 1;
        }
    }
    Some(h)
}

/// Candidates for `slot` drawn from `words`: pin-matching, and individually
/// tileable against `pool` + `blanks` (free ⊆ pool with total deficit ≤ blanks).
/// The pool here is the FULL leftover; per-word prefiltering against it (with the
/// many zero-count letters a frame leaves) is what makes the backtrack tractable.
pub fn prepare(words: &[String], slot: &Slot, pool: &[i32; 26], blanks: i32) -> Vec<Cand> {
    words
        .iter()
        .filter_map(|w| {
            let h = free_hist(w.as_bytes(), slot)?;
            let mut deficit = 0i32;
            for l in 0..26 {
                let d = h[l] as i32 - pool[l];
                if d > 0 {
                    deficit += d;
                }
            }
            (deficit <= blanks).then(|| Cand { word: w.as_bytes().to_vec(), free: h })
        })
        .collect()
}

/// Pick one candidate per slot whose combined free letters are coverable by
/// `pool` using at most `blanks` wildcards. Returns the chosen words aligned to
/// `cands` (i.e. `result[i]` is the word chosen from `cands[i]`), or `None`.
///
/// The caller should order `cands` fail-first (most-constrained slot first) for
/// speed; the result order matches the input order so the caller can map back.
/// `cands` are borrowed (slices) so a caller can reuse cached candidate lists
/// across many slot orderings without cloning.
pub fn solve(pool: [i32; 26], blanks: i32, cands: &[&[Cand]]) -> Option<Vec<Vec<u8>>> {
    solve_budget(pool, blanks, cands, u64::MAX)
}

/// As [`solve`], but abandons the search (returning `None`) after visiting
/// `budget` backtrack nodes. Exhausting a non-closing pin-set can mean traversing
/// a huge tree; a budget bounds the worst case at the cost of occasionally
/// missing a closure that lies deep in the tree. Callers sweeping many candidate
/// geometries use a finite budget to keep per-attempt cost predictable.
pub fn solve_budget(pool: [i32; 26], blanks: i32, cands: &[&[Cand]], budget: u64) -> Option<Vec<Vec<u8>>> {
    let mut pool = pool;
    let mut chosen: Vec<Vec<u8>> = Vec::with_capacity(cands.len());
    let mut nodes = 0u64;
    rec(&mut pool, blanks, cands, 0, &mut chosen, &mut nodes, budget).then_some(chosen)
}

fn rec(
    pool: &mut [i32; 26],
    blanks: i32,
    cands: &[&[Cand]],
    i: usize,
    chosen: &mut Vec<Vec<u8>>,
    nodes: &mut u64,
    budget: u64,
) -> bool {
    if i == cands.len() {
        return true;
    }
    for cand in cands[i] {
        // budget counts candidate EXAMINATIONS (each rec call scans a whole
        // candidate list, so per-call cost is O(list len) — counting entries
        // would not bound work).
        if *nodes >= budget {
            return false;
        }
        *nodes += 1;
        // True additional blank cost of this word against the *current* pool,
        // taking real tiles where available (pool stays clamped ≥ 0).
        let mut takes = [0u8; 26];
        let mut deficit = 0i32;
        for l in 0..26 {
            let need = cand.free[l] as i32;
            if need == 0 {
                continue;
            }
            let take = need.min(pool[l]);
            takes[l] = take as u8;
            deficit += need - take;
        }
        if deficit > blanks {
            continue;
        }
        for l in 0..26 {
            pool[l] -= takes[l] as i32;
        }
        chosen.push(cand.word.clone());
        if rec(pool, blanks - deficit, cands, i + 1, chosen, nodes, budget) {
            return true;
        }
        chosen.pop();
        for l in 0..26 {
            pool[l] += takes[l] as i32;
        }
    }
    false
}

/// Histogram → flat count (for assertions/diagnostics).
pub fn hist_total(h: &[i32; 26]) -> i32 {
    h.iter().sum()
}

#[cfg(test)]
mod tests {
    use super::*;

    fn pool_of(s: &str) -> [i32; 26] {
        let mut p = [0i32; 26];
        for b in s.bytes() {
            p[li(b)] += 1;
        }
        p
    }
    fn words(ws: &[&str]) -> Vec<String> {
        ws.iter().map(|s| s.to_string()).collect()
    }

    #[test]
    fn free_hist_respects_pin_and_drops_it() {
        let slot = Slot { len: 3, pin_pos: 0, pin_letter: b'C' };
        // pin matches: free = {A, T}
        let h = free_hist(b"CAT", &slot).unwrap();
        assert_eq!(h[li(b'A')], 1);
        assert_eq!(h[li(b'T')], 1);
        assert_eq!(h[li(b'C')], 0, "pinned C is reused, not free");
        // pin mismatch / wrong length
        assert!(free_hist(b"BAT", &slot).is_none());
        assert!(free_hist(b"CATS", &slot).is_none());
    }

    #[test]
    fn prepare_keeps_only_pin_matching_and_tileable() {
        let slot = Slot { len: 3, pin_pos: 2, pin_letter: b'G' };
        let pool = pool_of("DO"); // can afford DOG's free {D,O}, not BIG's {B,I}
        let cands = prepare(&words(&["DOG", "BIG", "CAT"]), &slot, &pool, 0);
        let got: Vec<_> = cands.iter().map(|c| c.word.clone()).collect();
        assert_eq!(got, vec![b"DOG".to_vec()]);
    }

    #[test]
    fn solve_exact_cover_no_blanks() {
        // Two slots; pool exactly equals CAT-free + DOG-free.
        let s0 = Slot { len: 3, pin_pos: 0, pin_letter: b'C' };
        let s1 = Slot { len: 3, pin_pos: 2, pin_letter: b'G' };
        let pool = pool_of("ATDO");
        let ws = words(&["CAT", "COT", "DOG", "BIG", "RAT"]);
        let c0 = prepare(&ws, &s0, &pool, 0);
        let c1 = prepare(&ws, &s1, &pool, 0);
        // COT is individually tileable (O,T ⊆ pool) so c0 has both CAT and COT,
        // but only CAT+DOG closes the pool with 0 blanks.
        assert_eq!(c0.len(), 2);
        let sol = solve(pool, 0, &[&c0[..], &c1[..]]).expect("closeable");
        assert_eq!(sol, vec![b"CAT".to_vec(), b"DOG".to_vec()]);
    }

    #[test]
    fn solve_uses_a_blank_when_one_letter_is_missing() {
        // Pool has A,T,D but NO O — DOG needs an O ⇒ one blank.
        let s0 = Slot { len: 3, pin_pos: 0, pin_letter: b'C' };
        let s1 = Slot { len: 3, pin_pos: 2, pin_letter: b'G' };
        let pool = pool_of("ATD");
        let ws = words(&["CAT", "DOG"]);
        let c0 = prepare(&ws, &s0, &pool, 1);
        let c1 = prepare(&ws, &s1, &pool, 1);
        assert!(solve(pool, 1, &[&c0[..], &c1[..]]).is_some());
        // ...but not with zero blanks.
        assert!(solve(pool, 0, &[&c0[..], &c1[..]]).is_none());
    }

    #[test]
    fn solve_infeasible_returns_none() {
        let s0 = Slot { len: 3, pin_pos: 0, pin_letter: b'C' };
        let s1 = Slot { len: 3, pin_pos: 2, pin_letter: b'G' };
        // Pool can't supply both words' free letters within the blank budget.
        let pool = pool_of("XY");
        let ws = words(&["CAT", "DOG"]);
        let c0 = prepare(&ws, &s0, &pool, 0);
        let c1 = prepare(&ws, &s1, &pool, 0);
        // Both prefiltered lists are empty ⇒ no solution.
        assert!(c0.is_empty() && c1.is_empty());
        assert!(solve(pool, 0, &[&c0[..], &c1[..]]).is_none());
    }
}
