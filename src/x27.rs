//! The ×27-edge descender-slab family (ADR-0007). Two pieces of genuinely new
//! machinery the clean-crossing engine never needed, both letter-level:
//!
//!  * the **2×8 block kernel** — given the *top* bigram of an adjacent
//!    **Descender pair**, enumerate the *foot* bigrams it can reach, i.e. pairs
//!    of 8-letter CSW21 words whose seven shared interior rows are all valid
//!    2-letter **Incidental words**; and
//!  * the **inverted validator** — the ×27 family is the first with incidental
//!    words at all, so legality is no longer "no run brushes another" (the H's
//!    `geometry_ok`) but "every maximal run ≥2 on the realised board is a CSW21
//!    word". A non-word run is a *rejection*, not a panic.
//!
//! Both consume the same `Bigrams` table (the ~127 CSW21 two-letter words).

use crate::words::li;
use std::collections::HashMap;

/// The CSW21 two-letter words, as a 26×26 adjacency table over A..Z.
#[derive(Clone)]
pub struct Bigrams {
    ok: [[bool; 26]; 26],
}

impl Bigrams {
    /// Build from a dictionary slice; only the length-2 entries are used.
    pub fn from_words<S: AsRef<str>>(words: &[S]) -> Bigrams {
        let mut ok = [[false; 26]; 26];
        for w in words {
            let b = w.as_ref().as_bytes();
            if b.len() == 2 && b[0].is_ascii_uppercase() && b[1].is_ascii_uppercase() {
                ok[li(b[0])][li(b[1])] = true;
            }
        }
        Bigrams { ok }
    }

    /// Is `a``b` (two uppercase ASCII bytes) a valid CSW21 two-letter word?
    #[inline]
    pub fn ok(&self, a: u8, b: u8) -> bool {
        self.ok[li(a)][li(b)]
    }
}

/// One realised 2×8 word-block: two 8-letter **Descender** words whose seven
/// interior rows (positions 1..=6) are all valid bigrams. `foot_left`/`foot_right`
/// are the reused **Spine** cells (position 7); the tops (position 0) are the
/// fixed `(t0, t1)` the block was built for.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Block {
    pub left: Vec<u8>,
    pub right: Vec<u8>,
    pub foot_left: u8,
    pub foot_right: u8,
}

/// The 2×8 block kernel: 8-letter **Descender** words bucketed by their top
/// (position-0) letter, plus the **Bigrams** table that gates an adjacent pair.
pub struct Slab {
    bigrams: Bigrams,
    by_first: Vec<Vec<Vec<u8>>>, // [first letter] -> 8-letter words
}

impl Slab {
    /// Index the length-8 words by first letter. Non-length-8 words are ignored.
    pub fn new(words8: &[Vec<u8>], bigrams: Bigrams) -> Slab {
        let mut by_first = vec![Vec::new(); 26];
        for w in words8 {
            if w.len() == 8 {
                by_first[li(w[0])].push(w.clone());
            }
        }
        Slab { bigrams, by_first }
    }

    /// Every foot bigram reachable by an adjacent **Descender pair** whose tops
    /// are `(t0, t1)`: one representative [`Block`] per distinct `(foot_left,
    /// foot_right)`. Interior rows 1..=6 must each be a valid **Incidental word**;
    /// rows 0 (the tops, absorbed by the ×27 fill) and 7 (the feet, absorbed by
    /// the spine) are *not* constrained — they are subsumed by a longer word.
    /// `budget` bounds the DFS-node count; a deep search may return a subset.
    pub fn blocks_for_top(&self, t0: u8, t1: u8, budget: u64) -> Vec<Block> {
        let ls = &self.by_first[li(t0)];
        let rs = &self.by_first[li(t1)];
        let mut found: HashMap<(u8, u8), (usize, usize)> = HashMap::new();
        let lidx: Vec<usize> = (0..ls.len()).collect();
        let ridx: Vec<usize> = (0..rs.len()).collect();
        let mut nodes = 0u64;
        self.dfs(1, &lidx, &ridx, ls, rs, &mut found, &mut nodes, budget);
        found
            .into_iter()
            .map(|((fl, fr), (li_, ri))| Block {
                left: ls[li_].clone(),
                right: rs[ri].clone(),
                foot_left: fl,
                foot_right: fr,
            })
            .collect()
    }

