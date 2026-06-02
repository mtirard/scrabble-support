//! Throwaway: does clingo-rs ground+solve against the system libclingo 5.8?
use clingo::*;

fn main() {
    let mut ctl = control(vec![]).expect("control");
    ctl.add("base", &[], "a. b :- a. c :- b.").expect("add");
    let part = Part::new("base", vec![]).expect("part");
    ctl.ground(&[part]).expect("ground");
    let mut handle = ctl.solve(SolveMode::YIELD, &[]).expect("solve");
    let mut n = 0;
    loop {
        handle.resume().expect("resume");
        match handle.model() {
            Ok(Some(model)) => {
                let atoms = model.symbols(ShowType::SHOWN).expect("symbols");
                let s: Vec<String> = atoms.iter().map(|a| a.to_string()).collect();
                println!("model {}: {{{}}}", n, s.join(", "));
                n += 1;
            }
            Ok(None) => break,
            Err(e) => panic!("model err: {e}"),
        }
    }
    let _ctl = handle.close().expect("close returns control for multi-shot");
    println!("OK: {} model(s)", n);
}
