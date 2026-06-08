//! src/profile.rs — the single source of truth for the scoring & premium profile
//! of a support and its plays. ONE traversal of `word_cells` feeds the support
//! aggregate (`Features` + analytic ceiling) and the per-play premium-coverage
//! breakdown; they are folds of the same pass and cannot disagree. Realised
//! per-play score is an opt-in overlay that defers to `fill::word_score` (the
//! canonical rule) — it is never re-derived. Dep-free, hand-rolled JSON.
//!
//! Index hazard reconciled here, once: `Turn.id` is 1-based, `Fill.words[i]` /
//! `Fill.blanks[i]` are 0-based by turn position, `Overlap.index` is 1-based.
//! Callers read named fields and never write `o.index - 1` again.

use std::collections::HashMap;

use crate::bitboard::Bb;
use crate::canon::d4_images;
use crate::fill::{word_cells, word_score};
use crate::params::Params;
use crate::premium::Premiums;
use crate::score::Features;
use crate::solve::Fill;
use crate::topology::{Topology, Word};
use crate::words::{BAG, VALUES};

/// Per-new-tile premium counts (reused/overlap cells never counted).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct PremiumCounts {
    pub tw: u32,
    pub dw: u32,
    pub tl: u32,
    pub dl: u32,
}

/// One play's geometry + premium coverage; `score` populated only after `with_fill`.
#[derive(Clone, Debug)]
pub struct PlayProfile {
    pub id: usize, // 1-based turn id, surfaced verbatim
    pub direction: char,
    pub row: usize,
    pub col: usize,
    pub length: usize,
    pub new_tiles: usize, // length - overlaps.len()
    pub overlaps: Vec<(usize, usize)>, // (1-based index, 1-based cross_turn)
    pub premiums: PremiumCounts,
    pub word_mult: u32, // ×1/2/3/4/6/9 this play's new tiles earn
    pub double_dip: u32, // new tiles on a letter premium inside a word-mult word
    pub leverage_sum: u32, // diagnostic: multiplier mass this play carries (NOT additive into the ceiling)
    pub score: Option<u32>, // word_score + 50, only after with_fill
}

#[derive(Clone, Debug)]
pub struct Profile {
    pub features: Features,         // the existing 19-field aggregate (re-exported)
    pub upper_bound: u32,
    pub premium_coverage: f64,      // (tw+dw+tl+dl) / Σ new_tiles  — precomputed for 0015
    pub word_premium_coverage: f64, // (tw+dw) / Σ new_tiles
    pub plays: Vec<PlayProfile>,
    pub realised_total: Option<u32>, // Σ per-play score; == Fill.score by construction
}

/// The versioned column contract the WL side asserts against: ordered keys of
/// `support_row_json`. `leverage_sum` is deliberately absent — it is per-play and
/// is NOT additive into the ceiling (see `PlayProfile::leverage_sum`).
pub const COLUMNS: &[&str] = &[
    "word_count",
    "word_len_sum",
    "longest_word",
    "words_over_kp1",
    "tw",
    "dw",
    "tl",
    "dl",
    "word_mult_sum",
    "max_word_mult",
    "stacked_words",
    "double_dip",
    "total_reuse",
    "max_overlaps_per_word",
    "reuse_on_premium",
    "cyclomatic",
    "max_degree",
    "bbox_fill",
    "centroid_offset",
    "symmetry_residual",
    "upper_bound",
    "premium_coverage",
    "word_premium_coverage",
    "realised_total",
];

/// Letter multiplier of a single cell (1, 2, or 3).
fn letter_mult(prem: &Premiums, r: usize, c: usize) -> u32 {
    if prem.tl.get(r, c) {
        3
    } else if prem.dl.get(r, c) {
        2
    } else {
        1
    }
}

/// The 98 tile point values of the bag, sorted descending (blanks excluded — they
/// score 0 and only ever displace a real tile at a loss, so the ceiling uses none).
fn bag_values_desc() -> Vec<u32> {
    let mut v = Vec::with_capacity(98);
    for l in 0..26 {
        for _ in 0..BAG[l] {
            v.push(VALUES[l]);
        }
    }
    v.sort_unstable_by(|a, b| b.cmp(a));
    v
}

