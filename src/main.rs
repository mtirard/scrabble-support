//! CLI driver: enumerate canonical supports and report per-ply frontier growth.
//!
//! Usage: supports [N K m] [--max-depth D] [--witness]
//!   defaults to the toy board (7 3 6).
//! The frontier growth ratio is the feasibility signal for the target board.

use scrabble_support::engine_a::enumerate;
use scrabble_support::params::Params;
use scrabble_support::premium::Premiums;
use scrabble_support::render::{render, render_order};
use scrabble_support::sample::{sample, Bias, Family};
use scrabble_support::profile::Profile;
use scrabble_support::score::Features;
use scrabble_support::topology::Topology;
use scrabble_support::witness::is_reachable;

fn flag_val<'a>(args: &'a [String], name: &str) -> Option<&'a String> {
    args.iter()
        .position(|a| a == name)
        .and_then(|i| args.get(i + 1))
}

fn main() {
    let args: Vec<String> = std::env::args().skip(1).collect();

    // Flags that take a following value.
    const VALUE_FLAGS: &[&str] = &[
        "--max-depth", "--samples", "--seed", "--max-attempts", "--dict", "--dataset",
        "--max-steps", "--cap", "--batch", "--only", "--report-json", "--witness-in",
    ];
    let mut positional: Vec<&String> = Vec::new();
    let mut skip_next = false;
    for a in args.iter() {
        if skip_next {
            skip_next = false;
            continue;
        }
        if VALUE_FLAGS.contains(&a.as_str()) {
            skip_next = true;
        } else if a.starts_with("--") {
            // boolean flag, no value
        } else {
            positional.push(a);
        }
    }

    let (n, k, m) = match positional.as_slice() {
        [] => (7, 3, 6),
        [n, k, m] => (
            n.parse().expect("N"),
            k.parse().expect("K"),
            m.parse().expect("m"),
        ),
        _ => {
            eprintln!("usage: supports [N K m] [--max-depth D] [--witness]");
            std::process::exit(2);
        }
    };

    let max_depth = flag_val(&args, "--max-depth")
        .and_then(|s| s.parse().ok())
        .unwrap_or(m);
    let do_witness = args.iter().any(|a| a == "--witness");
    let p = Params::new(n, k, m);

    // Sampler mode: --samples N [--seed S] [--max-attempts A]
    if let Some(n_samples) = flag_val(&args, "--samples").and_then(|s| s.parse::<usize>().ok()) {
        let seed = flag_val(&args, "--seed").and_then(|s| s.parse().ok()).unwrap_or(1);
        let max_attempts = flag_val(&args, "--max-attempts")
            .and_then(|s| s.parse().ok())
            .unwrap_or(100_000);
        let bias = if args.iter().any(|a| a == "--sparse") {
            Bias::Sparse
        } else if args.iter().any(|a| a == "--dense") {
            Bias::Dense
        } else {
            Bias::Uniform
        };
        let emit = args.iter().any(|a| a == "--emit");
        let family = if args.iter().any(|a| a == "--clean") {
            Family::Tree
        } else if args.iter().any(|a| a == "--crossing") {
            Family::Crossing
        } else {
            Family::Geometric
        };
        let realise = args.iter().any(|a| a == "--realise");
        let dict = flag_val(&args, "--dict")
            .cloned()
            .unwrap_or_else(|| "/Users/mtirard/Developer/scrabble/CSW21.txt".to_string());
        let dataset = flag_val(&args, "--dataset").cloned();
        let max_steps = flag_val(&args, "--max-steps")
            .and_then(|s| s.parse().ok())
            .unwrap_or(1_000_000);
        let calibrate = args.iter().any(|a| a == "--calibrate");
        let cap = flag_val(&args, "--cap").and_then(|s| s.parse().ok()).unwrap_or(300);
        let resolve_budget_hit = args.iter().any(|a| a == "--resolve-budget-hit");
        let clingo_realise = args.iter().any(|a| a == "--clingo-realise");
        let batch = flag_val(&args, "--batch").and_then(|s| s.parse().ok()).unwrap_or(3);
        let best_score = args.iter().any(|a| a == "--best-score");
        // Seed the constructive all-8-TW pinwheel (src/pinwheel.rs) and let the
        // sampler only fill the remaining plays, instead of pure random growth.
        // Forces the Crossing family (the seed's family).
        let pinwheel = args.iter().any(|a| a == "--pinwheel");
        // Fix only the four ×9 frames, free the scaffold: a guided search finds the
        // connectors (src/pinwheel.rs::frame_segments, sample::sample_frames). `Some`
        // selects the chirality (`--mirror` = the reflected pinwheel).
        let frames = if args.iter().any(|a| a == "--frames") {
            Some(args.iter().any(|a| a == "--mirror"))
        } else {
            None
        };
        // Realise/optimise only the support at this sample index (the rest are still
        // sampled — cheap — to keep index `i` identical to a full run, but skipped in
        // the expensive realise+#maximize step). For drilling into one support.
        let only = flag_val(&args, "--only").and_then(|s| s.parse::<usize>().ok());
        // Emit a full markdown-able JSON report (board + per-play table) for the
        // `--only` support: its optimised fill, rendered downstream.
        let report_json = flag_val(&args, "--report-json").cloned();
        // Load a saved witness fill (`<report>.witness`) to seed the optimiser and
        // SKIP the realise churn — we already proved this support realizable once.
        let witness_in = flag_val(&args, "--witness-in").cloned();
        run_sampler(
            &p, n_samples, seed, max_attempts, bias, family, emit, realise, &dict, dataset,
            max_steps, calibrate, cap, resolve_budget_hit, clingo_realise, batch, best_score, only,
            report_json, witness_in, pinwheel, frames,
        );
        return;
    }

    println!(
        "board N={} K={} m={}  (M = {} cells)  exploring {} plies",
        n,
        k,
        m,
        m * k,
        max_depth.min(m)
    );

    let start = std::time::Instant::now();
    let e = enumerate(&p, max_depth);
    let elapsed = start.elapsed();

    println!("\n depth | canonical supports |  growth");
    println!("-------+--------------------+---------");
    let mut prev: Option<usize> = None;
    for (i, &count) in e.frontier.iter().enumerate() {
        let depth = i + 1;
        let growth = match prev {
            Some(pc) if pc > 0 => format!("{:.2}x", count as f64 / pc as f64),
            _ => "  -".to_string(),
        };
        println!("  {:4} | {:18} | {:>7}", depth, count, growth);
        prev = Some(count);
    }
    println!("\nelapsed: {:.3?}", elapsed);

    if do_witness {
        let layer = &e.final_layer;
        print!(
            "witness-check {} supports at depth {} ... ",
            layer.len(),
            e.frontier.len()
        );
        let bad = layer.iter().filter(|s| !is_reachable(&p, s)).count();
        if bad == 0 {
            println!("all reachable ✓");
        } else {
            println!("FAILED: {bad} not witnessed");
            std::process::exit(1);
        }
    }
}

