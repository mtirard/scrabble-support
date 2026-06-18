//! Sweep the on-disk support witnesses for the highest-scoring **perfect drawn
//! game** (ADR-0010). For each witness JSON it reconstructs the support, scores
//! the recorded order to get the board's total, then runs the alternating-
//! schedule draw search ([`draw::Support::best_draw`]) with an early-stop at the
//! `total/2` ceiling. Prints, per board, whether it is parity-feasible and the
//! best common draw score found.
//!
//! These witnesses are the balanced (pinwheel / clean-crossing-tree) family the
//! ADR-0010 dominance gate steered us to — the ×27/×9 concentration boards are
//! excluded (one play exceeds half the total, so they can never draw).
//!
//! Run: cargo run --release --bin draw_sweep [witness.json ...]
//!   (default: all reports/*.json witnesses)

use scrabble_support::draw::Support;

fn main() {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let files: Vec<String> = if args.is_empty() {
        let mut v: Vec<String> = std::fs::read_dir("reports")
            .expect("reports dir")
            .filter_map(|e| e.ok().map(|e| e.path().to_string_lossy().into_owned()))
            .filter(|p| p.ends_with(".json"))
            .collect();
        v.sort();
        v
    } else {
        args
    };

    println!("{:<34} {:>6} {:>5} {:>8} {:>9} {:>10}", "witness", "total", "even", "common", "tax", "schedules");
    println!("{}", "-".repeat(78));
    let mut best: Option<(String, u32)> = None;
    for f in &files {
        let json = std::fs::read_to_string(f).expect("read witness");
        let s = Support::from_witness_json(&json);
        if s.geoms.len() != 14 || !s.geoms.iter().any(|g| g.len == 7) {
            println!("{:<34} (skipped: {} turns, no 7-cell opener)", short(f), s.geoms.len());
            continue;
        }
        let recorded: Vec<usize> = (0..14).collect();
        let total = s.score_order(&recorded).total;
        let even = total.is_multiple_of(2);
        // EXHAUSTIVE=1 disables the recorded-total/2 early-stop, so a reordering
        // that exceeds the recorded total (premium reattribution is order-dependent)
        // is not missed — turning a lower bound into the exact per-board maximum.
        let stop_at = if std::env::var("EXHAUSTIVE").is_ok() { None } else { Some(total / 2) };
        let mut counts = (0u64, 0u64);
        let best_draw = s.best_draw(u64::MAX, stop_at, Some(&mut counts));
        match best_draw {
            Some(b) => {
                let tax = total - 2 * b.common; // points lost to balance vs the full total
                println!(
                    "{:<34} {:>6} {:>5} {:>8} {:>9} {:>10}",
                    short(f), total, if even { "yes" } else { "no" }, b.common, tax, counts.0
                );
                if best.as_ref().map_or(true, |(_, c)| b.common > *c) {
                    best = Some((short(f), b.common));
                }
            }
            None => println!(
                "{:<34} {:>6} {:>5} {:>8} {:>9} {:>10}",
                short(f), total, if even { "yes" } else { "no" }, "NONE", "-", counts.0
            ),
        }
    }
    if let Some((f, c)) = best {
        println!("\nBEST DRAWABLE: {} at common {}", f, c);
    }
}

fn short(path: &str) -> String {
    path.rsplit('/').next().unwrap_or(path).trim_end_matches(".json").to_string()
}