/// The support's occupied cell-set (union of every word's cells).
fn occupied(topo: &Topology) -> Bb {
    let mut b = Bb::ZERO;
    for t in &topo.turns {
        for (r, c) in word_cells(&t.word) {
            b.set(r, c);
        }
    }
    b
}

/// Board-spatial / shape features. Support-global (not per-cell), so this is a
/// second internal pass feeding `Features` — it has no per-play analogue.
fn board_spatial(topo: &Topology) -> (f64, f64, u32) {
    let p = Params::new(topo.n, topo.k, topo.m);
    let occ = occupied(topo);
    let cells = occ.cells();
    let n = cells.len() as f64;

    let (mut rmin, mut rmax, mut cmin, mut cmax) = (usize::MAX, 0usize, usize::MAX, 0usize);
    let (mut rsum, mut csum) = (0f64, 0f64);
    for &(r, c) in &cells {
        rmin = rmin.min(r);
        rmax = rmax.max(r);
        cmin = cmin.min(c);
        cmax = cmax.max(c);
        rsum += r as f64;
        csum += c as f64;
    }
    let bbox_area = ((rmax - rmin + 1) * (cmax - cmin + 1)) as f64;
    let bbox_fill = n / bbox_area;

    let centre = (topo.n / 2) as f64;
    let (rc, cc) = (rsum / n, csum / n);
    let centroid_offset = ((rc - centre).powi(2) + (cc - centre).powi(2)).sqrt();

    let symmetry_residual = d4_images(&p, &occ)
        .iter()
        .skip(1) // image 0 is the identity
        .map(|img| occ.xor(*img).popcount())
        .min()
        .unwrap_or(0);

    (bbox_fill, centroid_offset, symmetry_residual)
}

