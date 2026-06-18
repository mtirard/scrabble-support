//! A shared board-mechanics layer for the construction spikes (ADR-0008).
//!
//! The `src/bin/spike_*.rs` binaries build a *lettered* board: they place real
//! CSW21 words, give each cell a physical **tile identity** (so a blank zeroes one
//! tile everywhere it appears), score the words with the engine scorer, validate
//! the maximal runs against the dictionary, and render the result. Before this
//! module each spike reimplemented those mechanics — a `WordInst`+score struct, a
//! `place_blanks` deficit solver, bespoke `a_id/b_id/…` id schemes with a parallel
//! `tiles` vector, a maximal-run scan, and an ASCII renderer — 3–5 ways each.
//!
//! This module owns the *mechanics* (not the search). It has two cooperating
//! pieces, so each caller pays only for the part it touches:
//!
//!  * [`Play`] — a boardless scored value (≈ the old `WordInst`) for the hot
//!    enumeration loop, which ranks hundreds of thousands of *hypothetical*
//!    candidates and must stay zero-allocation: a `Play` scores with no board.
//!  * [`Board`] — an auto-identity board (assembly, validation, render) for the
//!    *winning* candidate and the ×27 family's incremental builds: [`Board::lay`]
//!    mints and inherits tile ids automatically, so final assembly never hand-
//!    builds tile vectors or id schemes.
//!
//! Scoring is always delegated to [`crate::fill::word_score`] — the single source
//! of truth, never reimplemented here. Validation is a plain `Fn(&[u8]) -> bool`
//! closure the caller owns; blank placement is a free function. No traits until a
//! second concrete rule exists.

use crate::premium::Premiums;
use crate::topology::{Overlap, Word};
use crate::words::{li, BAG};
use crate::x27;
use std::collections::HashSet;

/// A physical tile's identity. A blanked tile reads 0 in *every* play that reuses
/// it, so blank semantics are keyed on this id, not on a board position.
pub type TileId = u32;

/// One word placement, scored in isolation: geometry + the physical tile id
/// behind each position. Reused positions score face value (no premium, no word
/// multiplier). This replaces the per-spike `WordInst`.
#[derive(Clone, Debug)]
pub struct Play {
    /// `'H'` (along a row) or `'V'` (down a column).
    pub dir: char,
    pub row: usize,
    pub col: usize,
    pub letters: Vec<u8>,
    /// 0-based positions reused from earlier plays (face value, no multiplier).
    pub reused: Vec<usize>,
    /// Physical tile id per position (`tiles[i]` is the tile at position `i`).
    pub tiles: Vec<TileId>,
}

impl Play {
    /// Premium-aware word score, *without* the bingo bonus. A position whose tile
    /// id is in `blanked` scores 0 (the blank); reused positions score face value.
    /// Delegates to [`crate::fill::word_score`] — the only scoring path.
    pub fn word_score(&self, prem: &Premiums, blanked: &HashSet<TileId>) -> u32 {
        let overlaps: Vec<Overlap> = self
            .reused
            .iter()
            .map(|&p| Overlap { index: p + 1, cross_turn: 0, cross_index: 0 })
            .collect();
        let word = Word {
            direction: self.dir,
            row: self.row,
            col: self.col,
            length: self.letters.len(),
            overlaps,
        };
        let blanks: Vec<usize> = (0..self.letters.len())
            .filter(|&i| blanked.contains(&self.tiles[i]))
            .collect();
        let s = std::str::from_utf8(&self.letters).expect("uppercase ASCII letters");
        crate::fill::word_score(prem, &word, s, &blanks)
    }

    /// [`Self::word_score`] plus the +50 bingo bonus (one per play).
    pub fn play_score(&self, prem: &Premiums, blanked: &HashSet<TileId>) -> u32 {
        self.word_score(prem, blanked) + 50
    }
}

/// Score of a turn that lays several words at once (a merge turn; a descender plus
/// its incidental cross-words): one +50 for the whole turn, each word scored once.
pub fn turn_score(prem: &Premiums, words: &[Play], blanked: &HashSet<TileId>) -> u32 {
    words.iter().map(|w| w.word_score(prem, blanked)).sum::<u32>() + 50
}