/// Load a saved witness fill (the `<report>.witness` sidecar: one line per turn in
/// turn order, `<WORD> <comma-separated-0-based-blank-positions>`) and rebuild the
/// [`Fill`], recomputing its true score against the topology. Returns `None` (with a
/// stderr note) if the file is missing/malformed or the turn count disagrees — the
/// words must align with the regenerated topology's turn order.
fn load_witness(
    topo: &Topology,
    prem: &Premiums,
    path: &str,
) -> Option<scrabble_support::solve::Fill> {
    use scrabble_support::fill::turn_score;
    use scrabble_support::solve::Fill;

    let text = match std::fs::read_to_string(path) {
        Ok(t) => t,
        Err(e) => {
            eprintln!("could not read witness {path}: {e}");
            return None;
        }
    };
    let lines: Vec<&str> = text.lines().filter(|l| !l.trim().is_empty()).collect();
    if lines.len() != topo.turns.len() {
        eprintln!(
            "witness {path} has {} lines but topology has {} turns",
            lines.len(),
            topo.turns.len()
        );
        return None;
    }
    let mut wds = Vec::with_capacity(lines.len());
    let mut blanks = Vec::with_capacity(lines.len());
    for line in lines {
        let mut it = line.splitn(2, ' ');
        wds.push(it.next().unwrap_or("").to_string());
        let bl: Vec<usize> = match it.next() {
            Some(s) if !s.trim().is_empty() => {
                s.trim().split(',').filter_map(|x| x.parse().ok()).collect()
            }
            _ => Vec::new(),
        };
        blanks.push(bl);
    }
    let score: u32 = topo
        .turns
        .iter()
        .enumerate()
        .map(|(i, t)| turn_score(prem, t, &wds[i], &blanks[i]))
        .sum();
    Some(Fill { words: wds, blanks, score })
}

