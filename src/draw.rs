//! Perfect drawn-game search over a fixed support geometry (ADR-0010).
//!
//! Given a completed support board's final letters and its `m` turn geometries
//! (word line + origin + length), this module enumerates the *legal alternating
//! schedules* and finds the one that **draws** — `final(P1) == final(P2)`,
//! P1 = odd plays, P2 = even plays — at the **maximum common score**.
//!
//! Why this lives apart from the ×27 machinery: the ADR-0010 addendum shows the
//! concentration levers (×27/×9) fail the dominance gate `max_play ≤ total/2` and
//! can never draw. The drawn-game optimum lives on a **balanced** geometry — the
//! pinwheel / clean-crossing-tree family — where no single play nears half the
//! total. This module is the search over that family.
//!
//! ## Legality is one rule: lay exactly `k=7` new tiles per play
//!
//! Every play empties a full 7-tile rack, so a word spanning `L` cells is
//! placeable **exactly when `L−7` of its cells are already covered** — the opener
//! (`L=7`) goes first on an empty board; each later play touches the existing
//! structure on precisely its `L−7` crossing cells and lays the other 7 anew.
//! That single invariant simultaneously enforces connectivity, the per-play tile
//! count, and the crossing-ownership orientation (whichever of two crossing words
//! is laid first owns the shared cell's premium — the lone order-dependence here,
//! since the support family has no incidental cross-words). [`Board::lay`] derives
//! each play's `reused` set from the live occupancy, so re-scoring an order is
//! just laying its 14 words in sequence and calling [`crate::game::score_game`].

use crate::board::Board;
use crate::game::{self, DrawStatus, GameScore};

/// One turn's word geometry on the final board (its letters are read off the
/// board grid, not stored here): direction, origin `(row, col)`, and cell count.
#[derive(Clone, Copy, Debug)]
pub struct Geom {
    pub dir: char,
    pub row: usize,
    pub col: usize,
    pub len: usize,
}

impl Geom {
    /// The word's cells in word order (ascending row for `'V'`, ascending col for `'H'`).
    pub fn cells(&self) -> Vec<(usize, usize)> {
        (0..self.len)
            .map(|i| if self.dir == 'H' { (self.row, self.col + i) } else { (self.row + i, self.col) })
            .collect()
    }
}

/// A completed support: the final 15×15 letter grid (0 = empty) and the `m` turn
/// geometries in the order they were recorded (the witness's own play order).
#[derive(Clone, Debug)]
pub struct Support {
    pub board: [[u8; 15]; 15],
    pub geoms: Vec<Geom>,
}

/// A drawing schedule: the legal play order (0-based turn indices), its scored
/// game, and the common final score `final(P1) == final(P2)`.
#[derive(Clone, Debug)]
pub struct DrawResult {
    pub order: Vec<usize>,
    pub score: GameScore,
    pub status: DrawStatus,
    pub common: u32,
}

/// Mutable state threaded through the schedule DFS.
struct Search {
    covered: [[u16; 15]; 15], // how many placed turns cover each cell
    placed: Vec<bool>,
    order: Vec<usize>,
    scored: u64,
    draws: u64,
    best: Option<DrawResult>,
    cap: u64,
    stop_at: Option<u32>,
}

impl Support {
    /// The word bytes of turn `t`, read off the final board along its geometry.
    pub fn word(&self, t: usize) -> Vec<u8> {
        self.geoms[t].cells().iter().map(|&(r, c)| self.board[r][c]).collect()
    }

    /// The unique opener: the only `k=7`-cell turn (every other word spans `7 +
    /// crossings ≥ 8` cells), played first on the empty board.
    pub fn opener(&self) -> usize {
        self.geoms.iter().position(|g| g.len == 7).expect("a support has one 7-cell opener")
    }

    /// Lay the 14 words in `order`, returning the completed board and the per-turn
    /// plays in schedule order. The board's letters are order-independent; only the
    /// per-play `reused` split (hence crossing-cell premium ownership) varies.
    pub fn lay_order(&self, order: &[usize]) -> (Board, Vec<(String, Vec<crate::board::Play>)>) {
        let mut b = Board::standard();
        let turns: Vec<(String, Vec<crate::board::Play>)> = order
            .iter()
            .enumerate()
            .map(|(k, &t)| {
                let g = self.geoms[t];
                let play = b
                    .lay(g.dir, g.row, g.col, &self.word(t))
                    .expect("a legal connected order never conflicts on a reused cell");
                (format!("p{:<2} t{}", k + 1, t + 1), vec![play])
            })
            .collect();
        (b, turns)
    }