    /// Every 2×8 block with all four corners fixed — tops `(t0, t1)`, feet
    /// `(f0, f1)` — and interior rows 1..=6 all valid **Incidental words**. Unlike
    /// [`Self::blocks_for_top`] this does NOT dedupe: each distinct interior is a
    /// distinct 14-tile multiset, and that variety is the pair's bag-balancing
    /// freedom during closure. `budget` bounds the DFS-node count.
    pub fn blocks_for_corners(&self, t0: u8, t1: u8, f0: u8, f1: u8, budget: u64) -> Vec<Block> {
        let ls: Vec<Vec<u8>> = self.by_first[li(t0)].iter().filter(|w| w[7] == f0).cloned().collect();
        let rs: Vec<Vec<u8>> = self.by_first[li(t1)].iter().filter(|w| w[7] == f1).cloned().collect();
        let lidx: Vec<usize> = (0..ls.len()).collect();
        let ridx: Vec<usize> = (0..rs.len()).collect();
        let mut out = Vec::new();
        let mut nodes = 0u64;
        self.collect(1, &lidx, &ridx, &ls, &rs, &mut out, &mut nodes, budget);
        out.into_iter()
            .map(|(l, r)| Block { foot_left: f0, foot_right: f1, left: ls[l].clone(), right: rs[r].clone() })
            .collect()
    }

    #[allow(clippy::too_many_arguments)]
    fn collect(
        &self,
        row: usize,
        lset: &[usize],
        rset: &[usize],
        ls: &[Vec<u8>],
        rs: &[Vec<u8>],
        out: &mut Vec<(usize, usize)>,
        nodes: &mut u64,
        budget: u64,
    ) {
        if lset.is_empty() || rset.is_empty() {
            return;
        }
        if row == 7 {
            // Corners + interior fixed ⇒ each surviving word is fully determined;
            // record every (left, right) pairing.
            for &l in lset {
                for &r in rset {
                    out.push((l, r));
                }
            }
            return;
        }
        let mut lby: HashMap<u8, Vec<usize>> = HashMap::new();
        for &l in lset {
            lby.entry(ls[l][row]).or_default().push(l);
        }
        let mut rby: HashMap<u8, Vec<usize>> = HashMap::new();
        for &r in rset {
            rby.entry(rs[r][row]).or_default().push(r);
        }
        for (&x, lsub) in &lby {
            for (&y, rsub) in &rby {
                if *nodes >= budget {
                    return;
                }
                if self.bigrams.ok(x, y) {
                    *nodes += 1;
                    self.collect(row + 1, lsub, rsub, ls, rs, out, nodes, budget);
                }
            }
        }
    }

    #[allow(clippy::too_many_arguments)]
    fn dfs(
        &self,
        row: usize,
        lset: &[usize],
        rset: &[usize],
        ls: &[Vec<u8>],
        rs: &[Vec<u8>],
        found: &mut HashMap<(u8, u8), (usize, usize)>,
        nodes: &mut u64,
        budget: u64,
    ) {
        if lset.is_empty() || rset.is_empty() {
            return;
        }
        if row == 7 {
            // Interior fixed; surviving words differ only at the foot. Record one
            // representative per reachable foot bigram.
            for &l in lset {
                for &r in rset {
                    found.entry((ls[l][7], rs[r][7])).or_insert((l, r));
                }
            }
            return;
        }
        // Bucket each side by its letter at `row`, then branch over bigram-valid
        // letter pairs. Only ~127 bigrams exist, so the branching is narrow.
        let mut lby: HashMap<u8, Vec<usize>> = HashMap::new();
        for &l in lset {
            lby.entry(ls[l][row]).or_default().push(l);
        }
        let mut rby: HashMap<u8, Vec<usize>> = HashMap::new();
        for &r in rset {
            rby.entry(rs[r][row]).or_default().push(r);
        }
        for (&x, lsub) in &lby {
            for (&y, rsub) in &rby {
                if *nodes >= budget {
                    return;
                }
                if self.bigrams.ok(x, y) {
                    *nodes += 1;
                    self.dfs(row + 1, lsub, rsub, ls, rs, found, nodes, budget);
                }
            }
        }
    }
}

