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

/// The CSW21 three-letter words, as a 26×26×26 truth table over A..Z (17,576
/// entries, boxed to keep it off the stack). The trigram analogue of [`Bigrams`]:
/// the gate for a 3-wide **Descender triple** (ADR-0007's deferred kernel).
#[derive(Clone)]
pub struct Trigrams {
    ok: Box<[bool]>, // index li(a)*676 + li(b)*26 + li(c)
}

impl Trigrams {
    /// Build from a dictionary slice; only the length-3 entries are used.
    pub fn from_words<S: AsRef<str>>(words: &[S]) -> Trigrams {
        let mut ok = vec![false; 26 * 26 * 26].into_boxed_slice();
        for w in words {
            let b = w.as_ref().as_bytes();
            if b.len() == 3 && b.iter().all(|c| c.is_ascii_uppercase()) {
                ok[li(b[0]) * 676 + li(b[1]) * 26 + li(b[2])] = true;
            }
        }
        Trigrams { ok }
    }

    /// Is `a``b``c` (three uppercase ASCII bytes) a valid CSW21 three-letter word?
    #[inline]
    pub fn ok(&self, a: u8, b: u8, c: u8) -> bool {
        self.ok[li(a) * 676 + li(b) * 26 + li(c)]
    }
}

/// One realised 3×8 word-block: three 8-letter **Descender** words (columns
/// left→middle→right) whose six shared interior rows (positions 1..=6) are all
/// valid 3-letter **Incidental words**. `feet` are the reused **Spine** cells
/// (position 7); the tops (position 0) are the fixed triple the block was built
/// for. The middle column is laid LAST (outer-first play order), so the only
/// transient words it must satisfy are the trigrams these six rows assert (plus
/// the row-0 fill gate, checked separately).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct TripleBlock {
    pub words: [Vec<u8>; 3],
    pub feet: [u8; 3],
}

/// The 3×8 block kernel: 8-letter **Descender** words bucketed by their top
/// (position-0) letter, plus the **Trigrams** table that gates three adjacent
/// columns. Mirrors [`Slab`]; reuses the same bucketing and budgeted DFS shape,
/// branching over trigram-valid `(x, y, z)` letter triples instead of bigrams.
pub struct TripleSlab {
    trigrams: Trigrams,
    by_first: Vec<Vec<Vec<u8>>>, // [first letter] -> 8-letter words
}

impl TripleSlab {
    /// Index the length-8 words by first letter. Non-length-8 words are ignored.
    pub fn new(words8: &[Vec<u8>], trigrams: Trigrams) -> TripleSlab {
        let mut by_first = vec![Vec::new(); 26];
        for w in words8 {
            if w.len() == 8 {
                by_first[li(w[0])].push(w.clone());
            }
        }
        TripleSlab { trigrams, by_first }
    }

    /// Every foot trigram reachable by an adjacent **Descender triple** whose tops
    /// are `t = [t0, t1, t2]`: one representative `[foot0, foot1, foot2]` per
    /// distinct reachable foot triple. Interior rows 1..=6 must each be a valid
    /// 3-letter **Incidental word**; rows 0 (tops, absorbed by the ×27 fill) and 7
    /// (feet, absorbed by the spine) are not constrained. Used to test spine
    /// compatibility before the (heavier) full enumeration. `budget` bounds the
    /// DFS-node count.
    pub fn feet_for_top(&self, t: [u8; 3], budget: u64) -> Vec<[u8; 3]> {
        let cols = [&self.by_first[li(t[0])], &self.by_first[li(t[1])], &self.by_first[li(t[2])]];
        let idx: [Vec<usize>; 3] =
            std::array::from_fn(|i| (0..cols[i].len()).collect());
        let mut found: HashMap<[u8; 3], [usize; 3]> = HashMap::new();
        let mut nodes = 0u64;
        self.dfs(1, &idx, &cols, &mut found, &mut nodes, budget);
        found.into_keys().collect()
    }