/// Emit a JSON report for one support's *optimised* realisation: the final board
/// grid (n×n chars; '.' empty, uppercase tile, lowercase blank) plus a per-play
/// row (word, direction, origin, new tiles, blanks, overlaps, premium hits, and the
/// play's true score). Realises with the env-selected realiser, then refines the
/// fill with the capped `#maximize` ([`best_achievable_fill`]). Rendered to markdown
/// downstream. No-op (with a stderr note) if the support does not realise.
#[allow(clippy::too_many_arguments)]
fn report_one(
    p: &Params,
    prem: &Premiums,
    supports: &[scrabble_support::sample::Played],
    idx: usize,
    dict: &str,
    max_steps: usize,
    cap: usize,
    out: &str,
    witness_in: Option<&str>,
) {
    use scrabble_support::calibrate::best_achievable_fill;
    use scrabble_support::fill::turn_cells;
    use scrabble_support::solve::{realise_greedy, Outcome};
    use scrabble_support::words::WordList;

    if idx >= supports.len() {
        eprintln!("--report-json: --only {idx} out of range ({} supports)", supports.len());
        return;
    }
    let lengths: Vec<usize> = (p.k..=p.n).collect();
    let words = match WordList::load(dict, &lengths) {
        Ok(w) => w,
        Err(e) => {
            eprintln!("could not load dictionary {dict}: {e}");
            return;
        }
    };
    let topo = Topology::from_played(p, &supports[idx]);
    let pools: Vec<Vec<String>> =
        topo.turns.iter().map(|t| words.of_len(t.word.length).to_vec()).collect();
    // Witness fill: load a saved one (skips the realise churn) or realise fresh.
    let greedy = match witness_in {
        Some(path) => match load_witness(&topo, prem, path) {
            Some(fill) => {
                println!("loaded witness from {path} (score {}) — skipping realise", fill.score);
                fill
            }
            None => return,
        },
        None => match realise_greedy(&topo, prem, &pools, max_steps).outcome {
            Outcome::Realized(fill) => fill,
            Outcome::Exhausted => {
                eprintln!("support {idx} is unrealizable (Exhausted) — no report");
                return;
            }
            Outcome::BudgetHit => {
                eprintln!("support {idx} hit the step budget without realising — no report");
                return;
            }
        },
    };
    let feas = greedy.score;
    // Persist the witness next to the report so future optimisation skips realise.
    let wpath = format!("{out}.witness");
    let wtext: String = topo
        .turns
        .iter()
        .enumerate()
        .map(|(ti, _)| {
            let bl: Vec<String> = greedy.blanks[ti].iter().map(|b| b.to_string()).collect();
            format!("{} {}\n", greedy.words[ti], bl.join(","))
        })
        .collect();
    if let Err(e) = std::fs::write(&wpath, &wtext) {
        eprintln!("could not write witness {wpath}: {e}");
    }
    let best = best_achievable_fill(&topo, prem, &pools, &greedy, cap);
    // The single-traversal profile owns the per-play premium/score breakdown and
    // the analytic ceiling (ADR-0006); the word text and blank positions below
    // come from the fill itself.
    let prof = Profile::realised(prem, &topo, &best);
    let ub = prof.upper_bound;

    // Final board grid from the optimised fill.
    let n = topo.n;
    let mut grid = vec![vec!['.'; n]; n];
    for (ti, turn) in topo.turns.iter().enumerate() {
        let wb = best.words[ti].as_bytes();
        for (i, &(r, c)) in turn_cells(turn).iter().enumerate() {
            let ch = wb[i] as char;
            grid[r][c] = if best.blanks[ti].contains(&i) { ch.to_ascii_lowercase() } else { ch };
        }
    }
    let board: Vec<String> =
        grid.iter().map(|row| format!("\"{}\"", row.iter().collect::<String>())).collect();

    // Per-play rows (in play/turn order). Geometry, premium counts and score come
    // from the profile; the word string and blank positions from the fill.
    let turns: Vec<String> = prof
        .plays
        .iter()
        .enumerate()
        .map(|(ti, pp)| {
            let word = &best.words[ti];
            let blanks: Vec<String> = best.blanks[ti].iter().map(|b| b.to_string()).collect();
            let overlaps: Vec<String> =
                pp.overlaps.iter().map(|(i, ct)| format!("[{i},{ct}]")).collect();
            format!(
                "{{\"id\":{},\"word\":\"{}\",\"dir\":\"{}\",\"row\":{},\"col\":{},\"len\":{},\
                 \"new_tiles\":{},\"score\":{},\"blanks\":[{}],\"overlaps\":[{}],\
                 \"tw\":{},\"dw\":{},\"tl\":{},\"dl\":{}}}",
                pp.id,
                word,
                pp.direction,
                pp.row,
                pp.col,
                pp.length,
                pp.new_tiles,
                pp.score.expect("realised profile stamps every play score"),
                blanks.join(","),
                overlaps.join(","),
                pp.premiums.tw,
                pp.premiums.dw,
                pp.premiums.tl,
                pp.premiums.dl,
            )
        })
        .collect();

    let json = format!(
        "{{\"seed_index\":{idx},\"n\":{n},\"m\":{},\"feasibility_score\":{feas},\
         \"optimized_score\":{},\"upper_bound\":{ub},\"cyclomatic\":{},\"cap\":{cap},\
         \"board\":[{}],\"turns\":[{}]}}",
        p.m,
        best.score,
        prof.features.cyclomatic,
        board.join(","),
        turns.join(",")
    );
    match std::fs::write(out, json) {
        Ok(()) => println!(
            "wrote report to {out}  (feasibility {feas} -> optimized {}, upper_bound {ub})",
            best.score
        ),
        Err(e) => eprintln!("could not write {out}: {e}"),
    }
}