/// Place ≤`max_blanks` blanks over the placed `(tile_id, letter)` multiset so every
/// letter's distinct-id demand fits [`crate::words::BAG`]; blanks the lowest-`cost`
/// occurrence of each deficit letter. `None` if the deficit exceeds the budget.
///
/// The common call is `place_blanks(tiles, words::BLANKS, &cost)`. Ties in `cost`
/// are broken by the order tiles appear in `tiles` (a stable sort), so callers
/// that need a deterministic blank choice control it through that order.
pub fn place_blanks(
    tiles: &[(TileId, u8)],
    max_blanks: u32,
    cost: &dyn Fn(TileId) -> u32,
) -> Option<HashSet<TileId>> {
    let mut by_letter: [Vec<TileId>; 26] = Default::default();
    for &(id, b) in tiles {
        by_letter[li(b)].push(id);
    }
    let mut blanked = HashSet::new();
    let mut need = 0u32;
    for l in 0..26 {
        let demand = by_letter[l].len() as u32;
        if demand > BAG[l] as u32 {
            let deficit = demand - BAG[l] as u32;
            need += deficit;
            // blank the `deficit` lowest-cost occurrences of this letter
            let mut ids = by_letter[l].clone();
            ids.sort_by_key(|&id| cost(id));
            for &id in ids.iter().take(deficit as usize) {
                blanked.insert(id);
            }
        }
    }
    (need <= max_blanks).then_some(blanked)
}

/// A letter conflict at an already-occupied cell — a loud failure from
/// [`Board::lay`], never a silent mis-score.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub struct Conflict {
    pub r: usize,
    pub c: usize,
    pub had: u8,
    pub got: u8,
}

/// An auto-identity lettered board: assembly, validation, and render. Each new
/// cell gets a fresh [`TileId`]; an already-occupied cell reuses the id already
/// there, so a crossing word shares the physical tile automatically. Backed by a
/// 15×15 grid (the spikes' board size); `n ≤ 15`.
pub struct Board {
    n: usize,
    grid: [[u8; 15]; 15],
    ids: [[TileId; 15]; 15],
    prem: Premiums,
    next_id: TileId,
}

impl Board {
    /// 15×15 with the standard premium layout.
    pub fn standard() -> Board {
        Board::new(15)
    }

    /// N×N (`n ≤ 15`) with [`Premiums::for_board`] (empty masks off 15).
    pub fn new(n: usize) -> Board {
        assert!(n <= 15, "Board is backed by a 15×15 grid; n must be ≤ 15");
        Board {
            n,
            grid: [[0; 15]; 15],
            ids: [[0; 15]; 15],
            prem: Premiums::for_board(n),
            next_id: 1, // id 0 marks an empty cell
        }
    }

    pub fn n(&self) -> usize {
        self.n
    }

    /// The board's premium masks (owned, constructed once).
    pub fn premiums(&self) -> &Premiums {
        &self.prem
    }

    /// Lay `word` along a line from `(row, col)` (`dir` = `'H'`/`'V'`). Each NEW
    /// cell gets a fresh [`TileId`]; each already-occupied cell REUSES the id there
    /// (sharing the physical tile, recording the reused position). Returns the
    /// [`Play`] to score/report. Errors on a letter conflict at an occupied cell.
    /// Partial boards are fine — unfilled cells read as empty.
    pub fn lay(&mut self, dir: char, row: usize, col: usize, word: &[u8]) -> Result<Play, Conflict> {
        let mut tiles = Vec::with_capacity(word.len());
        let mut reused = Vec::new();
        for (i, &ch) in word.iter().enumerate() {
            let (r, c) = match dir {
                'H' => (row, col + i),
                'V' => (row + i, col),
                d => panic!("bad direction {d}"),
            };
            if self.grid[r][c] != 0 {
                if self.grid[r][c] != ch {
                    return Err(Conflict { r, c, had: self.grid[r][c], got: ch });
                }
                reused.push(i);
                tiles.push(self.ids[r][c]);
            } else {
                self.grid[r][c] = ch;
                self.ids[r][c] = self.next_id;
                tiles.push(self.next_id);
                self.next_id += 1;
            }
        }
        Ok(Play { dir, row, col, letters: word.to_vec(), reused, tiles })
    }