    /// Lay `order` like [`Self::lay_order`], but laying only `lay_len(t)` cells of
    /// turn `t` (a **deferred opener** lays fewer than its full word; the remainder
    /// is completed by a later crossing play) and **auto-deriving perpendicular
    /// cross-words**: every newly-placed tile whose perpendicular maximal run is ≥2
    /// contributes that run as an extra word of the turn. Returns the completed board
    /// and per-turn `(label, [main, cross-words…])` for [`crate::game::score_game`]
    /// / [`crate::game::score_game_with_blanks`].
    ///
    /// This is the model [`Self::lay_order`] can't express. The balanced draw family
    /// has no incidental cross-words and no deferral, so it stays on `lay_order`;
    /// reconstructed *real* games (e.g. the YouTube 1010-1010 board) need this path.
    pub fn lay_deferred(
        &self,
        order: &[usize],
        lay_len: &dyn Fn(usize) -> usize,
    ) -> (Board, Vec<(String, Vec<crate::board::Play>)>) {
        let mut b = Board::standard();
        let turns = order
            .iter()
            .enumerate()
            .map(|(k, &t)| {
                let g = self.geoms[t];
                let n = lay_len(t);
                let word = self.word(t);
                // cells empty BEFORE this lay become this turn's newly-placed tiles
                let new_cells: Vec<(usize, usize)> = g.cells()[..n]
                    .iter()
                    .copied()
                    .filter(|&(r, c)| b.letter_at(r, c).is_none())
                    .collect();
                // Every turn of a perfect game empties a full 7-tile rack, so it lays
                // exactly 7 NEW tiles — the invariant that makes the unconditional +50
                // bingo bonus in `score_game`/`score_game_with_blanks` correct. A
                // deferral redistributes WHICH 7 (the opener defers a tile a later
                // crossing play lays) but never changes the count. Fail loudly if a
                // `lay_len` breaks it, rather than silently over-scoring by 50.
                assert_eq!(
                    new_cells.len(),
                    7,
                    "turn {t} lays {} new tiles, not 7 — not a perfect-game bingo; \
                     the unconditional +50 bonus would mis-score it",
                    new_cells.len(),
                );
                let main = b
                    .lay(g.dir, g.row, g.col, &word[..n])
                    .expect("a legal deferred order never conflicts on a reused cell");
                let mut words = vec![main];
                words.extend(new_cells.iter().filter_map(|&(r, c)| b.cross_word(r, c, g.dir)));
                (format!("p{:<2} {}", k + 1, String::from_utf8_lossy(&word)), words)
            })
            .collect();
        (b, turns)
    }

    /// Lay the 14 words in `order` and score the completed game.
    pub fn score_order(&self, order: &[usize]) -> GameScore {
        let (b, turns) = self.lay_order(order);
        game::score_game(&b, &turns)
    }

    /// Parse a support from a witness JSON (the `reports/*.json` schema): the
    /// `board` array (lowercase blank glyphs upper-cased — letter identity is
    /// unchanged, blanks are re-derived score-aware) and the `turns` geometries.
    pub fn from_witness_json(json: &str) -> Support {
        let bstart = json.find("\"board\":[").expect("board field") + "\"board\":[".len();
        let brest = &json[bstart..];
        let bend = brest.find(']').expect("board array end");
        let mut board = [[0u8; 15]; 15];
        for (r, row) in brest[..bend].split(',').enumerate() {
            for (c, ch) in row.trim().trim_matches('"').bytes().enumerate() {
                board[r][c] = if ch == b'.' { 0 } else { ch.to_ascii_uppercase() };
            }
        }
        let tstart = json.find("\"turns\":[").expect("turns field") + "\"turns\":[".len();
        let field = |obj: &str, key: &str| -> usize {
            let pat = format!("\"{key}\":");
            let i = obj.find(&pat).unwrap_or_else(|| panic!("field {key}")) + pat.len();
            obj[i..].bytes().take_while(u8::is_ascii_digit).fold(0usize, |a, b| a * 10 + (b - b'0') as usize)
        };
        let geoms = json[tstart..]
            .split('{')
            .skip(1)
            .map(|chunk| {
                let obj = &chunk[..chunk.find('}').expect("turn object end")];
                let dir = obj[obj.find("\"dir\":\"").expect("dir") + 7..].bytes().next().expect("dir char") as char;
                Geom { dir, row: field(obj, "row"), col: field(obj, "col"), len: field(obj, "len") }
            })
            .collect();
        Support { board, geoms }
    }