/// A maximal occupancy run of length ≥2 on the board: `dir` is 'H' or 'V',
/// `(row, col)` its first cell, `word` its letters in reading order.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Run {
    pub dir: char,
    pub row: usize,
    pub col: usize,
    pub word: Vec<u8>,
}

/// Every maximal horizontal/vertical run of length ≥2 of occupied cells (a cell
/// is occupied iff its letter byte is non-zero). The full inventory of words the
/// board asserts — the **inverted validator**'s input.
pub fn maximal_runs(grid: &[[u8; 15]; 15]) -> Vec<Run> {
    let mut runs = Vec::new();
    for r in 0..15 {
        let mut c = 0;
        while c < 15 {
            if grid[r][c] != 0 {
                let st = c;
                let mut word = Vec::new();
                while c < 15 && grid[r][c] != 0 {
                    word.push(grid[r][c]);
                    c += 1;
                }
                if word.len() >= 2 {
                    runs.push(Run { dir: 'H', row: r, col: st, word });
                }
            } else {
                c += 1;
            }
        }
    }
    for c in 0..15 {
        let mut r = 0;
        while r < 15 {
            if grid[r][c] != 0 {
                let st = r;
                let mut word = Vec::new();
                while r < 15 && grid[r][c] != 0 {
                    word.push(grid[r][c]);
                    r += 1;
                }
                if word.len() >= 2 {
                    runs.push(Run { dir: 'V', row: st, col: c, word });
                }
            } else {
                r += 1;
            }
        }
    }
    runs
}