    /// Every 3×8 block with all corners fixed — tops `t` and feet `f` — and
    /// interior rows 1..=6 all valid **Incidental words**. Like
    /// [`Slab::blocks_for_corners`] this does NOT dedupe: each distinct interior is
    /// a distinct 24-tile multiset, the triple's bag-balancing freedom during
    /// closure. `budget` bounds the DFS-node count.
    pub fn blocks_for_corners(&self, t: [u8; 3], f: [u8; 3], budget: u64) -> Vec<TripleBlock> {
        let cols: [Vec<Vec<u8>>; 3] = std::array::from_fn(|i| {
            self.by_first[li(t[i])].iter().filter(|w| w[7] == f[i]).cloned().collect()
        });
        let refs: [&Vec<Vec<u8>>; 3] = [&cols[0], &cols[1], &cols[2]];
        let idx: [Vec<usize>; 3] = std::array::from_fn(|i| (0..refs[i].len()).collect());
        let mut out: Vec<[usize; 3]> = Vec::new();
        let mut nodes = 0u64;
        self.collect(1, &idx, &refs, &mut out, &mut nodes, budget);
        out.into_iter()
            .map(|[a, b, c]| TripleBlock {
                words: [cols[0][a].clone(), cols[1][b].clone(), cols[2][c].clone()],
                feet: f,
            })
            .collect()
    }

    /// Bucket each column by its letter at `row`; branch over trigram-valid
    /// `(x, y, z)`; on reaching row 7 (interior exhausted) record one block per
    /// distinct foot triple.
    fn dfs(
        &self,
        row: usize,
        sets: &[Vec<usize>; 3],
        cols: &[&Vec<Vec<u8>>; 3],
        found: &mut HashMap<[u8; 3], [usize; 3]>,
        nodes: &mut u64,
        budget: u64,
    ) {
        if sets.iter().any(|s| s.is_empty()) {
            return;
        }
        if row == 7 {
            for &a in &sets[0] {
                for &b in &sets[1] {
                    for &c in &sets[2] {
                        found
                            .entry([cols[0][a][7], cols[1][b][7], cols[2][c][7]])
                            .or_insert([a, b, c]);
                    }
                }
            }
            return;
        }
        let buckets = bucket_by_row(sets, cols, row);
        for (&x, asub) in &buckets[0] {
            for (&y, bsub) in &buckets[1] {
                for (&z, csub) in &buckets[2] {
                    if *nodes >= budget {
                        return;
                    }
                    if self.trigrams.ok(x, y, z) {
                        *nodes += 1;
                        self.dfs(row + 1, &[asub.clone(), bsub.clone(), csub.clone()], cols, found, nodes, budget);
                    }
                }
            }
        }
    }

    /// As [`Self::dfs`] but corners are fixed, so surviving words are fully
    /// determined at row 7; record every `(a, b, c)` index triple (no dedupe).
    fn collect(
        &self,
        row: usize,
        sets: &[Vec<usize>; 3],
        cols: &[&Vec<Vec<u8>>; 3],
        out: &mut Vec<[usize; 3]>,
        nodes: &mut u64,
        budget: u64,
    ) {
        if sets.iter().any(|s| s.is_empty()) {
            return;
        }
        if row == 7 {
            for &a in &sets[0] {
                for &b in &sets[1] {
                    for &c in &sets[2] {
                        out.push([a, b, c]);
                    }
                }
            }
            return;
        }
        let buckets = bucket_by_row(sets, cols, row);
        for (&x, asub) in &buckets[0] {
            for (&y, bsub) in &buckets[1] {
                for (&z, csub) in &buckets[2] {
                    if *nodes >= budget {
                        return;
                    }
                    if self.trigrams.ok(x, y, z) {
                        *nodes += 1;
                        self.collect(row + 1, &[asub.clone(), bsub.clone(), csub.clone()], cols, out, nodes, budget);
                    }
                }
            }
        }
    }
}

/// Bucket each of the three column index-sets by the words' letter at `row`.
fn bucket_by_row(
    sets: &[Vec<usize>; 3],
    cols: &[&Vec<Vec<u8>>; 3],
    row: usize,
) -> [HashMap<u8, Vec<usize>>; 3] {
    std::array::from_fn(|i| {
        let mut by: HashMap<u8, Vec<usize>> = HashMap::new();
        for &w in &sets[i] {
            by.entry(cols[i][w][row]).or_default().push(w);
        }
        by
    })
}

/// The CSW21 four-letter words, as a flat 26⁴ truth table over A..Z (456,976
/// entries, boxed off the stack). The tetragram analogue of [`Trigrams`]: the gate
/// for a 4-wide **Descender run** (research/0031). A width-4 run laid so its final
/// column completes the run forms, at every interior row, a 4-letter **Incidental
/// word** — one separately-scored cross-word per row on top of the trigram/bigram a
/// width-3/2 run would form.
#[derive(Clone)]
pub struct Tetragrams {
    ok: Box<[bool]>, // index li(a)*17576 + li(b)*676 + li(c)*26 + li(d)
}