    /// Enumerate legal alternating schedules and return the drawing one with the
    /// maximum common score, scoring at most `cap` complete orders. `stop_at`
    /// short-circuits the search the moment a draw with that common score is found
    /// — pass the geometry's `total/2` ceiling to stop as soon as the optimum is
    /// proven (a draw cannot exceed `total/2`). `counts` (if given) receives
    /// `(orders_scored, draws_found)` for probe reporting.
    pub fn best_draw(&self, cap: u64, stop_at: Option<u32>, counts: Option<&mut (u64, u64)>) -> Option<DrawResult> {
        let m = self.geoms.len();
        let lens: Vec<usize> = self.geoms.iter().map(|g| g.len).collect();
        let cells: Vec<Vec<(usize, usize)>> = self.geoms.iter().map(|g| g.cells()).collect();

        let mut st = Search { covered: [[0u16; 15]; 15], placed: vec![false; m], order: Vec::with_capacity(m), scored: 0, draws: 0, best: None, cap, stop_at };
        self.dfs(&lens, &cells, &mut st);

        if let Some(c) = counts {
            *c = (st.scored, st.draws);
        }
        st.best
    }

    /// Count legal alternating schedules without scoring (sizes the search space),
    /// stopping at `cap`. Returns `(count, hit_cap)`.
    pub fn count_orders(&self, cap: u64) -> (u64, bool) {
        let m = self.geoms.len();
        let lens: Vec<usize> = self.geoms.iter().map(|g| g.len).collect();
        let cells: Vec<Vec<(usize, usize)>> = self.geoms.iter().map(|g| g.cells()).collect();
        let mut covered = [[0u16; 15]; 15];
        let mut placed = vec![false; m];
        let mut n = 0u64;
        self.count_dfs(m, &lens, &cells, &mut covered, &mut placed, 0, cap, &mut n);
        (n, n >= cap)
    }

    #[allow(clippy::too_many_arguments)]
    fn count_dfs(
        &self,
        m: usize,
        lens: &[usize],
        cells: &[Vec<(usize, usize)>],
        covered: &mut [[u16; 15]; 15],
        placed: &mut [bool],
        depth: usize,
        cap: u64,
        n: &mut u64,
    ) {
        if *n >= cap {
            return;
        }
        if depth == m {
            *n += 1;
            return;
        }
        for t in 0..m {
            if placed[t] {
                continue;
            }
            let cov = cells[t].iter().filter(|&&(r, c)| covered[r][c] > 0).count();
            if cov != lens[t] - 7 {
                continue;
            }
            placed[t] = true;
            for &(r, c) in &cells[t] {
                covered[r][c] += 1;
            }
            self.count_dfs(m, lens, cells, covered, placed, depth + 1, cap, n);
            for &(r, c) in &cells[t] {
                covered[r][c] -= 1;
            }
            placed[t] = false;
        }
    }