/// The maximal runs that are **not** CSW21 words, per the `in_dict` predicate
/// (called on the run's letter bytes). Empty ⇒ the board is dictionary-legal:
/// every played word *and* every **Incidental word** is valid. A non-empty
/// result is a *rejection* of the construction, never a panic.
pub fn invalid_runs(grid: &[[u8; 15]; 15], in_dict: &dyn Fn(&[u8]) -> bool) -> Vec<Run> {
    maximal_runs(grid).into_iter().filter(|run| !in_dict(&run.word)).collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    fn bg() -> Bigrams {
        // a few real CSW21 two-letter words plus longer decoys that must be ignored
        Bigrams::from_words(&["AA", "JO", "QI", "ZO", "CAT", "X", ""])
    }

    #[test]
    fn bigrams_recognise_two_letter_words_and_ignore_others() {
        let b = bg();
        assert!(b.ok(b'A', b'A'));
        assert!(b.ok(b'J', b'O'));
        assert!(b.ok(b'Q', b'I'));
        assert!(!b.ok(b'A', b'B'), "AB not in this toy list");
        assert!(!b.ok(b'C', b'A'), "CAT is length 3, not a bigram");
        assert!(!b.ok(b'O', b'J'), "JO is directional, OJ is not a word");
    }

    fn w(s: &str) -> Vec<u8> {
        s.bytes().collect()
    }

    /// Toy slab: top bigram (X,Y); two interior "letters" A,B with AA and BB the
    /// only valid bigrams, so a left and right descender can pair iff their whole
    /// interior agrees. Foot letters P/Q (left) and R/S (right) ride along.
    fn toy_slab() -> Slab {
        let bigrams = Bigrams::from_words(&["AA", "BB"]);
        let words8 = vec![
            w("XAAAAAAP"), // interior AAAAAA, foot P
            w("XBBBBBBQ"), // interior BBBBBB, foot Q
            w("YAAAAAAR"), // interior AAAAAA, foot R
            w("YBBBBBBS"), // interior BBBBBB, foot S
            w("ZAAAAAAT"), // decoy: wrong first letter, never selected
        ];
        Slab::new(&words8, bigrams)
    }

    #[test]
    fn block_kernel_pairs_only_bigram_consistent_interiors() {
        let slab = toy_slab();
        let blocks = slab.blocks_for_top(b'X', b'Y', 1_000_000);
        let mut feet: Vec<(u8, u8)> = blocks.iter().map(|b| (b.foot_left, b.foot_right)).collect();
        feet.sort();
        // AAAAAA+AAAAAA → (P,R); BBBBBB+BBBBBB → (Q,S); mixed interiors rejected.
        assert_eq!(feet, vec![(b'P', b'R'), (b'Q', b'S')]);
    }

    #[test]
    fn block_kernel_returns_concrete_words_for_each_foot() {
        let slab = toy_slab();
        let blocks = slab.blocks_for_top(b'X', b'Y', 1_000_000);
        let pr = blocks.iter().find(|b| (b.foot_left, b.foot_right) == (b'P', b'R')).unwrap();
        assert_eq!(pr.left, w("XAAAAAAP"));
        assert_eq!(pr.right, w("YAAAAAAR"));
    }

    /// For closure we fix all four corners and want EVERY interior-varying block
    /// (each is a distinct 14-tile multiset = the pair's bag-balancing freedom).
    fn toy_slab_multi() -> Slab {
        let bigrams = Bigrams::from_words(&["AA", "BB"]);
        // Same corners (X..P left, Y..R right) reachable by two distinct, pure
        // interiors; mixed A/B interiors are bigram-illegal so never pair.
        let words8 = vec![
            w("XAAAAAAP"),
            w("YAAAAAAR"),
            w("XBBBBBBP"),
            w("YBBBBBBR"),
        ];
        Slab::new(&words8, bigrams)
    }

    #[test]
    fn blocks_for_corners_enumerates_all_interiors() {
        let slab = toy_slab_multi();
        // corners (X,Y) tops, (P,R) feet: both the all-A and all-B interiors pair.
        let mut blocks = slab.blocks_for_corners(b'X', b'Y', b'P', b'R', 1_000_000);
        blocks.sort_by(|a, b| a.left.cmp(&b.left));
        assert_eq!(blocks.len(), 2, "two interior fillings reach these corners");
        assert_eq!(blocks[0].left, w("XAAAAAAP"));
        assert_eq!(blocks[0].right, w("YAAAAAAR"));
        assert_eq!(blocks[1].left, w("XBBBBBBP"));
        assert_eq!(blocks[1].right, w("YBBBBBBR"));
    }

    #[test]
    fn blocks_for_corners_rejects_incompatible_interiors() {
        let slab = toy_slab_multi();
        // X..P pairs only with an all-A or all-B right word; foot S does not exist.
        assert!(slab.blocks_for_corners(b'X', b'Y', b'P', b'S', 1_000_000).is_empty());
    }

    fn put(grid: &mut [[u8; 15]; 15], dir: char, r: usize, c: usize, s: &str) {
        for (i, b) in s.bytes().enumerate() {
            match dir {
                'H' => grid[r][c + i] = b,
                'V' => grid[r + i][c] = b,
                _ => unreachable!(),
            }
        }
    }

    #[test]
    fn maximal_runs_finds_both_axes_and_skips_singletons() {
        let mut grid = [[0u8; 15]; 15];
        put(&mut grid, 'H', 0, 0, "CAT"); // H run of 3
        put(&mut grid, 'V', 1, 5, "DO"); // V run of 2, disjoint
        grid[5][10] = b'Z'; // lone cell, no run
        let runs = maximal_runs(&grid);
        assert!(runs.contains(&Run { dir: 'H', row: 0, col: 0, word: w("CAT") }));
        assert!(runs.contains(&Run { dir: 'V', row: 1, col: 5, word: w("DO") }));
        assert_eq!(runs.len(), 2, "the lone Z is not a run");
    }

    #[test]
    fn invalid_runs_rejects_non_words_only() {
        let dict = Bigrams::from_words(&["DO", "AB", "CAT", "OX"]);
        // closure over the toy dictionary (bigrams + a 3-letter word)
        let valid = |word: &[u8]| match word {
            b"CAT" => true,
            [a, b] => dict.ok(*a, *b),
            _ => false,
        };
        let mut grid = [[0u8; 15]; 15];
        put(&mut grid, 'H', 0, 0, "CAT"); // valid
        put(&mut grid, 'H', 2, 0, "DO"); // valid bigram
        put(&mut grid, 'H', 4, 0, "ZZ"); // invalid bigram
        let bad = invalid_runs(&grid, &valid);
        assert_eq!(bad, vec![Run { dir: 'H', row: 4, col: 0, word: w("ZZ") }]);
    }
}