impl Profile {
    /// THE COMMON PATH: geometry + premium aggregate + ceiling for a sampled
    /// support, before any realisation. No `Fill`, no ceremony. The per-play
    /// `PlayProfile` rows and the support `Features` are folds of one and the same
    /// `word_cells` traversal, so they are structurally incapable of disagreeing.
    pub fn of(prem: &Premiums, topo: &Topology) -> Profile {
        let m = topo.turns.len() as u32;
        let kp1 = topo.k + 1;

        let mut f = Features {
            word_count: m,
            ..Default::default()
        };
        // Crossing-graph degree accumulator (per turn id, 1-based).
        let mut degree = vec![0u32; topo.turns.len() + 1];
        // Leverage per physical cell, accumulated across the words that touch it
        // (the analytic ceiling's rearrangement map).
        let mut leverage: HashMap<(usize, usize), u32> = HashMap::new();
        let mut plays = Vec::with_capacity(topo.turns.len());
        let mut new_tiles_total = 0u32;

        for t in &topo.turns {
            let w: &Word = &t.word;
            let cells = word_cells(w);

            f.word_len_sum += w.length as u32;
            f.longest_word = f.longest_word.max(w.length as u32);
            if w.length > kp1 {
                f.words_over_kp1 += 1;
            }

            // ONE enumerate of this word's cells: premium counts + word multiplier
            // + the per-cell leverage terms, all in the same pass. Word-multiplier-
            // dependent quantities (double_dip, new-tile leverage = letter·word
            // mult, reuse leverage = word mult) are finalised after the loop, once
            // `wm` is fully known — still a single traversal of `word_cells`.
            let mut pc = PremiumCounts::default();
            let mut wm = 1u32;
            let mut letter_prem_new_tiles = 0u32; // new tiles on a letter premium
            // Per-cell deferred leverage: (cell, letter_mult, is_reuse).
            let mut cell_terms: Vec<((usize, usize), u32, bool)> = Vec::with_capacity(cells.len());

            for (i, &(r, c)) in cells.iter().enumerate() {
                let is_reuse = w.overlaps.iter().any(|o| o.index - 1 == i);
                if is_reuse {
                    // Reused tile: no letter/word premium credited; its leverage is
                    // this word's multiplier paid out on the existing tile.
                    cell_terms.push(((r, c), 0, true));
                    continue;
                }
                if prem.tw.get(r, c) {
                    pc.tw += 1;
                    wm *= 3;
                }
                if prem.dw.get(r, c) {
                    pc.dw += 1;
                    wm *= 2;
                }
                let on_tl = prem.tl.get(r, c);
                let on_dl = prem.dl.get(r, c);
                if on_tl {
                    pc.tl += 1;
                }
                if on_dl {
                    pc.dl += 1;
                }
                if on_tl || on_dl {
                    letter_prem_new_tiles += 1;
                }
                cell_terms.push(((r, c), letter_mult(prem, r, c), false));
            }

            // Word-multiplier-dependent folds, now that `wm` is final.
            let play_double_dip = if wm >= 2 { letter_prem_new_tiles } else { 0 };
            let mut leverage_sum = 0u32;
            for ((r, c), lm, is_reuse) in cell_terms {
                let lev = if is_reuse { wm } else { lm * wm };
                *leverage.entry((r, c)).or_insert(0) += lev;
                leverage_sum += lev;
            }

            // Fold the per-play premium counts into the support aggregate (the
            // can't-disagree invariant: the aggregate IS the sum of these).
            f.tw += pc.tw;
            f.dw += pc.dw;
            f.tl += pc.tl;
            f.dl += pc.dl;
            f.word_mult_sum += wm;
            f.max_word_mult = f.max_word_mult.max(wm);
            if wm >= 4 {
                f.stacked_words += 1;
            }
            f.double_dip += play_double_dip;

            // Reuse + crossing-graph edges (iterates overlaps, not word_cells).
            let no = w.overlaps.len() as u32;
            f.total_reuse += no;
            f.max_overlaps_per_word = f.max_overlaps_per_word.max(no);
            degree[t.id] += no;
            for o in &w.overlaps {
                degree[o.cross_turn] += 1;
                let (r, c) = cells[o.index - 1];
                if prem.tw.get(r, c) || prem.dw.get(r, c) || prem.tl.get(r, c) || prem.dl.get(r, c) {
                    f.reuse_on_premium += 1;
                }
            }

            let new_tiles = w.length - w.overlaps.len();
            new_tiles_total += new_tiles as u32;
            plays.push(PlayProfile {
                id: t.id,
                direction: w.direction,
                row: w.row,
                col: w.col,
                length: w.length,
                new_tiles,
                overlaps: w.overlaps.iter().map(|o| (o.index, o.cross_turn)).collect(),
                premiums: pc,
                word_mult: wm,
                double_dip: play_double_dip,
                leverage_sum,
                score: None,
            });
        }

        f.cyclomatic = f.total_reuse.saturating_sub(m.saturating_sub(1));
        f.max_degree = degree.iter().copied().max().unwrap_or(0);

        let (bbox_fill, centroid_offset, symmetry_residual) = board_spatial(topo);
        f.bbox_fill = bbox_fill;
        f.centroid_offset = centroid_offset;
        f.symmetry_residual = symmetry_residual;

        // Analytic ceiling: pair the largest bag values with the largest leverages
        // (rearrangement inequality), + the 50-per-turn bingo floor.
        let mut levs: Vec<u32> = leverage.into_values().collect();
        levs.sort_unstable_by(|a, b| b.cmp(a));
        let values = bag_values_desc();
        let uplift: u32 = levs.iter().zip(values.iter()).map(|(&l, &v)| l * v).sum();
        let upper_bound = 50 * m + uplift;

        let denom = new_tiles_total as f64;
        let (premium_coverage, word_premium_coverage) = if new_tiles_total == 0 {
            (0.0, 0.0)
        } else {
            (
                (f.tw + f.dw + f.tl + f.dl) as f64 / denom,
                (f.tw + f.dw) as f64 / denom,
            )
        };

        Profile {
            features: f,
            upper_bound,
            premium_coverage,
            word_premium_coverage,
            plays,
            realised_total: None,
        }
    }