impl Tetragrams {
    /// Build from a dictionary slice; only the length-4 entries are used.
    pub fn from_words<S: AsRef<str>>(words: &[S]) -> Tetragrams {
        let mut ok = vec![false; 26 * 26 * 26 * 26].into_boxed_slice();
        for w in words {
            let b = w.as_ref().as_bytes();
            if b.len() == 4 && b.iter().all(|c| c.is_ascii_uppercase()) {
                ok[li(b[0]) * 17576 + li(b[1]) * 676 + li(b[2]) * 26 + li(b[3])] = true;
            }
        }
        Tetragrams { ok }
    }

    /// Is `a``b``c``d` (four uppercase ASCII bytes) a valid CSW21 four-letter word?
    #[inline]
    pub fn ok(&self, a: u8, b: u8, c: u8, d: u8) -> bool {
        self.ok[li(a) * 17576 + li(b) * 676 + li(c) * 26 + li(d)]
    }
}

/// One realised 4×8 word-block: four 8-letter **Descender** words (columns
/// left→right) whose six shared interior rows (positions 1..=6) are all valid
/// 4-letter **Incidental words**. `feet` are the reused **Spine** cells (position 7);
/// the tops (position 0) are the fixed quad the block was built for. The mirror of
/// [`TripleBlock`], one column wider.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct QuadBlock {
    pub words: [Vec<u8>; 4],
    pub feet: [u8; 4],
}

/// The 4×8 block kernel: 8-letter **Descender** words bucketed by their top
/// (position-0) letter, plus the **Tetragrams** table that gates four adjacent
/// columns. Mirrors [`TripleSlab`]; reuses the same bucketing and budgeted DFS shape,
/// branching over tetragram-valid `(w, x, y, z)` letter quads instead of trigrams.
pub struct QuadSlab {
    tetragrams: Tetragrams,
    by_first: Vec<Vec<Vec<u8>>>, // [first letter] -> 8-letter words
}

impl QuadSlab {
    /// Index the length-8 words by first letter. Non-length-8 words are ignored.
    pub fn new(words8: &[Vec<u8>], tetragrams: Tetragrams) -> QuadSlab {
        let mut by_first = vec![Vec::new(); 26];
        for w in words8 {
            if w.len() == 8 {
                by_first[li(w[0])].push(w.clone());
            }
        }
        QuadSlab { tetragrams, by_first }
    }

    /// Every foot quad reachable by an adjacent **Descender run** of width 4 whose
    /// tops are `t = [t0..t3]`: one representative `[f0..f3]` per distinct reachable
    /// foot quad. Interior rows 1..=6 must each be a valid 4-letter **Incidental
    /// word**; rows 0 (tops, absorbed by the ×27 fill) and 7 (feet, absorbed by the
    /// spine) are not constrained. Spine-compatibility pre-test before the (heavier)
    /// full enumeration. `budget` bounds the DFS-node count.
    pub fn feet_for_top(&self, t: [u8; 4], budget: u64) -> Vec<[u8; 4]> {
        let cols = [
            &self.by_first[li(t[0])],
            &self.by_first[li(t[1])],
            &self.by_first[li(t[2])],
            &self.by_first[li(t[3])],
        ];
        let idx: [Vec<usize>; 4] = std::array::from_fn(|i| (0..cols[i].len()).collect());
        let mut found: HashMap<[u8; 4], [usize; 4]> = HashMap::new();
        let mut nodes = 0u64;
        self.dfs(1, &idx, &cols, &mut found, &mut nodes, budget);
        found.into_keys().collect()
    }