    /// The perpendicular cross-word a freshly-placed tile at `(r, c)` completes,
    /// if any (maximal run of length ≥2 across `main_dir`). The new tile is the
    /// only fresh position; every other cell of the run is `reused`. `main_dir` is
    /// the direction of the play that placed the tile, so the scan runs across it
    /// (`'H'` ⇄ `'V'`). Returns the [`Play`] to score, or `None` for a lone tile.
    pub fn cross_word(&self, r: usize, c: usize, main_dir: char) -> Option<Play> {
        let cdir = if main_dir == 'H' { 'V' } else { 'H' };
        let occ = |rr: usize, cc: usize| self.letter_at(rr, cc).is_some();
        if cdir == 'V' {
            let (mut s, mut e) = (r, r);
            while s > 0 && occ(s - 1, c) {
                s -= 1;
            }
            while e + 1 < self.n && occ(e + 1, c) {
                e += 1;
            }
            if e == s {
                return None;
            }
            let new_pos = r - s;
            let reused = (0..=e - s).filter(|&i| i != new_pos).collect();
            Some(self.read_play('V', s, c, e - s + 1, reused))
        } else {
            let (mut s, mut e) = (c, c);
            while s > 0 && occ(r, s - 1) {
                s -= 1;
            }
            while e + 1 < self.n && occ(r, e + 1) {
                e += 1;
            }
            if e == s {
                return None;
            }
            let new_pos = c - s;
            let reused = (0..=e - s).filter(|&i| i != new_pos).collect();
            Some(self.read_play('H', r, s, e - s + 1, reused))
        }
    }

    /// Read a [`Play`] straight off the board: letters + tile ids along a line of
    /// `len` cells from `(row, col)`, with `reused` (the positions already occupied
    /// before the lay that this Play describes) supplied by the caller.
    pub fn read_play(&self, dir: char, row: usize, col: usize, len: usize, reused: Vec<usize>) -> Play {
        let mut letters = Vec::with_capacity(len);
        let mut tiles = Vec::with_capacity(len);
        for i in 0..len {
            let (r, c) = if dir == 'H' { (row, col + i) } else { (row + i, col) };
            letters.push(self.letter_at(r, c).expect("cross-word cell is occupied"));
            tiles.push(self.id_at(r, c).expect("cross-word cell is occupied"));
        }
        Play { dir, row, col, letters, reused, tiles }
    }

    /// The tile id at `(row, col)`, or `None` if the cell is empty.
    pub fn id_at(&self, row: usize, col: usize) -> Option<TileId> {
        match self.ids[row][col] {
            0 => None,
            id => Some(id),
        }
    }

    /// The letter byte at `(row, col)`, or `None` if the cell is empty.
    pub fn letter_at(&self, row: usize, col: usize) -> Option<u8> {
        match self.grid[row][col] {
            0 => None,
            ch => Some(ch),
        }
    }

    /// The placed `(tile_id, letter)` multiset, deduped by id (a reused tile is
    /// counted once), in row-major cell order. The input to [`place_blanks`].
    pub fn tiles(&self) -> Vec<(TileId, u8)> {
        let mut seen = HashSet::new();
        let mut out = Vec::new();
        for r in 0..self.n {
            for c in 0..self.n {
                let id = self.ids[r][c];
                if id != 0 && seen.insert(id) {
                    out.push((id, self.grid[r][c]));
                }
            }
        }
        out
    }

    /// Every maximal occupancy run of length ≥2 on both axes (reuses
    /// [`x27::maximal_runs`]). Empty cells read as unoccupied, so partial boards
    /// need no special case.
    pub fn runs(&self) -> Vec<x27::Run> {
        x27::maximal_runs(&self.grid)
    }

    /// The maximal runs whose letters fail `in_dict` — empty ⇒ every run (played +
    /// incidental) is dictionary-legal. The ×27 family's validation gate; the
    /// predicate is a plain closure the caller owns. Returns rejections; never
    /// panics. (Reuses [`x27::invalid_runs`].)
    pub fn invalid_runs(&self, in_dict: &dyn Fn(&[u8]) -> bool) -> Vec<x27::Run> {
        x27::invalid_runs(&self.grid, in_dict)
    }