#[allow(clippy::too_many_arguments)]
fn run_sampler(
    p: &Params,
    n_samples: usize,
    seed: u64,
    max_attempts: u64,
    bias: Bias,
    family: Family,
    emit: bool,
    realise: bool,
    dict: &str,
    dataset: Option<String>,
    max_steps: usize,
    calibrate: bool,
    cap: usize,
    resolve_budget_hit: bool,
    clingo_realise: bool,
    batch: usize,
    best_score: bool,
    only: Option<usize>,
    report_json: Option<String>,
    witness_in: Option<String>,
    pinwheel: bool,
    frames: Option<bool>,
) {
    let prem = Premiums::for_board(p.n);
    // Both the pinwheel seed and the frames search are Crossing-family supports;
    // both rank candidates by upper_bound so `--only i` drills the i-th best.
    let ranked_mode = pinwheel || frames.is_some();
    let family = if ranked_mode { Family::Crossing } else { family };
    let pinwheel = ranked_mode;
    let bias_name = match bias {
        Bias::Uniform => "uniform",
        Bias::Sparse => "sparse",
        Bias::Dense => "dense",
    };
    // Tree and Crossing convert to a dictionary topology; Geometric does not.
    let converts = family != Family::Geometric;
    println!(
        "sampling up to {} full supports  (N={} K={} m={}, seed={}, bias={}, mode={})",
        n_samples,
        p.n,
        p.k,
        p.m,
        seed,
        bias_name,
        match family {
            Family::Tree => "clean-tree",
            Family::Crossing => "crossing",
            Family::Geometric => "any",
        }
    );
    let start = std::time::Instant::now();
    let report = if let Some(chirality) = frames {
        let segs = scrabble_support::pinwheel::frame_segments(chirality);
        scrabble_support::sample::sample_frames(p, &segs, n_samples, seed, max_attempts)
    } else if pinwheel {
        scrabble_support::sample::sample_pinwheel(p, n_samples, seed, max_attempts, bias)
    } else {
        sample(p, n_samples, seed, max_attempts, bias, family)
    };
    let elapsed = start.elapsed();

    println!(
        "found {} distinct full supports in {} attempts (deepest reached: {}/{}), {:.3?}",
        report.supports.len(),
        report.attempts,
        report.deepest,
        p.m,
        elapsed
    );
    if report.supports.is_empty() {
        return;
    }

    // Geometric supports don't convert to a topology, so the topology-aware
    // features and the analytic ceiling don't apply — just list a few.
    if !converts {
        for pl in report.supports.iter().take(5) {
            print!("\n{}", render(p, &prem, &pl.support));
        }
        return;
    }

    // Rank by the analytic, solver-independent score ceiling (ADR-0005). Each
    // convertible support carries its topology, features, and upper bound.
    let mut scored: Vec<(u32, Features, &scrabble_support::sample::Played)> = report
        .supports
        .iter()
        .map(|pl| {
            let topo = Topology::from_played(p, pl);
            let prof = Profile::of(&prem, &topo);
            (prof.upper_bound, prof.features, pl)
        })
        .collect();
    scored.sort_by_key(|x| std::cmp::Reverse(x.0));

    // Pinwheel: confirm every candidate covers all 8 TW (the invariant the seed
    // guarantees), and rank candidates by upper_bound so `--only i` drills the
    // i-th *best* candidate rather than the raw (canonical-bits) sample order.
    let ranked: Vec<scrabble_support::sample::Played> =
        scored.iter().map(|(_, _, pl)| (*pl).clone()).collect();
    if pinwheel {
        let all8 = scored.iter().all(|(_, f, _)| f.tw == 8);
        let min_tw = scored.iter().map(|(_, f, _)| f.tw).min().unwrap_or(0);
        println!(
            "pinwheel: {} candidates, all-8-TW={} (min TW={}); ub range {}..{}",
            scored.len(),
            all8,
            min_tw,
            scored.last().map_or(0, |x| x.0),
            scored.first().map_or(0, |x| x.0),
        );
    }

    // Full-sample feature spread: is the generator covering a wide range, or
    // clustering on one kind of shape?
    if scored.len() >= 10 {
        let summary = |label: &str, vals: &[f64]| {
            let mut v = vals.to_vec();
            v.sort_by(|a, b| a.partial_cmp(b).unwrap());
            let mean = v.iter().sum::<f64>() / v.len() as f64;
            println!(
                "  {:11} min={:6.1}  median={:6.1}  mean={:6.1}  max={:6.1}",
                label,
                v[0],
                v[v.len() / 2],
                mean,
                v[v.len() - 1]
            );
        };
        println!("\nfeature spread over {} supports:", scored.len());
        summary("upper_bnd", &scored.iter().map(|(ub, _, _)| *ub as f64).collect::<Vec<_>>());
        summary("TW hits", &scored.iter().map(|(_, f, _)| f.tw as f64).collect::<Vec<_>>());
        summary("DW hits", &scored.iter().map(|(_, f, _)| f.dw as f64).collect::<Vec<_>>());
        summary("cyclomatic", &scored.iter().map(|(_, f, _)| f.cyclomatic as f64).collect::<Vec<_>>());
        summary("longest", &scored.iter().map(|(_, f, _)| f.longest_word as f64).collect::<Vec<_>>());
        summary("len_sum", &scored.iter().map(|(_, f, _)| f.word_len_sum as f64).collect::<Vec<_>>());
    }

    for (rank, (ub, f, pl)) in scored.iter().take(5).enumerate() {
        println!(
            "\n#{} upper_bound={}  TW={} DW={} TL={} DL={}  stacks={} reuse={} cyc={}  words={} len_sum={} longest={}",
            rank + 1,
            ub,
            f.tw,
            f.dw,
            f.tl,
            f.dl,
            f.stacked_words,
            f.total_reuse,
            f.cyclomatic,
            f.word_count,
            f.word_len_sum,
            f.longest_word
        );
        print!("{}", render(p, &prem, &pl.support));
    }

    if emit {
        emit_files(p, &prem, &scored);
    }

    if let Some(path) = dataset {
        use scrabble_support::harness::{dataset_json, record_for};
        use scrabble_support::words::WordList;
        // The crossing family has variable word lengths (K .. N); load them all.
        let lengths: Vec<usize> = (p.k..=p.n).collect();
        let words = match WordList::load(dict, &lengths) {
            Ok(w) => w,
            Err(e) => {
                eprintln!("could not load dictionary {dict}: {e}");
                return;
            }
        };
        println!(
            "\nbuilding dataset over {} supports (max_steps={}, cap={}, best_score={}) ...",
            report.supports.len(),
            max_steps,
            cap,
            best_score
        );
        let start = std::time::Instant::now();
        let records: Vec<_> = report
            .supports
            .iter()
            .enumerate()
            .filter(|(i, _)| only.is_none_or(|o| *i == o))
            .map(|(i, pl)| record_for(seed, i, p, &prem, pl, &words, max_steps, cap, best_score))
            .collect();
        let count = |label: &str| records.iter().filter(|r| r.label == label).count();
        match std::fs::write(&path, dataset_json(&records)) {
            Ok(()) => println!(
                "wrote {} records to {} ({:.2?}) — {} realized, {} exhausted, {} budget-hit",
                records.len(),
                path,
                start.elapsed(),
                count("Realized"),
                count("Exhausted"),
                count("BudgetHit"),
            ),
            Err(e) => eprintln!("could not write {path}: {e}"),
        }
    }

    if let (Some(rp), Some(idx)) = (report_json.as_ref(), only) {
        // Pinwheel drills the ub-ranked list; the default path keeps the raw
        // sample order (so existing `--only` reproductions are unchanged).
        let supports = if pinwheel { &ranked } else { &report.supports };
        report_one(p, &prem, supports, idx, dict, max_steps, cap, rp, witness_in.as_deref());
    }

    if calibrate {
        run_calibration(p, &scored, dict, max_steps, cap, resolve_budget_hit);
    }

    if realise {
        realise_top(p, scored.first().map(|(_, _, pl)| *pl), dict, clingo_realise, batch, cap);
    }
}