    /// Every 4×8 block with all corners fixed — tops `t` and feet `f` — and interior
    /// rows 1..=6 all valid **Incidental words**. Like [`TripleSlab::blocks_for_corners`]
    /// this does NOT dedupe: each distinct interior is a distinct 32-tile multiset, the
    /// run's bag-balancing freedom during closure. `budget` bounds the DFS-node count.
    pub fn blocks_for_corners(&self, t: [u8; 4], f: [u8; 4], budget: u64) -> Vec<QuadBlock> {
        let cols: [Vec<Vec<u8>>; 4] = std::array::from_fn(|i| {
            self.by_first[li(t[i])].iter().filter(|w| w[7] == f[i]).cloned().collect()
        });
        let refs: [&Vec<Vec<u8>>; 4] = [&cols[0], &cols[1], &cols[2], &cols[3]];
        let idx: [Vec<usize>; 4] = std::array::from_fn(|i| (0..refs[i].len()).collect());
        let mut out: Vec<[usize; 4]> = Vec::new();
        let mut nodes = 0u64;
        self.collect(1, &idx, &refs, &mut out, &mut nodes, budget);
        out.into_iter()
            .map(|[a, b, c, d]| QuadBlock {
                words: [cols[0][a].clone(), cols[1][b].clone(), cols[2][c].clone(), cols[3][d].clone()],
                feet: f,
            })
            .collect()
    }

    /// Bucket each column by its letter at `row`; branch over tetragram-valid
    /// `(w, x, y, z)`; on reaching row 7 record one block per distinct foot quad.
    fn dfs(
        &self,
        row: usize,
        sets: &[Vec<usize>; 4],
        cols: &[&Vec<Vec<u8>>; 4],
        found: &mut HashMap<[u8; 4], [usize; 4]>,
        nodes: &mut u64,
        budget: u64,
    ) {
        if sets.iter().any(|s| s.is_empty()) {
            return;
        }
        if row == 7 {
            for &a in &sets[0] {
                for &b in &sets[1] {
                    for &c in &sets[2] {
                        for &d in &sets[3] {
                            found
                                .entry([cols[0][a][7], cols[1][b][7], cols[2][c][7], cols[3][d][7]])
                                .or_insert([a, b, c, d]);
                        }
                    }
                }
            }
            return;
        }
        let buckets = bucket_by_row4(sets, cols, row);
        for (&w, asub) in &buckets[0] {
            for (&x, bsub) in &buckets[1] {
                for (&y, csub) in &buckets[2] {
                    for (&z, dsub) in &buckets[3] {
                        if *nodes >= budget {
                            return;
                        }
                        if self.tetragrams.ok(w, x, y, z) {
                            *nodes += 1;
                            self.dfs(
                                row + 1,
                                &[asub.clone(), bsub.clone(), csub.clone(), dsub.clone()],
                                cols,
                                found,
                                nodes,
                                budget,
                            );
                        }
                    }
                }
            }
        }
    }

    /// As [`Self::dfs`] but corners are fixed, so surviving words are fully
    /// determined at row 7; record every `(a, b, c, d)` index quad (no dedupe).
    fn collect(
        &self,
        row: usize,
        sets: &[Vec<usize>; 4],
        cols: &[&Vec<Vec<u8>>; 4],
        out: &mut Vec<[usize; 4]>,
        nodes: &mut u64,
        budget: u64,
    ) {
        if sets.iter().any(|s| s.is_empty()) {
            return;
        }
        if row == 7 {
            for &a in &sets[0] {
                for &b in &sets[1] {
                    for &c in &sets[2] {
                        for &d in &sets[3] {
                            out.push([a, b, c, d]);
                        }
                    }
                }
            }
            return;
        }
        let buckets = bucket_by_row4(sets, cols, row);
        for (&w, asub) in &buckets[0] {
            for (&x, bsub) in &buckets[1] {
                for (&y, csub) in &buckets[2] {
                    for (&z, dsub) in &buckets[3] {
                        if *nodes >= budget {
                            return;
                        }
                        if self.tetragrams.ok(w, x, y, z) {
                            *nodes += 1;
                            self.collect(
                                row + 1,
                                &[asub.clone(), bsub.clone(), csub.clone(), dsub.clone()],
                                cols,
                                out,
                                nodes,
                                budget,
                            );
                        }
                    }
                }
            }
        }
    }
}

/// Bucket each of the four column index-sets by the words' letter at `row`.
fn bucket_by_row4(
    sets: &[Vec<usize>; 4],
    cols: &[&Vec<Vec<u8>>; 4],
    row: usize,
) -> [HashMap<u8, Vec<usize>>; 4] {
    std::array::from_fn(|i| {
        let mut by: HashMap<u8, Vec<usize>> = HashMap::new();
        for &w in &sets[i] {
            by.entry(cols[i][w][row]).or_default().push(w);
        }
        by
    })
}