    /// ASCII grid: tiles whose id is in `blanked` are lowercased, empties are `.`,
    /// with a coordinate ruler. Includes a trailing newline after the last row, so
    /// callers `print!` it directly between their own `### Board` header and fence.
    pub fn render(&self, blanked: &HashSet<TileId>) -> String {
        let mut s = String::new();
        s.push_str("   ");
        for c in 0..self.n {
            s.push_str(&format!("{:>3}", c));
        }
        s.push('\n');
        for r in 0..self.n {
            s.push_str(&format!("{:>2} ", r));
            for c in 0..self.n {
                let ch = if self.grid[r][c] == 0 {
                    '.'
                } else if blanked.contains(&self.ids[r][c]) {
                    self.grid[r][c].to_ascii_lowercase() as char
                } else {
                    self.grid[r][c] as char
                };
                s.push_str(&format!("  {}", ch));
            }
            s.push('\n');
        }
        s
    }

    /// Sum of [`Play::play_score`] over `plays` (each a single-word bingo: +50
    /// apiece). Multi-word merge turns use [`turn_score`] instead.
    pub fn score_all(&self, plays: &[Play], blanked: &HashSet<TileId>) -> u32 {
        plays.iter().map(|p| p.play_score(&self.prem, blanked)).sum()
    }

