//! CLI driver: enumerate canonical supports and report per-ply frontier growth.
//!
//! Usage: supports [N K m] [--max-depth D] [--witness]
//!   defaults to the toy board (7 3 6).
//! The frontier growth ratio is the feasibility signal for the target board.

use scrabble_support::engine_a::enumerate;
use scrabble_support::params::Params;
use scrabble_support::premium::Premiums;
use scrabble_support::render::{render, render_order};
use scrabble_support::sample::{sample, Bias};
use scrabble_support::score::features;
use scrabble_support::witness::is_reachable;

fn flag_val<'a>(args: &'a [String], name: &str) -> Option<&'a String> {
    args.iter()
        .position(|a| a == name)
        .and_then(|i| args.get(i + 1))
}

fn main() {
    let args: Vec<String> = std::env::args().skip(1).collect();

    // Flags that take a following value.
    const VALUE_FLAGS: &[&str] = &["--max-depth", "--samples", "--seed", "--max-attempts"];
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
        run_sampler(&p, n_samples, seed, max_attempts, bias, emit);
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

fn run_sampler(p: &Params, n_samples: usize, seed: u64, max_attempts: u64, bias: Bias, emit: bool) {
    let prem = Premiums::for_board(p.n);
    let bias_name = match bias {
        Bias::Uniform => "uniform",
        Bias::Sparse => "sparse",
        Bias::Dense => "dense",
    };
    println!(
        "sampling up to {} full supports  (N={} K={} m={}, seed={}, bias={})",
        n_samples, p.n, p.k, p.m, seed, bias_name
    );
    let start = std::time::Instant::now();
    let report = sample(p, n_samples, seed, max_attempts, bias);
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

    // Rank by the tunable structural score; show the best few.
    let mut scored: Vec<_> = report
        .supports
        .iter()
        .map(|pl| (features(p, &prem, &pl.support), pl))
        .collect();
    scored.sort_by(|a, b| b.0.weighted().partial_cmp(&a.0.weighted()).unwrap());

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
        summary("score", &scored.iter().map(|(f, _)| f.weighted()).collect::<Vec<_>>());
        summary("TW hits", &scored.iter().map(|(f, _)| f.tw as f64).collect::<Vec<_>>());
        summary("DW hits", &scored.iter().map(|(f, _)| f.dw as f64).collect::<Vec<_>>());
        summary("longest", &scored.iter().map(|(f, _)| f.longest_word as f64).collect::<Vec<_>>());
        summary("len_sum", &scored.iter().map(|(f, _)| f.word_len_sum as f64).collect::<Vec<_>>());
    }

    for (rank, (f, pl)) in scored.iter().take(5).enumerate() {
        println!(
            "\n#{} score={:.1}  TW={} DW={} TL={} DL={}  words={} len_sum={} longest={}",
            rank + 1,
            f.weighted(),
            f.tw,
            f.dw,
            f.tl,
            f.dl,
            f.word_count,
            f.word_len_sum,
            f.longest_word
        );
        print!("{}", render(p, &prem, &pl.support));
    }

    if emit {
        emit_files(p, &prem, &scored);
    }
}

/// Write the top-ranked supports to ./build/ as play-order maps. Each occupied
/// cell shows the play (A..N) that placed it — one valid build order.
fn emit_files(
    p: &Params,
    prem: &scrabble_support::premium::Premiums,
    scored: &[(scrabble_support::score::Features, &scrabble_support::sample::Played)],
) {
    let dir = std::path::Path::new("build/supports");
    if let Err(e) = std::fs::create_dir_all(dir) {
        eprintln!("could not create {}: {e}", dir.display());
        return;
    }
    let count = scored.len().min(20);
    for (i, (f, pl)) in scored.iter().take(count).enumerate() {
        let mut s = String::new();
        s.push_str(&format!(
            "# support {:02}  score={:.1}\n# TW={} DW={} TL={} DL={}  words={} len_sum={} longest={}\n",
            i + 1,
            f.weighted(),
            f.tw,
            f.dw,
            f.tl,
            f.dl,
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
    }
    println!("\nwrote {count} play-order maps to {}/", dir.display());
}
