(* Most-constrained-variable (fail-first) vs tree/id turn ordering in the greedy
   realiser (docs/research/0007).

   research/0006 found the realiser censors from m=12 as the bag saturates, and
   that the binding constraints are *long words* and *crossing hubs* — not tile
   value, which is what the value (candidate) ordering already chases. This script
   measures whether reordering the *variable* (which turn to branch on) most-
   constrained-first lifts the realization RATE, and whether it is a net win or a
   tradeoff (does it regress supports tree order realised?).

   Supports are aligned BY INDEX: the sampler now emits a process-stable order
   (sample.rs sorts by canonical bits), so rate_tree_m$m.json[[i]] and
   rate_ff_m$m.json[[i]] are the SAME support. (Before that fix, HashMap iteration
   randomised the order and an index-aligned diff was silently meaningless — the
   methodology note in 0007.)

   Regenerate (deterministic order; ~10 min total):
     for m in 12 13 14; do s=$((m*7+3));
       REALISE_ORDER=tree supports 15 7 $m --crossing --sparse --samples 24 \
         --seed $s --max-attempts 500000 --max-steps 300000 \
         --dataset build/realizability/rate_tree_m${m}.json
       supports 15 7 $m --crossing --sparse --samples 24 \
         --seed $s --max-attempts 500000 --max-steps 300000 \
         --dataset build/realizability/rate_ff_m${m}.json   # default = fail-first
     done
   Run: wolframscript -file docs/research/ordering.wl *)

dir = "/Users/mtirard/Developer/scrabble-support/build/realizability";
load[tag_, m_] := Import[FileNameJoin[{dir, "rate_" <> tag <> "_m" <> ToString[m] <> ".json"}], "RawJSON"];
real[r_] := r["label"] == "Realized";
ms = {12, 13, 14};

Print["realization rate by m (24 supports each, max_steps=300000):"];
Print["  m   tree     fail-first   gained  regressed"];
tot = <|"tree" -> 0, "ff" -> 0, "g" -> 0, "r" -> 0, "n" -> 0|>;
Do[Module[{t = load["tree", m], f = load["ff", m], tr, fr, g, rg},
   (* same support set, same index, by construction of the stable sampler *)
   tr = Count[t, _?real]; fr = Count[f, _?real];
   g = Count[Range[Length[t]], i_ /; (! real[t[[i]]] && real[f[[i]]])];
   rg = Count[Range[Length[t]], i_ /; (real[t[[i]]] && ! real[f[[i]]])];
   tot["tree"] += tr; tot["ff"] += fr; tot["g"] += g; tot["r"] += rg; tot["n"] += Length[t];
   Print["  ", m, "   ", tr, "/", Length[t], "    ", fr, "/", Length[f],
     "       +", g, "      -", rg]],
  {m, ms}];
Print["  ----------------------------------------------"];
Print["  all  ", tot["tree"], "/", tot["n"], "    ", tot["ff"], "/", tot["n"],
  "      +", tot["g"], "      -", tot["r"],
  "   (", Round[100. tot["tree"]/tot["n"], 0.1], "% -> ",
  Round[100. tot["ff"]/tot["n"], 0.1], "%)"];
Print["\nfail-first realises ", tot["g"], " supports tree order censors and regresses ",
  tot["r"], " — a net +", tot["g"] - tot["r"], " across ", tot["n"], " supports."];