/// Calibrate the greedy oracle's bias (ADR-0005 Decision 3) over the sampled
/// supports: for each, run greedy then the exact clingo oracle (uncapped
/// feasibility for the false-UNSAT check, capped `#maximize` for the optimum),
/// and report greedy's false-UNSAT rate and its score gap-to-optimal — the two
/// numbers that say how solver-tuned the dataset's signal is.
fn run_calibration(
    p: &Params,
    scored: &[(u32, Features, &scrabble_support::sample::Played)],
    dict: &str,
    max_steps: usize,
    cap: usize,
    resolve_budget_hit: bool,
) {
    use scrabble_support::calibrate::{calibrate_one, CalOpts, Exact, Greedy, Report};
    use scrabble_support::words::WordList;

    let lengths: Vec<usize> = (p.k..=p.n).collect();
    let words = match WordList::load(dict, &lengths) {
        Ok(w) => w,
        Err(e) => {
            eprintln!("could not load dictionary {dict}: {e}");
            return;
        }
    };
    let prem = Premiums::for_board(p.n);
    let opts = CalOpts { max_steps, cap, resolve_budget_hit };
    println!(
        "\ncalibrating greedy vs exact clingo over {} supports (max_steps={}, cap={}{}) ...",
        scored.len(),
        max_steps,
        cap,
        if resolve_budget_hit { ", resolving budget-hits" } else { "" },
    );

    let mut comparisons = Vec::with_capacity(scored.len());
    for (i, (_, _, pl)) in scored.iter().enumerate() {
        let topo = Topology::from_played(p, pl);
        let pools: Vec<Vec<String>> =
            topo.turns.iter().map(|t| words.of_len(t.word.length).to_vec()).collect();
        let t0 = std::time::Instant::now();
        let c = calibrate_one(&topo, &prem, &pools, &opts);
        let (gtag, gsc) = match c.greedy {
            Greedy::Realized(s) => ("Realized", Some(s)),
            Greedy::Exhausted => ("Exhausted", None),
            Greedy::BudgetHit => ("BudgetHit", None),
        };
        let etag = match c.exact {
            Exact::Feasible { optimum: Some(o) } => format!("optimum={o}"),
            Exact::Feasible { optimum: None } => "feasible".to_string(),
            Exact::Infeasible => "infeasible".to_string(),
            Exact::Skipped => "skipped".to_string(),
        };
        let gap = c.score_gap().map_or(String::new(), |g| format!("  gap={g}"));
        let flag = if c.false_unsat() { "  ⚠ FALSE-UNSAT" } else { "" };
        println!(
            "  #{i:<3} greedy={gtag}{} exact={etag}{gap}{flag}  ({:.2?})",
            gsc.map_or(String::new(), |s| format!("({s})")),
            t0.elapsed(),
        );
        comparisons.push(c);
    }

    let report = Report { comparisons };
    let exhausted = report.comparisons.iter().filter(|c| matches!(c.greedy, Greedy::Exhausted)).count();
    let realized = report.comparisons.iter().filter(|c| matches!(c.greedy, Greedy::Realized(_))).count();
    let budget = report.comparisons.iter().filter(|c| matches!(c.greedy, Greedy::BudgetHit)).count();
    let gaps = report.score_gaps();
    let neg = gaps.iter().filter(|&&g| g < 0).count();

    println!("\n=== calibration report ===");
    println!("greedy: {realized} realized, {exhausted} exhausted, {budget} budget-hit");
    match report.false_unsat_rate() {
        Some(r) => println!(
            "false-UNSAT rate: {:.1}% ({} of resolved exhausted cases were actually feasible)",
            r * 100.0,
            report.comparisons.iter().filter(|c| c.false_unsat()).count(),
        ),
        None => println!("false-UNSAT rate: n/a (no exhausted case resolved by the exact oracle)"),
    }
    if gaps.is_empty() {
        println!("score gap-to-optimal: n/a (no realized instance with a solved optimum)");
    } else {
        let mut sorted = gaps.clone();
        sorted.sort_unstable();
        let median = sorted[sorted.len() / 2];
        println!(
            "score gap-to-optimal over {} fills: mean={:.1} median={} min={} max={}{}",
            gaps.len(),
            report.mean_gap().unwrap(),
            median,
            sorted[0],
            sorted[sorted.len() - 1],
            if neg > 0 {
                format!("  ({neg} negative — BUG: ceiling should bound greedy's true score)")
            } else {
                String::new()
            },
        );
    }
}