    /// Opt-in overlay: stamp realised per-play scores via `fill::word_score` (the
    /// canonical rule — never re-derived here) plus the +50 bingo per turn.
    /// `fill.words[i]` / `fill.blanks[i]` are indexed by turn position (0-based),
    /// aligned with `self.plays[i]`.
    pub fn with_fill(mut self, prem: &Premiums, topo: &Topology, fill: &Fill) -> Profile {
        let mut total = 0u32;
        for (i, t) in topo.turns.iter().enumerate() {
            let s = word_score(prem, &t.word, &fill.words[i], &fill.blanks[i]) + 50;
            self.plays[i].score = Some(s);
            total += s;
        }
        debug_assert_eq!(
            total, fill.score,
            "realised_total must equal Fill.score (scoring is not forked)"
        );
        self.realised_total = Some(total);
        self
    }

    /// Sugar for drill-down callers that always hold a `Fill`.
    pub fn realised(prem: &Premiums, topo: &Topology, fill: &Fill) -> Profile {
        Profile::of(prem, topo).with_fill(prem, topo, fill)
    }

    /// Flat per-support regression row (the `COLUMNS` contract). Hand-rolled JSON,
    /// house style; `null` for the absent realised tier so every row is rectangular
    /// for the WL `Dataset` import.
    pub fn support_row_json(&self) -> String {
        let f = &self.features;
        let realised = self
            .realised_total
            .map_or_else(|| "null".to_string(), |s| s.to_string());
        format!(
            "{{\"word_count\":{},\"word_len_sum\":{},\"longest_word\":{},\"words_over_kp1\":{},\
             \"tw\":{},\"dw\":{},\"tl\":{},\"dl\":{},\
             \"word_mult_sum\":{},\"max_word_mult\":{},\"stacked_words\":{},\"double_dip\":{},\
             \"total_reuse\":{},\"max_overlaps_per_word\":{},\"reuse_on_premium\":{},\
             \"cyclomatic\":{},\"max_degree\":{},\
             \"bbox_fill\":{:.6},\"centroid_offset\":{:.6},\"symmetry_residual\":{},\
             \"upper_bound\":{},\"premium_coverage\":{:.6},\"word_premium_coverage\":{:.6},\
             \"realised_total\":{}}}",
            f.word_count, f.word_len_sum, f.longest_word, f.words_over_kp1,
            f.tw, f.dw, f.tl, f.dl,
            f.word_mult_sum, f.max_word_mult, f.stacked_words, f.double_dip,
            f.total_reuse, f.max_overlaps_per_word, f.reuse_on_premium,
            f.cyclomatic, f.max_degree,
            f.bbox_fill, f.centroid_offset, f.symmetry_residual,
            self.upper_bound, self.premium_coverage, self.word_premium_coverage,
            realised,
        )
    }

    /// One JSON object per play, in turn order. `score` is `null` until `with_fill`.
    pub fn play_rows_json(&self) -> String {
        let rows: Vec<String> = self
            .plays
            .iter()
            .map(|p| {
                let score = p.score.map_or_else(|| "null".to_string(), |s| s.to_string());
                let overlaps: Vec<String> =
                    p.overlaps.iter().map(|(i, ct)| format!("[{i},{ct}]")).collect();
                format!(
                    "{{\"id\":{},\"direction\":\"{}\",\"row\":{},\"col\":{},\"length\":{},\
                     \"new_tiles\":{},\"tw\":{},\"dw\":{},\"tl\":{},\"dl\":{},\
                     \"word_mult\":{},\"double_dip\":{},\"leverage_sum\":{},\
                     \"score\":{},\"overlaps\":[{}]}}",
                    p.id, p.direction, p.row, p.col, p.length,
                    p.new_tiles, p.premiums.tw, p.premiums.dw, p.premiums.tl, p.premiums.dl,
                    p.word_mult, p.double_dip, p.leverage_sum,
                    score, overlaps.join(","),
                )
            })
            .collect();
        format!("[{}]", rows.join(","))
    }

    /// The full record: the flat support row with its per-play breakdown nested
    /// under `"plays"`. `null` for the absent realised tier throughout.
    pub fn to_json(&self) -> String {
        let row = self.support_row_json();
        // Splice the plays array in before the support row's closing brace.
        let body = &row[..row.len() - 1];
        format!("{body},\"plays\":{}}}", self.play_rows_json())
    }
}

impl From<&Profile> for Features {
    fn from(p: &Profile) -> Features {
        p.features.clone()
    }
}