    /// End-of-game leftover rack value: the **raw** face value (×1) of the bag tiles
    /// *not* placed on this board (see [`crate::words::rack_bonus_from_placed`]). The
    /// out-player banks **twice** this; the ×2 is applied at the game-score boundary
    /// ([`crate::game::score_game_with_blanks`]), not here. Blank tiles (ids in `blanked`)
    /// are excluded from the placed count — a placed blank consumed no bag letter,
    /// and an unplaced blank scores 0.
    pub fn rack_bonus(&self, blanked: &HashSet<TileId>) -> u32 {
        let mut placed = [0u8; 26];
        for (id, ch) in self.tiles() {
            if !blanked.contains(&id) {
                placed[crate::words::li(ch)] += 1;
            }
        }
        crate::words::rack_bonus_from_placed(&placed)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn w(s: &str) -> Vec<u8> {
        s.bytes().collect()
    }

    // ---- end-of-game rack bonus ----

    #[test]
    fn rack_bonus_blanked_tile_not_counted_as_placed() {
        // QI: Q is value 10. With Q laid as a real tile it leaves the bag's
        // single Q "placed"; blanking it returns that Q to the unplaced pool, so
        // the bonus rises by exactly VALUES[Q] = 10.
        let mut b = Board::standard();
        b.lay('H', 7, 7, &w("QI")).unwrap();
        let q_id = b.id_at(7, 7).unwrap();
        let none = HashSet::new();
        let blanked: HashSet<TileId> = [q_id].into_iter().collect();
        assert_eq!(b.rack_bonus(&blanked) - b.rack_bonus(&none), crate::words::VALUES[li(b'Q')]);
    }

    // ---- perpendicular cross-words ----

    #[test]
    fn cross_word_reads_the_perpendicular_run_a_new_tile_completes() {
        // Lay "DO" horizontally at (7,7)-(7,8), then a vertical word whose top tile
        // G lands at (7,9), completing the horizontal run "DOG". Scanning that G
        // perpendicular to its own ('V') lay returns the 'H' word DOG, with the two
        // pre-existing tiles reused and only G new.
        let mut b = Board::standard();
        b.lay('H', 7, 7, &w("DO")).unwrap();
        b.lay('V', 7, 9, &w("GO")).unwrap(); // (7,9)=G new, (8,9)=O new
        let x = b.cross_word(7, 9, 'V').unwrap();
        assert_eq!((x.dir, x.row, x.col), ('H', 7, 7));
        assert_eq!(x.letters, w("DOG"));
        assert_eq!(x.reused, vec![0, 1], "D,O reused; the new G is the only fresh cell");
    }

    #[test]
    fn cross_word_is_none_for_a_lone_tile() {
        // A new tile with no perpendicular neighbour completes no cross-word.
        let mut b = Board::standard();
        b.lay('V', 7, 9, &w("GO")).unwrap();
        assert!(b.cross_word(7, 9, 'V').is_none());
    }

    // ---- tile identity / blanks ----

    #[test]
    fn shared_tile_blanked_once_reads_zero_in_both_crossing_plays() {
        // Two words crossing at a single cell; blank that shared tile and it reads
        // 0 in BOTH plays' scores.
        let mut b = Board::standard();
        let h = b.lay('H', 7, 5, &w("AT")).unwrap(); // (7,5)=A (7,6)=T
        let v = b.lay('V', 7, 6, &w("TO")).unwrap(); // (7,6)=T reused, (8,6)=O
        let shared = b.id_at(7, 6).unwrap();
        assert!(v.reused.contains(&0), "the crossing T is recorded as reused");

        let prem = b.premiums();
        let no_blank = HashSet::new();
        let blanked: HashSet<TileId> = [shared].into_iter().collect();

        // T (value 1) zeroed in both words once blanked.
        assert_eq!(
            h.word_score(prem, &blanked),
            h.word_score(prem, &no_blank) - 1,
            "T drops out of AT"
        );
        assert_eq!(
            v.word_score(prem, &blanked),
            v.word_score(prem, &no_blank) - 1,
            "the same physical T drops out of TO"
        );
    }

    #[test]
    fn nonshared_blank_does_not_affect_another_play() {
        let mut b = Board::standard();
        let h = b.lay('H', 7, 0, &w("AT")).unwrap();
        let v = b.lay('V', 0, 5, &w("TO")).unwrap(); // disjoint from h
        let prem = b.premiums();
        let blanked: HashSet<TileId> = [v.tiles[0]].into_iter().collect();
        assert_eq!(
            h.word_score(prem, &blanked),
            h.word_score(prem, &HashSet::new()),
            "blanking a tile of v leaves h untouched"
        );
    }

    // ---- scoring parity ----

    #[test]
    fn play_score_reproduces_hand_computed_turn() {
        // Opener on row 7: centre (7,7) is a DW star, (7,3)/(7,11) are DL.
        // Place "DOG" at (7,7): D on DW★, O,G plain. base = 2+1+2=5, ×2 (DW) = 10,
        // +50 bingo = 60.  (D=2, O=1, G=2 by words::VALUES.)
        let mut b = Board::standard();
        let p = b.lay('H', 7, 7, &w("DOG")).unwrap();
        assert_eq!(p.word_score(b.premiums(), &HashSet::new()), 10);
        assert_eq!(p.play_score(b.premiums(), &HashSet::new()), 60);
    }

    #[test]
    fn play_word_score_matches_fill_word_score() {
        use crate::fill::word_score;
        let mut b = Board::standard();
        let p = b.lay('H', 7, 7, &w("DOG")).unwrap();
        let word = Word { direction: 'H', row: 7, col: 7, length: 3, overlaps: vec![] };
        assert_eq!(
            p.word_score(b.premiums(), &HashSet::new()),
            word_score(b.premiums(), &word, "DOG", &[]),
            "the module never drifts from fill::word_score"
        );
    }

    #[test]
    fn turn_score_charges_one_bingo_for_several_words() {
        let mut b = Board::standard();
        let p1 = b.lay('H', 7, 7, &w("DOG")).unwrap();
        let p2 = b.lay('V', 0, 0, &w("CAT")).unwrap();
        let prem = b.premiums();
        let nb = HashSet::new();
        assert_eq!(
            turn_score(prem, &[p1.clone(), p2.clone()], &nb),
            p1.word_score(prem, &nb) + p2.word_score(prem, &nb) + 50
        );
    }

    // ---- blank coupling ----

    #[test]
    fn place_blanks_blanks_lowest_cost_occurrence() {
        // Three Z tiles, BAG[Z]=1 ⇒ deficit 2; blank the two cheapest by cost.
        let tiles = [(10u32, b'Z'), (20, b'Z'), (30, b'Z')];
        let cost = |id: TileId| id; // 10 < 20 < 30
        let blanked = place_blanks(&tiles, 2, &cost).unwrap();
        assert_eq!(blanked, [10, 20].into_iter().collect());
    }

    #[test]
    fn place_blanks_none_when_deficit_exceeds_budget() {
        // Four Z tiles, BAG[Z]=1 ⇒ deficit 3 > budget 2.
        let tiles = [(1u32, b'Z'), (2, b'Z'), (3, b'Z'), (4, b'Z')];
        assert!(place_blanks(&tiles, 2, &|id| id).is_none());
    }

    #[test]
    fn place_blanks_respects_per_letter_bag_caps() {
        // E has BAG[E]=12; 12 Es fit with no blank. A 13th needs one.
        let twelve: Vec<(TileId, u8)> = (0..12).map(|i| (i, b'E')).collect();
        assert_eq!(place_blanks(&twelve, 2, &|id| id).unwrap().len(), 0);
        let thirteen: Vec<(TileId, u8)> = (0..13).map(|i| (i, b'E')).collect();
        assert_eq!(place_blanks(&thirteen, 2, &|id| id).unwrap().len(), 1);
    }

    // ---- auto-id inheritance ----

    #[test]
    fn lay_reuses_existing_id_at_crossing() {
        let mut b = Board::standard();
        let h = b.lay('H', 7, 0, &w("CAT")).unwrap();
        let v = b.lay('V', 7, 2, &w("TOP")).unwrap(); // (7,2)=T already there
        assert_eq!(v.tiles[0], h.tiles[2], "crossing tile id inherited");
        assert_eq!(v.reused, vec![0]);
        // the two new cells got fresh, distinct ids
        assert_ne!(v.tiles[1], v.tiles[0]);
        assert_ne!(v.tiles[2], v.tiles[1]);
        // letter_at mirrors id_at: occupied cells read their byte, empties None
        assert_eq!(b.letter_at(7, 2), Some(b'T'));
        assert_eq!(b.letter_at(9, 2), Some(b'P'));
        assert_eq!(b.letter_at(5, 5), None);
    }

    #[test]
    fn lay_conflict_on_letter_mismatch() {
        let mut b = Board::standard();
        b.lay('H', 7, 0, &w("CAT")).unwrap();
        let err = b.lay('V', 7, 2, &w("XOP")).unwrap_err(); // wants X at (7,2), has T
        assert_eq!(err, Conflict { r: 7, c: 2, had: b'T', got: b'X' });
    }

    // ---- runs / validation ----

    #[test]
    fn runs_finds_every_maximal_run_on_a_partial_board() {
        let mut b = Board::standard();
        b.lay('H', 0, 0, &w("CAT")).unwrap();
        b.lay('V', 1, 5, &w("DO")).unwrap();
        let runs = b.runs();
        assert!(runs.contains(&x27::Run { dir: 'H', row: 0, col: 0, word: w("CAT") }));
        assert!(runs.contains(&x27::Run { dir: 'V', row: 1, col: 5, word: w("DO") }));
        assert_eq!(runs.len(), 2);
    }

    #[test]
    fn invalid_runs_returns_exactly_the_failing_runs() {
        let mut b = Board::standard();
        b.lay('H', 0, 0, &w("CAT")).unwrap();
        b.lay('H', 2, 0, &w("ZZ")).unwrap();
        let ok: HashSet<Vec<u8>> = [w("CAT")].into_iter().collect();
        let in_dict = |word: &[u8]| ok.contains(word);
        let bad = b.invalid_runs(&in_dict);
        assert_eq!(bad, vec![x27::Run { dir: 'H', row: 2, col: 0, word: w("ZZ") }]);
    }

    #[test]
    fn invalid_runs_empty_when_all_legal() {
        let mut b = Board::standard();
        b.lay('H', 0, 0, &w("CAT")).unwrap();
        let in_dict = |word: &[u8]| word == b"CAT";
        assert!(b.invalid_runs(&in_dict).is_empty());
    }

    // ---- render ----

    #[test]
    fn render_lowercases_blanks_and_dots_empties() {
        let mut b = Board::new(3);
        b.lay('H', 0, 0, &w("CAT")).unwrap();
        let blanked: HashSet<TileId> = [b.id_at(0, 1).unwrap()].into_iter().collect();
        let out = b.render(&blanked);
        let lines: Vec<&str> = out.lines().collect();
        assert_eq!(lines[0], "     0  1  2", "coordinate ruler");
        assert_eq!(lines[1], " 0   C  a  T", "A at (0,1) lowercased as a blank");
        assert_eq!(lines[2], " 1   .  .  .", "empties are dots");
        assert!(out.ends_with('\n'), "trailing newline so callers print! directly");
    }
}
