//! Throwaway: how does single-shot solve scale on a real 14-turn clean topology
//! with full CSW21 pools? Measures grounding+solve wall-clock to decide whether
//! the incremental loop is actually needed.
use scrabble_support::params::Params;
use scrabble_support::premium::Premiums;
use scrabble_support::sample::{sample, Bias, Family};
use scrabble_support::solve::realise_greedy;
use scrabble_support::topology::Topology;
use scrabble_support::words::WordList;

fn main() {
    let p = Params::new(15, 7, 14);
    let report = sample(&p, 1, 7, 500, Bias::Sparse, Family::Tree);
    let played = report.supports.first().expect("a clean support");
    let mut topo = Topology::from_played(&p, played);
    let prefix: usize = std::env::var("PREFIX").ok().and_then(|s| s.parse().ok()).unwrap_or(topo.turns.len());
    topo.turns.truncate(prefix);
    println!("topology: {} turns (prefix {})", topo.turns.len(), prefix);

    let words = WordList::load("/Users/mtirard/Developer/scrabble/CSW21.txt", &[7, 8]).unwrap();
    let prem = Premiums::standard();
    let pools: Vec<Vec<String>> = topo
        .turns
        .iter()
        .map(|t| words.of_len(t.word.length).to_vec())
        .collect();
    for (i, pl) in pools.iter().enumerate() {
        println!("  turn {} len {} pool {}", i + 1, topo.turns[i].word.length, pl.len());
    }

    let start = std::time::Instant::now();
    let r = realise_greedy(&topo, &prem, &pools, 2_000_000);
    println!(
        "greedy bag-balanced realise: {:.2?} ({} steps, {} backtracks)",
        start.elapsed(),
        r.effort.steps,
        r.effort.backtracks
    );
    use scrabble_support::solve::Outcome;
    match &r.outcome {
        Outcome::Realized(f) => {
            println!("score {}", f.score);
            for (i, w) in f.words.iter().enumerate() {
                let b = &f.blanks[i];
                println!("  turn {:2}: {}{}", i + 1, w, if b.is_empty() { String::new() } else { format!("  blanks@{:?}", b) });
            }
            verify(&topo, f);
        }
        Outcome::Exhausted => println!("UNREALIZABLE (complete search, no valid fill exists)"),
        Outcome::BudgetHit => println!("UNKNOWN (censored: hit the step budget)"),
    }
}

/// Independent sanity check (shares no code with the solver): every crossing's
/// two letters agree, and the new tiles minus blanks are within the bag.
fn verify(topo: &Topology, f: &scrabble_support::solve::Fill) {
    use scrabble_support::words::{li, BAG};
    for t in &topo.turns {
        for o in &t.word.overlaps {
            let a = f.words[t.id - 1].as_bytes()[o.index - 1];
            let b = f.words[o.cross_turn - 1].as_bytes()[o.cross_index - 1];
            assert_eq!(a, b, "crossing disagree turn {} vs {}", t.id, o.cross_turn);
        }
    }
    let mut used = [0i32; 26];
    let mut n_blanks = 0;
    for (i, t) in topo.turns.iter().enumerate() {
        let bytes = f.words[i].as_bytes();
        for p in 0..bytes.len() {
            if t.word.overlaps.iter().any(|o| o.index - 1 == p) {
                continue; // reused tile, not from bag
            }
            if f.blanks[i].contains(&p) {
                n_blanks += 1;
            } else {
                used[li(bytes[p])] += 1;
            }
        }
    }
    for l in 0..26 {
        assert!(used[l] <= BAG[l] as i32, "letter {} over bag", (b'A' + l as u8) as char);
    }
    assert!(n_blanks <= 2, "too many blanks");
    println!("verified: crossings agree, {} blanks, all letters within bag ✓", n_blanks);
}