/// Realise the top-ranked clean support into actual CSW21 words with a real
/// score, using the bag-tracking greedy filler, and print the game. With
/// `clingo`, use the incremental CP realiser (`solve::realise`, feasibility mode,
/// batches of `batch`) instead — the path for the bag-saturated high-m regime
/// where greedy's DFS censors (see research/0006).
fn realise_top(
    p: &Params,
    top: Option<&scrabble_support::sample::Played>,
    dict: &str,
    clingo: bool,
    batch: usize,
    pool_cap: usize,
) {
    use scrabble_support::solve::{realise, realise_greedy};
    use scrabble_support::topology::Topology;
    use scrabble_support::words::WordList;

    let Some(pl) = top else {
        return;
    };
    let topo = Topology::from_played(p, pl);
    // The crossing family has word lengths K..=N — load them all (the old K,K+1
    // load was for the tree family and silently empties higher-length pools).
    let lengths: Vec<usize> = (p.k..=p.n).collect();
    let words = match WordList::load(dict, &lengths) {
        Ok(w) => w,
        Err(e) => {
            eprintln!("could not load dictionary {dict}: {e}");
            return;
        }
    };
    let prem = Premiums::for_board(p.n);
    let pools: Vec<Vec<String>> = topo
        .turns
        .iter()
        .map(|t| words.of_len(t.word.length).to_vec())
        .collect();

    if clingo {
        println!(
            "\nrealising top support with incremental clingo (batch={batch}, pool_cap={pool_cap}) against {dict} ..."
        );
        let t0 = std::time::Instant::now();
        // Feasibility mode (optimize=false), generous retry budget. pool_cap=0 is
        // uncapped (grounds the full ~34k-word pools); a cap shrinks the ground
        // program at the risk of dropping the only feasible word.
        let fill = realise(&topo, &prem, &pools, batch, pool_cap, 1_000_000, false);
        match fill {
            Some(f) => {
                println!("found a valid fill — score {} ({:.2?})", f.score, t0.elapsed());
                for (i, w) in f.words.iter().enumerate() {
                    let tag = if f.blanks[i].is_empty() {
                        String::new()
                    } else {
                        format!("  (blanks at {:?})", f.blanks[i])
                    };
                    println!("  turn {:2}: {}{}", i + 1, w, tag);
                }
            }
            None => println!("NO FILL within retry budget ({:.2?})", t0.elapsed()),
        }
        return;
    }

    println!("\nrealising top support against {dict} ...");
    let r = realise_greedy(&topo, &prem, &pools, 1_000_000);
    let e = &r.effort;
    use scrabble_support::solve::Outcome;
    match &r.outcome {
        Outcome::Realized(f) => {
            println!(
                "found a valid fill — score {} ({:.2?}, {} steps, {} backtracks)",
                f.score,
                std::time::Duration::from_nanos(e.wall_ns as u64),
                e.steps,
                e.backtracks
            );
            for (i, w) in f.words.iter().enumerate() {
                let b = &f.blanks[i];
                let tag = if b.is_empty() {
                    String::new()
                } else {
                    format!("  (blanks at {:?})", b)
                };
                println!("  turn {:2}: {}{}", i + 1, w, tag);
            }
        }
        Outcome::Exhausted => println!(
            "UNREALIZABLE: complete search found no CSW21 fill ({} steps, {} backtracks, deepest dead-end turn {})",
            e.steps, e.backtracks, e.deepest_dead_end
        ),
        Outcome::BudgetHit => println!(
            "UNKNOWN (censored): hit the step budget before finishing ({} steps, {} backtracks)",
            e.steps, e.backtracks
        ),
    }
}