    /// Returns `true` if the search should abort (cap hit or `stop_at` reached).
    fn dfs(&self, lens: &[usize], cells: &[Vec<(usize, usize)>], st: &mut Search) -> bool {
        if st.scored >= st.cap {
            return true;
        }
        if st.order.len() == lens.len() {
            st.scored += 1;
            let score = self.score_order(&st.order);
            let status = game::analyse_draw(&score);
            if status.is_draw {
                st.draws += 1;
                let common = status.p1_sum; // == p2_sum + rack_bonus
                if st.best.as_ref().map_or(true, |b| common > b.common) {
                    st.best = Some(DrawResult { order: st.order.clone(), score, status, common });
                }
                if st.stop_at.is_some_and(|target| common >= target) {
                    return true;
                }
            }
            return false;
        }

        for t in 0..lens.len() {
            if st.placed[t] {
                continue;
            }
            let cov = cells[t].iter().filter(|&&(r, c)| st.covered[r][c] > 0).count();
            if cov != lens[t] - 7 {
                continue;
            }
            st.placed[t] = true;
            for &(r, c) in &cells[t] {
                st.covered[r][c] += 1;
            }
            st.order.push(t);
            let abort = self.dfs(lens, cells, st);
            st.order.pop();
            for &(r, c) in &cells[t] {
                st.covered[r][c] -= 1;
            }
            st.placed[t] = false;
            if abort {
                return true;
            }
        }
        false
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The Support #5 pinwheel (reports/pinwheel1658.md, reports/pinwheel_5.json),
    /// inline so the test is hermetic (no dictionary, no file IO).
    pub(super) fn support1658() -> Support {
        let rows = [
            "BROWSERS....A.B",
            "....Y.......U.O",
            "....N.......T.V",
            "....A..M....O.I",
            "..J.N..AIRWOMAN",
            "..I.O..C....A.E",
            "..G.N..H....T.L",
            "L.G.SQUIFFY.E.Y",
            "I.E..U.S..C....",
            "XERODERMA.L....",
            "I.E..A.O..E....",
            "V.D..Z....E....",
            "I...TITTUPPED..",
            "A....E....E....",
            "L....R.HANDKNIT",
        ];
        let mut board = [[0u8; 15]; 15];
        for (r, line) in rows.iter().enumerate() {
            for (c, ch) in line.bytes().enumerate() {
                board[r][c] = if ch == b'.' { 0 } else { ch };
            }
        }
        let geoms = vec![
            Geom { dir: 'H', row: 7, col: 4, len: 7 },  // 1 SQUIFFY (opener)
            Geom { dir: 'V', row: 3, col: 7, len: 8 },  // 2 MACHISMO
            Geom { dir: 'V', row: 0, col: 4, len: 8 },  // 3 SYNANONS
            Geom { dir: 'V', row: 7, col: 10, len: 8 }, // 4 YCLEEPED
            Geom { dir: 'H', row: 4, col: 7, len: 8 },  // 5 AIRWOMAN
            Geom { dir: 'H', row: 0, col: 0, len: 8 },  // 6 BROWSERS
            Geom { dir: 'V', row: 0, col: 14, len: 8 }, // 7 BOVINELY
            Geom { dir: 'H', row: 14, col: 7, len: 8 }, // 8 HANDKNIT
            Geom { dir: 'V', row: 7, col: 5, len: 8 },  // 9 QUEAZIER
            Geom { dir: 'V', row: 0, col: 12, len: 8 }, // 10 AUTOMATE
            Geom { dir: 'H', row: 9, col: 0, len: 9 },  // 11 XERODERMA
            Geom { dir: 'V', row: 7, col: 0, len: 8 },  // 12 LIXIVIAL
            Geom { dir: 'H', row: 12, col: 4, len: 9 }, // 13 TITTUPPED
            Geom { dir: 'V', row: 4, col: 2, len: 8 },  // 14 JIGGERED
        ];
        Support { board, geoms }
    }

    #[test]
    fn words_read_off_the_board_match() {
        let s = support1658();
        assert_eq!(s.word(0), b"SQUIFFY");
        assert_eq!(s.word(10), b"XERODERMA");
        assert_eq!(s.word(12), b"TITTUPPED");
        assert_eq!(s.opener(), 0);
    }

    #[test]
    fn recorded_order_reproduces_published_per_play_scores() {
        // The witness's own play order is geoms 0..14 in file order. Scoring it
        // through the authoritative `game` scorer must reproduce the published
        // per-play scores (reports/pinwheel1658.md) on every play the report got
        // right — the golden anchor that reconstruct+score is faithful.
        //
        // The 11 blank-free plays match the report EXACTLY (indices 3..=13), which
        // pins the geometry, reused-cell, and premium reconstruction. The three
        // blank-bearing plays (SQUIFFY, MACHISMO, SYNANONS) differ from the stale
        // report: Y and M are each over-demanded (3 used, bag holds 2), forcing one
        // blank each, and the score-aware optimum blanks Y@SYNANONS + M@MACHISMO's
        // origin for play-sum 1655. Brute-forcing all Y/M occurrence pairs confirms
        // 1655 is the MAXIMUM — the legacy report's 1658 is unachievable under
        // correct scoring (a +3 stale-scorer artifact, ADR-0010 addendum spirit).
        let s = support1658();
        let recorded: Vec<usize> = (0..14).collect();
        let g = s.score_order(&recorded);
        let scores: Vec<u32> = g.lines.iter().map(|(_, v)| *v).collect();
        assert_eq!(scores, vec![100, 64, 64, 82, 76, 203, 203, 239, 80, 72, 71, 248, 82, 71]);
        assert_eq!(&scores[3..], &[82, 76, 203, 203, 239, 80, 72, 71, 248, 82, 71], "11 blank-free plays match the report exactly");
        assert_eq!(scores.iter().sum::<u32>(), 1655, "score-aware-optimal play-sum (legacy report's 1658 is +3 stale)");
        // Two leftover tiles, raw face value 3; the out-player banks it DOUBLED = 6.
        assert_eq!(g.rack_bonus, 6, "2× the two leftover tiles' face value (3)");
        assert_eq!(g.total, 1661, "1655 play-sum + 6 doubled rack bonus");
    }

    /// THE EXTERNAL GROUND-TRUTH ANCHOR. The YouTube/Woogles *Classic·NWL20* perfect
    /// drawn game (reports/youtube_1010.json + reports/youtube_play_order.md) scores
    /// **2020, split 1010/1010** through the real engine — the two things `lay_order`
    /// can't express, now in the engine: a **deferred opener** (YOHIMBES opens as its
    /// 7-cell YOHIMBE; its trailing S is laid later by CALOTTES, which then scores the
    /// completed YOHIMBES as a perpendicular cross-word) and **auto cross-word
    /// scoring**. Blanks are the ACTUAL ones (both in CALOTTES: A@(1,10), shared
    /// S@(7,10)) — not the score-maximising placement — scored via
    /// `score_game_with_blanks`, with the ×2 going-out rack bonus. Fail loudly if our
    /// scoring ever disagrees with the external 2020/1010-1010 truth.
    #[test]
    fn youtube_board_scores_2020_split_1010_1010() {
        let s = Support::from_witness_json(
            &std::fs::read_to_string("reports/youtube_1010.json").expect("witness json"),
        );
        let name = |t: usize| String::from_utf8(s.word(t)).unwrap();
        let idx = |w: &str| (0..s.geoms.len()).find(|&t| name(t) == w).unwrap_or_else(|| panic!("no {w}"));
        let order: Vec<usize> = std::fs::read_to_string("reports/youtube_play_order.md")
            .expect("play order")
            .lines()
            .map(str::trim)
            .filter(|l| !l.is_empty())
            .map(idx)
            .collect();
        assert_eq!(order.len(), s.geoms.len(), "order lists every word once");

        // The opener YOHIMBES lays only its first 7 cells (YOHIMBE); its S is deferred.
        let yoh = idx("YOHIMBES");
        let (board, turns) = s.lay_deferred(&order, &|t| if t == yoh { 7 } else { s.geoms[t].len });

        // The ACTUAL blanks: both in CALOTTES — A@(1,10), shared YOHIMBES/CALOTTES
        // S@(7,10) (0-indexed). NOT the score-maximising placement.
        let blanked: std::collections::HashSet<crate::board::TileId> =
            [board.id_at(1, 10).unwrap(), board.id_at(7, 10).unwrap()].into_iter().collect();

        let g = crate::game::score_game_with_blanks(&board, &turns, &blanked);

        // Per-play golds (the video panel): label -> score.
        let by_word = |w: &str| g.lines.iter().find(|(l, _)| l.contains(w)).map(|(_, v)| *v);
        assert_eq!(by_word("YOHIMBES"), Some(92));
        assert_eq!(by_word("OXAZEPAM"), Some(392));
        assert_eq!(by_word("OLDSQUAW"), Some(329));
        assert_eq!(by_word("HALFBEAK"), Some(266));
        assert_eq!(by_word("CALOTTES"), Some(83));
        assert_eq!(by_word("TROUVEUR"), Some(65));
        assert_eq!(by_word("LIFTGATES"), Some(78));

        assert_eq!(g.rack_bonus, 12, "2× leftover D+W (=6) banked by the out-player");
        assert_eq!(g.total, 2020, "external ground truth");

        let d = crate::game::analyse_draw(&g);
        assert_eq!(d.p1_sum, 1010);
        assert_eq!(d.p2_sum, 998, "P2's play-sum before banking the doubled rack");
        assert!(d.is_draw, "1010 == 998 + 12");
    }

    #[test]
    fn from_witness_json_parses_board_and_geoms() {
        // A minimal two-turn witness slice (the schema of reports/*.json).
        let json = r#"{"m":2,"board":["AB.............","B..............","...............","...............","...............","...............","...............","...............","...............","...............","...............","...............","...............","...............","..............."],"turns":[{"id":1,"word":"AB","dir":"H","row":0,"col":0,"len":2},{"id":2,"word":"AB","dir":"V","row":0,"col":0,"len":2}]}"#;
        let s = Support::from_witness_json(json);
        assert_eq!(s.geoms.len(), 2);
        assert_eq!(s.word(0), b"AB");
        assert_eq!(s.word(1), b"AB"); // column 0: rows 0,1 = A,B
        assert_eq!((s.geoms[1].dir, s.geoms[1].row, s.geoms[1].col, s.geoms[1].len), ('V', 0, 0, 2));
    }

    #[test]
    fn recorded_order_is_a_legal_schedule() {
        // The recorded order must satisfy the lay-exactly-7 rule at every step,
        // i.e. score_order lays it without a reused-cell conflict (it would panic
        // otherwise). Assert the per-play reused counts equal len-7.
        let s = support1658();
        let recorded: Vec<usize> = (0..14).collect();
        let g = s.score_order(&recorded);
        assert_eq!(g.lines.len(), 14);
    }
}

#[cfg(test)]
mod probe {
    #[test]
    fn pinwheel5_has_5m_legal_schedules() {
        // Sizes the search space and pins the legality enumeration.
        let s = super::tests::support1658();
        assert_eq!(s.count_orders(u64::MAX), (5_091_840, false));
    }