/// True iff two *adjacent* 8-letter **Descenders** form a valid CSW21 bigram at
/// every row 0..=6 — the seven transient 2-letter **Incidental words** a triple
/// played *left-to-right* asserts when its second column lands (before the third,
/// and before the ×27 fill). Unlike the [`Slab`] pair kernel (which gates only the
/// interior rows 1..=6, leaving row 0 to the separate fill bigram gate), this
/// includes **row 0** (the descender tops, equal to the fill's letters at those
/// columns): in a left-to-right play that top bigram is itself a played word and
/// must be valid. Row 7 (the spine foot) is excluded — it belongs to the spine
/// word, not an incidental. A triple played left-to-right requires its left
/// column pair to pass this; right-to-left, its right pair — *on top of* the
/// trigram validity [`TripleSlab`] already guarantees (outer-first needs neither).
pub fn pair_rows_ok(left: &[u8], right: &[u8], bg: &Bigrams) -> bool {
    (0..=6).all(|r| bg.ok(left[r], right[r]))
}

/// The **bottom-edge ×27** mirror of [`pair_rows_ok`] (research/0030). When the ×27
/// fill sits on the BOTTOM edge (row 14), the descenders hang spine(row 7)→fill(row
/// 14), so a board-oriented descender word `D` has `D[0]` = spine (row 7, reused) and
/// `D[7]` = fill (row 14). Its seven transient incidental rows are the *interior* rows
/// 8..=13 (positions 1..=6) plus the **row-14 fill transient** (position 7) — the
/// analogue of the top edge's row-0 transient. The spine endpoint (position 0, row 7)
/// belongs to the spine word, not an incidental, and is excluded. So a triple played
/// left-to-right on the bottom edge needs its `(c0,c1)` column pair to be a valid
/// bigram at every position 1..=7 (right-to-left, its `(c1,c2)` pair). Equivalently
/// `pair_rows_ok(rev(D_a), rev(D_b))`, since reversing both columns maps the position
/// set {1..=7} to {0..=6} — but checked directly here on the board-oriented words.
pub fn pair_rows_ok_bottom(left: &[u8], right: &[u8], bg: &Bigrams) -> bool {
    (1..=7).all(|p| bg.ok(left[p], right[p]))
}

/// The trigram analogue of [`pair_rows_ok_bottom`] (research/0031). Three *adjacent*
/// bottom-edge descenders `a,b,c` form a valid CSW21 trigram at every position 1..=7
/// (interior rows 8..=13 + the row-14 fill transient). When a width-4 run is laid so
/// that a middle column completing three contiguous columns lands before the run is
/// finished (e.g. left-to-right, or `c0,c2,c1,c3`), that transient trigram is a played
/// 3-letter word and must be valid. The interior trigrams are NOT implied by interior
/// tetragram validity (a valid 4-word need not have a valid 3-letter prefix), so this
/// is a genuine extra gate, not subsumed by the [`QuadSlab`].
pub fn trigram_rows_ok_bottom(a: &[u8], b: &[u8], c: &[u8], tg: &Trigrams) -> bool {
    (1..=7).all(|p| tg.ok(a[p], b[p], c[p]))
}