/// Write the top-ranked supports to ./build/ as play-order maps. Each occupied
/// cell shows the play (A..N) that placed it — one valid build order.
fn emit_files(
    p: &Params,
    prem: &scrabble_support::premium::Premiums,
    scored: &[(u32, Features, &scrabble_support::sample::Played)],
) {
    let dir = std::path::Path::new("build/supports");
    if let Err(e) = std::fs::create_dir_all(dir) {
        eprintln!("could not create {}: {e}", dir.display());
        return;
    }
    let count = scored.len().min(20);
    for (i, (ub, f, pl)) in scored.iter().take(count).enumerate() {
        let mut s = String::new();
        s.push_str(&format!(
            "# support {:02}  upper_bound={}\n# TW={} DW={} TL={} DL={}  stacks={} reuse={} cyc={}  words={} len_sum={} longest={}\n",
            i + 1,
            ub,
            f.tw,
            f.dw,
            f.tl,
            f.dl,
            f.stacked_words,
            f.total_reuse,
            f.cyclomatic,
            f.word_count,
            f.word_len_sum,
            f.longest_word
        ));
        s.push_str("# play order (A = opener, then B, C, ... through the last play):\n\n");
        s.push_str(&render_order(p, &pl.blocks));
        s.push_str("\n# premium overlay (# occupied; W/w = TW/DW, L/l = TL/DL on empties):\n\n");
        s.push_str(&render(p, prem, &pl.support));
        let path = dir.join(format!("support_{:02}.txt", i + 1));
        if let Err(e) = std::fs::write(&path, s) {
            eprintln!("could not write {}: {e}", path.display());
        }
        // Also emit the filler-ready topology JSON (all scored supports convert).
        let topo = Topology::from_played(p, pl);
        let jpath = dir.join(format!("support_{:02}.json", i + 1));
        if let Err(e) = std::fs::write(&jpath, topo.to_json()) {
            eprintln!("could not write {}: {e}", jpath.display());
        }
    }
    println!("\nwrote {count} play-order maps to {}/", dir.display());
}