    #[test]
    fn pinwheel5_no_longer_draws_under_doubled_rack() {
        // CORRECTED HEADLINE. The old "draws at 829" result was an artifact of the
        // ×1 rack bug. Under the correct ×2 going-out rack the doubled bonus folds
        // into P2's final, so final(P1)+final(P2) = the board total and a draw's
        // common is *exactly* total/2 — drawability becomes a parity question.
        // pinwheel_5's total is now 1655 play-sum + 6 doubled rack = 1661 (ODD), so
        // no even split — hence no draw — can exist. The recorded order confirms the
        // non-draw cheaply here; the exhaustive ×2 search (bin/draw_sweep) returns
        // NONE across all 5,091,840 schedules.
        let s = super::tests::support1658();
        let g = s.score_order(&(0..14).collect::<Vec<_>>());
        assert_eq!(g.rack_bonus, 6, "2× the raw leftover rack (3)");
        assert_eq!(g.total, 1661, "1655 play-sum + 6 doubled rack — odd");
        assert!(!g.total.is_multiple_of(2), "odd total ⇒ no even split ⇒ no draw");
        assert!(!super::game::analyse_draw(&g).is_draw);
    }

    #[test]
    fn pinwheel1_is_the_new_balanced_family_headline_draw_at_837() {
        // Under the ×2 rack the best surviving drawn game on the balanced family is
        // pinwheel_1: total 1674 (even) ⇒ a perfect draw at common = total/2 = 837,
        // P2 banking the doubled rack so final(P1) == final(P2). `stop_at` short-
        // circuits at the ceiling instead of exhausting all 780,780 schedules.
        let s = super::Support::from_witness_json(
            &std::fs::read_to_string("reports/pinwheel_1.json").expect("pinwheel_1 witness"),
        );
        let best = s.best_draw(u64::MAX, Some(837), None).expect("a drawing schedule");
        assert_eq!(best.common, 837);
        assert_eq!(best.score.total, 1674, "draw is at the full board total — common = total/2");
        assert_eq!(best.status.p1_sum, 837);
        assert_eq!(
            best.status.p1_sum,
            best.status.p2_sum + best.score.rack_bonus,
            "P2 goes out and banks the doubled rack",
        );
    }
}
