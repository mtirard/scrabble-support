//! Independent reachability oracle (the witness-finder).
//!
//! Given a BARE cell-set (no partition, no order) it searches for *some*
//! partition into plays + schedule proving reachability, by peeling a candidate
//! "last play" and recursing with backtracking. It re-encodes the legality
//! RULES via `is_legal_play`, but shares none of the generator's move-gen,
//! windowed scan, or dedup code — so a bug in those cannot pass this check.

use std::collections::HashMap;

use crate::bitboard::{Bb, STRIDE};
use crate::canon::canonical;
use crate::legality::is_legal_play;
use crate::params::Params;

/// Maximal runs of occupied cells within every row and column of `s`, as the
/// flat indices of each run (length >= K only).
fn maximal_runs(p: &Params, s: &Bb) -> Vec<Vec<usize>> {
    let mut runs = Vec::new();
    let push_run = |run: &mut Vec<usize>, runs: &mut Vec<Vec<usize>>| {
        if run.len() >= p.k {
            runs.push(run.clone());
        }
        run.clear();
    };

    for r in 0..p.n {
        let mut run = Vec::new();
        for c in 0..p.n {
            if s.get(r, c) {
                run.push(STRIDE * r + c);
            } else {
                push_run(&mut run, &mut runs);
            }
        }
        push_run(&mut run, &mut runs);
    }
    for c in 0..p.n {
        let mut run = Vec::new();
        for r in 0..p.n {
            if s.get(r, c) {
                run.push(STRIDE * r + c);
            } else {
                push_run(&mut run, &mut runs);
            }
        }
        push_run(&mut run, &mut runs);
    }
    runs
}

/// All K-element subsets of `items` (small K only).
fn combinations(items: &[usize], k: usize) -> Vec<Vec<usize>> {
    let mut out = Vec::new();
    let mut idx: Vec<usize> = (0..k).collect();
    if k == 0 || k > items.len() {
        return out;
    }
    loop {
        out.push(idx.iter().map(|&i| items[i]).collect());
        // advance the combination indices
        let mut i = k;
        loop {
            if i == 0 {
                return out;
            }
            i -= 1;
            if idx[i] != i + items.len() - k {
                break;
            }
        }
        idx[i] += 1;
        for j in i + 1..k {
            idx[j] = idx[j - 1] + 1;
        }
    }
}

fn mask_of(indices: &[usize]) -> Bb {
    let mut b = Bb::ZERO;
    for &i in indices {
        b = b.or(Bb::from_bit(i));
    }
    b
}

/// Does `s` admit a legal play-sequence (an opener through the centre, then
/// m-1 connected gapless plays)? Memoised on the canonical form.
pub fn is_reachable(p: &Params, s: &Bb) -> bool {
    let mut memo: HashMap<Bb, bool> = HashMap::new();
    reachable(p, s, &mut memo)
}

fn reachable(p: &Params, s: &Bb, memo: &mut HashMap<Bb, bool>) -> bool {
    let key = canonical(p, s);
    if let Some(&v) = memo.get(&key) {
        return v;
    }

    let count = s.popcount() as usize;
    let result = if count == p.k {
        // a single block must itself be a valid opener
        is_legal_play(p, &Bb::ZERO, s)
    } else {
        let mut found = false;
        'outer: for run in maximal_runs(p, s) {
            for sub in combinations(&run, p.k) {
                let play = mask_of(&sub);
                let rem = s.xor(play);
                if !p.is_connected_centred(&rem) {
                    continue;
                }
                if !is_legal_play(p, &rem, &play) {
                    continue;
                }
                if reachable(p, &rem, memo) {
                    found = true;
                    break 'outer;
                }
            }
        }
        found
    };

    memo.insert(key, result);
    result
}