/// The tetragram analogue of [`pair_rows_ok_bottom`] (research/0031). Four *adjacent*
/// bottom-edge descenders `a,b,c,d` form a valid CSW21 tetragram at every position
/// 1..=7. The [`QuadSlab`] guarantees the interior positions 1..=6 by construction;
/// this additionally checks position 7 (the row-14 fill transient) so the full run is a
/// legal played word the turn its last column lands — the row-14 quad-top gate, the
/// width-4 mirror of the row-14 pair/triple-top gates the spike already applies.
pub fn quad_rows_ok_bottom(a: &[u8], b: &[u8], c: &[u8], d: &[u8], tt: &Tetragrams) -> bool {
    (1..=7).all(|p| tt.ok(a[p], b[p], c[p], d[p]))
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

    #[test]
    fn trigrams_recognise_three_letter_words_and_ignore_others() {
        let t = Trigrams::from_words(&["CAT", "DOG", "AAH", "AA", "QUEY", ""]);
        assert!(t.ok(b'C', b'A', b'T'));
        assert!(t.ok(b'D', b'O', b'G'));
        assert!(t.ok(b'A', b'A', b'H'));
        assert!(!t.ok(b'C', b'A', b'B'), "CAB not in this toy list");
        assert!(!t.ok(b'A', b'A', b'A'), "AA is length 2, not a trigram");
        assert!(!t.ok(b'Q', b'U', b'E'), "QUEY is length 4, not a trigram");
        assert!(!t.ok(b'T', b'A', b'C'), "trigrams are directional");
    }

    /// Toy triple-slab: tops (X,Y,Z) across three columns; the only valid trigrams
    /// are AAA and BBB, so the three columns can co-exist iff their whole interior
    /// agrees (all-A or all-B). Distinct foot letters ride along per column.
    fn toy_triple() -> TripleSlab {
        let trigrams = Trigrams::from_words(&["AAA", "BBB"]);
        let words8 = vec![
            w("XAAAAAAP"), // col0 top X, interior AAAAAA, foot P
            w("XBBBBBBQ"), // col0 top X, interior BBBBBB, foot Q
            w("YAAAAAAR"), // col1 top Y, interior AAAAAA, foot R
            w("YBBBBBBS"), // col1 top Y, interior BBBBBB, foot S
            w("ZAAAAAAT"), // col2 top Z, interior AAAAAA, foot T
            w("ZBBBBBBU"), // col2 top Z, interior BBBBBB, foot U
            w("WAAAAAAV"), // decoy: wrong first letter, never selected
        ];
        TripleSlab::new(&words8, trigrams)
    }

    #[test]
    fn triple_kernel_pairs_only_trigram_consistent_interiors() {
        let slab = toy_triple();
        let mut feet = slab.feet_for_top([b'X', b'Y', b'Z'], 1_000_000);
        feet.sort();
        // AAAAAA columns → (P,R,T); BBBBBB → (Q,S,U); mixed interiors rejected.
        assert_eq!(feet, vec![[b'P', b'R', b'T'], [b'Q', b'S', b'U']]);
    }

    #[test]
    fn triple_kernel_blocks_for_corners_returns_concrete_words() {
        let slab = toy_triple();
        let blocks = slab.blocks_for_corners([b'X', b'Y', b'Z'], [b'P', b'R', b'T'], 1_000_000);
        assert_eq!(blocks.len(), 1, "only the all-A interior reaches these feet");
        assert_eq!(blocks[0].words[0], w("XAAAAAAP"));
        assert_eq!(blocks[0].words[1], w("YAAAAAAR"));
        assert_eq!(blocks[0].words[2], w("ZAAAAAAT"));
        assert_eq!(blocks[0].feet, [b'P', b'R', b'T']);
    }

    /// Two distinct interiors reaching the SAME corners — the multiset freedom the
    /// closure exploits. Tops (X,Y,Z), feet (P,R,T) reachable by all-A and all-B.
    fn toy_triple_multi() -> TripleSlab {
        let trigrams = Trigrams::from_words(&["AAA", "BBB"]);
        let words8 = vec![
            w("XAAAAAAP"),
            w("YAAAAAAR"),
            w("ZAAAAAAT"),
            w("XBBBBBBP"),
            w("YBBBBBBR"),
            w("ZBBBBBBT"),
        ];
        TripleSlab::new(&words8, trigrams)
    }

    #[test]
    fn triple_blocks_for_corners_enumerates_all_interiors() {
        let slab = toy_triple_multi();
        let mut blocks = slab.blocks_for_corners([b'X', b'Y', b'Z'], [b'P', b'R', b'T'], 1_000_000);
        blocks.sort_by(|a, b| a.words[0].cmp(&b.words[0]));
        assert_eq!(blocks.len(), 2, "two interior fillings reach these corners");
        assert_eq!(blocks[0].words[0], w("XAAAAAAP"));
        assert_eq!(blocks[1].words[0], w("XBBBBBBP"));
    }

    #[test]
    fn triple_blocks_for_corners_rejects_unreachable_feet() {
        let slab = toy_triple_multi();
        // foot S does not exist on the col-1 (Y) words here.
        assert!(slab.blocks_for_corners([b'X', b'Y', b'Z'], [b'P', b'S', b'T'], 1_000_000).is_empty());
    }

    #[test]
    fn pair_rows_ok_requires_all_seven_rows_0_to_6_valid() {
        let bg = Bigrams::from_words(&["AA", "BB"]);
        // rows 0..=6 all (A,A): valid. (feet at row 7 differ, irrelevant.)
        assert!(pair_rows_ok(&w("AAAAAAAP"), &w("AAAAAAAR"), &bg));
        // row 0 tops (X,Y) is not a bigram here ⇒ a left-to-right play is illegal,
        // even though rows 1..=6 are all (A,A). (The Slab pair kernel, gating only
        // rows 1..=6, would have missed this.)
        assert!(!pair_rows_ok(&w("XAAAAAAP"), &w("YAAAAAAR"), &bg));
        // an interior row (row 2: B vs A) breaks it.
        assert!(!pair_rows_ok(&w("AABAAAAP"), &w("AAAAAAAR"), &bg));
        // row 7 (the spine foot) is excluded: feet (P,Q) need not be a bigram.
        assert!(pair_rows_ok(&w("AAAAAAAP"), &w("AAAAAAAQ"), &bg));
    }

    #[test]
    fn pair_rows_ok_bottom_requires_positions_1_to_7_valid() {
        let bg = Bigrams::from_words(&["AA", "BB"]);
        // positions 1..=7 all (A,A): valid. (position 0 = spine, differs, excluded.)
        assert!(pair_rows_ok_bottom(&w("PAAAAAAA"), &w("RAAAAAAA"), &bg));
        // position 7 (the row-14 fill transient) tops (X,Y) is not a bigram ⇒ a
        // left-to-right bottom play is illegal, even though positions 1..=6 are (A,A).
        assert!(!pair_rows_ok_bottom(&w("PAAAAAAX"), &w("RAAAAAAY"), &bg));
        // an interior row (position 2: B vs A) breaks it.
        assert!(!pair_rows_ok_bottom(&w("PABAAAAA"), &w("RAAAAAAA"), &bg));
        // position 0 (the spine foot) is excluded: tops (P,Q) need not be a bigram.
        assert!(pair_rows_ok_bottom(&w("PAAAAAAA"), &w("QAAAAAAA"), &bg));
        // equivalence with the reversed top-edge check.
        let rev = |s: &str| -> Vec<u8> { s.bytes().rev().collect() };
        assert_eq!(
            pair_rows_ok_bottom(&w("PAAAAAAA"), &w("RAAAAAAA"), &bg),
            pair_rows_ok(&rev("PAAAAAAA"), &rev("RAAAAAAA"), &bg)
        );
    }

    #[test]
    fn tetragrams_recognise_four_letter_words_and_ignore_others() {
        let t = Tetragrams::from_words(&["TROD", "OXEN", "AAH", "QUEY", "CASTE", ""]);
        assert!(t.ok(b'T', b'R', b'O', b'D'));
        assert!(t.ok(b'O', b'X', b'E', b'N'));
        assert!(t.ok(b'Q', b'U', b'E', b'Y'));
        assert!(!t.ok(b'T', b'R', b'O', b'P'), "TROP not in this toy list");
        assert!(!t.ok(b'A', b'A', b'H', b'A'), "AAH is length 3, not a tetragram");
        assert!(!t.ok(b'C', b'A', b'S', b'T'), "CASTE is length 5, not a tetragram");
        assert!(!t.ok(b'D', b'O', b'R', b'T'), "tetragrams are directional");
    }

    /// Toy quad-slab: tops (W,X,Y,Z) across four columns; the only valid tetragrams
    /// are AAAA and BBBB, so the four columns co-exist iff their whole interior agrees.
    fn toy_quad() -> QuadSlab {
        let tetragrams = Tetragrams::from_words(&["AAAA", "BBBB"]);
        let words8 = vec![
            w("WAAAAAAP"),
            w("WBBBBBBQ"),
            w("XAAAAAAR"),
            w("XBBBBBBS"),
            w("YAAAAAAT"),
            w("YBBBBBBU"),
            w("ZAAAAAAV"),
            w("ZBBBBBBW"),
            w("VAAAAAAA"), // decoy: wrong first letter (V), never selected for tops W/X/Y/Z
        ];
        QuadSlab::new(&words8, tetragrams)
    }

    #[test]
    fn quad_kernel_pairs_only_tetragram_consistent_interiors() {
        let slab = toy_quad();
        let mut feet = slab.feet_for_top([b'W', b'X', b'Y', b'Z'], 1_000_000);
        feet.sort();
        // AAAA columns → (P,R,T,V); BBBB → (Q,S,U,W); mixed interiors rejected.
        assert_eq!(feet, vec![[b'P', b'R', b'T', b'V'], [b'Q', b'S', b'U', b'W']]);
    }

    #[test]
    fn quad_kernel_blocks_for_corners_returns_concrete_words() {
        let slab = toy_quad();
        let blocks = slab.blocks_for_corners([b'W', b'X', b'Y', b'Z'], [b'P', b'R', b'T', b'V'], 1_000_000);
        assert_eq!(blocks.len(), 1, "only the all-A interior reaches these feet");
        assert_eq!(blocks[0].words[0], w("WAAAAAAP"));
        assert_eq!(blocks[0].words[3], w("ZAAAAAAV"));
        assert_eq!(blocks[0].feet, [b'P', b'R', b'T', b'V']);
    }

    /// Two distinct interiors reaching the SAME corners — the multiset freedom the
    /// closure exploits. Tops (W,X,Y,Z), feet (P,R,T,V) reachable by all-A and all-B.
    fn toy_quad_multi() -> QuadSlab {
        let tetragrams = Tetragrams::from_words(&["AAAA", "BBBB"]);
        let words8 = vec![
            w("WAAAAAAP"),
            w("XAAAAAAR"),
            w("YAAAAAAT"),
            w("ZAAAAAAV"),
            w("WBBBBBBP"),
            w("XBBBBBBR"),
            w("YBBBBBBT"),
            w("ZBBBBBBV"),
        ];
        QuadSlab::new(&words8, tetragrams)
    }

    #[test]
    fn quad_blocks_for_corners_enumerates_all_interiors() {
        let slab = toy_quad_multi();
        let mut blocks = slab.blocks_for_corners([b'W', b'X', b'Y', b'Z'], [b'P', b'R', b'T', b'V'], 1_000_000);
        blocks.sort_by(|a, b| a.words[0].cmp(&b.words[0]));
        assert_eq!(blocks.len(), 2, "two interior fillings reach these corners");
        assert_eq!(blocks[0].words[0], w("WAAAAAAP"));
        assert_eq!(blocks[1].words[0], w("WBBBBBBP"));
    }

    #[test]
    fn quad_blocks_for_corners_rejects_unreachable_feet() {
        let slab = toy_quad_multi();
        // foot S does not exist on the col-3 (Z) words here.
        assert!(slab.blocks_for_corners([b'W', b'X', b'Y', b'Z'], [b'P', b'R', b'T', b'S'], 1_000_000).is_empty());
    }

    #[test]
    fn trigram_rows_ok_bottom_requires_positions_1_to_7_valid() {
        let tg = Trigrams::from_words(&["AAA", "BBB"]);
        // positions 1..=7 all (A,A,A): valid. (position 0 = spine, excluded.)
        assert!(trigram_rows_ok_bottom(&w("PAAAAAAA"), &w("RAAAAAAA"), &w("TAAAAAAA"), &tg));
        // position 7 (row-14 fill transient) (X,Y,Z) not a trigram ⇒ illegal.
        assert!(!trigram_rows_ok_bottom(&w("PAAAAAAX"), &w("RAAAAAAY"), &w("TAAAAAAZ"), &tg));
        // an interior row (position 2: B,A,A) breaks it.
        assert!(!trigram_rows_ok_bottom(&w("PABAAAAA"), &w("RAAAAAAA"), &w("TAAAAAAA"), &tg));
    }

    #[test]
    fn quad_rows_ok_bottom_requires_positions_1_to_7_valid() {
        let tt = Tetragrams::from_words(&["AAAA", "BBBB"]);
        // positions 1..=7 all A: valid. (position 0 = spine, excluded.)
        assert!(quad_rows_ok_bottom(&w("PAAAAAAA"), &w("RAAAAAAA"), &w("TAAAAAAA"), &w("VAAAAAAA"), &tt));
        // position 7 (row-14 fill transient) (W,X,Y,Z) not a tetragram ⇒ illegal.
        assert!(!quad_rows_ok_bottom(&w("PAAAAAAW"), &w("RAAAAAAX"), &w("TAAAAAAY"), &w("VAAAAAAZ"), &tt));
        // an interior row (position 3: A,B,A,A) breaks it.
        assert!(!quad_rows_ok_bottom(&w("PAABAAAA"), &w("RAAAAAAA"), &w("TAAAAAAA"), &w("VAAAAAAA"), &tt));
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
