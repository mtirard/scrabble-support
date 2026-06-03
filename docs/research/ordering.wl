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
   For the section (2) mode comparison (research/0008), also regenerate the
   forward-checking probes (slower, ~6x; REALISE_ORDER=dyn min-domain, =fc static):
     for m in 12 13 14; do s=$((m*7+3)); for mode in dyn fc; do
       REALISE_ORDER=$([ $mode = dyn ] && echo dynamic || echo fc) \
         supports 15 7 $m --crossing --sparse --samples 24 --seed $s \
         --max-attempts 500000 --max-steps 300000 \
         --dataset build/realizability/rate_${mode}_m${m}.json
     done; done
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

(* --- (2) all four ordering modes, pooled rate + backtracks on co-realized
   supports (research/0008). Needs the rate_{dynamic,fc}_m*.json sets too. --- *)
modes = {"tree", "ff", "dyn", "fc", "restart"};
have[tag_] := AllTrue[ms, FileExistsQ[FileNameJoin[{dir, "rate_" <> tag <> "_m" <> ToString[#] <> ".json"}]] &];
If[AllTrue[modes, have],
 Print["\nmode comparison (pooled m=12-14, ", 24 Length[ms], " supports):"];
 Print["  mode        realized   vs fail-first (gained/regressed)"];
 ff = Join @@ (load["ff", #] & /@ ms);
 Do[Module[{rs = Join @@ (load[tag, #] & /@ ms), tot2, g, r},
    tot2 = Count[rs, _?real];
    g = Count[Range[Length[rs]], i_ /; (! real[ff[[i]]] && real[rs[[i]]])];
    r = Count[Range[Length[rs]], i_ /; (real[ff[[i]]] && ! real[rs[[i]]])];
    Print["  ", StringPadRight[tag, 10], "  ", tot2, "/", Length[rs],
      If[tag == "ff", "", "      +" <> ToString[g] <> " / -" <> ToString[r]]]],
   {tag, modes}];
 Print["\nfindings: min-domain (dynamic) regresses fail-first; forward-checking on ",
   "the fail-first order (fc) gains a single support at ~6x per-step cost. Cheap ",
   "search-ordering caps at static fail-first (research/0008)."],
 Print["\n(mode comparison skipped — generate rate_{dyn,fc}_m*.json; see header)"]];

(* --- (3) randomized restarts on the *value* ordering (research/0009). Fail-first
   fixes the variable order; within it each turn tries candidates in a Gumbel-
   perturbed hardest-first order, re-seeded per restart until the step budget is
   spent. Generate (temp/cap are the knobs):
     for m in 12 13 14; do s=$((m*7+3));
       REALISE_ORDER=restart REALISE_SEED=1 REALISE_RESTART_T=6 REALISE_RESTART_CAP=50000 \
         supports 15 7 $m --crossing --sparse --samples 24 --seed $s \
         --max-attempts 500000 --max-steps 300000 \
         --dataset build/realizability/rate_restart_m${m}.json
     done
   Index-aligned to rate_ff_m*.json (same sampler seed). --- *)
restartHave = AllTrue[ms, FileExistsQ[FileNameJoin[{dir, "rate_restart_m" <> ToString[#] <> ".json"}]] &];
If[restartHave,
 Print["\nrandomized restarts vs fail-first (research/0009):"];
 Print["  m   fail-first   restart    gained  regressed"];
 rtot = <|"ff" -> 0, "re" -> 0, "g" -> 0, "r" -> 0, "n" -> 0|>;
 Do[Module[{f = load["ff", m], re = load["restart", m], fr, rr, g, rg},
    fr = Count[f, _?real]; rr = Count[re, _?real];
    g = Count[Range[Length[f]], i_ /; (! real[f[[i]]] && real[re[[i]]])];
    rg = Count[Range[Length[f]], i_ /; (real[f[[i]]] && ! real[re[[i]]])];
    rtot["ff"] += fr; rtot["re"] += rr; rtot["g"] += g; rtot["r"] += rg; rtot["n"] += Length[f];
    Print["  ", m, "   ", fr, "/", Length[f], "        ", rr, "/", Length[re],
      "       +", g, "      -", rg]],
   {m, ms}];
 Print["  ----------------------------------------------"];
 Print["  all  ", rtot["ff"], "/", rtot["n"], "       ", rtot["re"], "/", rtot["n"],
   "      +", rtot["g"], "      -", rtot["r"],
   "   (", Round[100. rtot["ff"]/rtot["n"], 0.1], "% -> ",
   Round[100. rtot["re"]/rtot["n"], 0.1], "%)"];
 (* Where restart realises, how many re-seeds did it take? restarts=0 means the
    first DFS already solved it (no diversity needed); >0 are the genuine rescues. *)
 allre = Join @@ (load["restart", #] & /@ ms);
 reReal = Select[allre, real];
 rcounts = #["effort"]["restarts"] & /@ reReal;
 Print["\nrestart-count over the ", Length[reReal], " restart-realised supports: ",
   "0 re-seeds: ", Count[rcounts, 0], " | >=1 re-seed: ", Count[rcounts, _?Positive],
   " (max ", Max[Append[rcounts, 0]], ")"];
 (* The supports restart rescues that fail-first censors are the headline: each is a
    feasibility witness (a real CSW21 fill) on the m>=12 frontier the wall hid. *)
 ffAll = Join @@ (load["ff", #] & /@ ms);
 rescued = Count[Range[Length[allre]], i_ /; (! real[ffAll[[i]]] && real[allre[[i]]])];
 Print["new feasibility witnesses (restart realises, fail-first censors): ", rescued],
 Print["\n(restart comparison skipped — generate rate_restart_m*.json; see header)"]];
