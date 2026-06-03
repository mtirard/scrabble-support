(* Realizability frontier + a dictionary-free realizability predictor
   (docs/research/0006).

   At fixed K=7 a perfect m-game consumes 7m of the 100-tile bag; as m -> 14 the
   bag saturates (98 tiles) and the greedy DFS realiser censors. This script
   measures (1) the realization RATE vs m, and (2) which cheap geometric features
   separate the supports greedy realises from the ones it budget-hits — the seed
   for a realizability predictor / search heuristic.

   Regenerate (greedy-only, no clingo — best_score omitted). NB: these are the
   *tree-order* baseline rates; fail-first is the default realiser since 0007, so
   set REALISE_ORDER=tree to reproduce them (without it you get the higher 0007
   fail-first rates):
     for m in 12 13 14; do
       REALISE_ORDER=tree supports 15 7 $m --crossing --sparse --samples 24 --seed $((m*7+3)) \
         --max-attempts 500000 --dataset build/realizability/rate_m${m}.json \
         --max-steps 300000
     done
   Run: wolframscript -file docs/research/realizability.wl *)

dir = "/Users/mtirard/Developer/scrabble-support/build/realizability";
recs = Flatten[Import[#, "RawJSON"] & /@ FileNames["rate_m*.json", dir]];
ms = #["params"]["m"] & /@ recs;

(* --- (1) realization rate by m --- *)
Print["realization rate by m (greedy, max_steps=300000):"];
Do[Module[{g = Select[recs, #["params"]["m"] == mm &], r, b, e},
   r = Count[g, _?(#["label"] == "Realized" &)];
   b = Count[g, _?(#["label"] == "BudgetHit" &)];
   e = Count[g, _?(#["label"] == "Exhausted" &)];
   Print["  m=", mm, "  realized ", r, "/", Length[g],
     "  (", Round[100. r/Length[g], 0.1], "%)   budget-hit ", b, "   exhausted ", e]],
  {mm, Union[ms]}];
Print["NB: 0 exhausted everywhere — greedy never *proved* infeasibility, so the ",
  "censored supports' true feasibility is unknown (BudgetHit != infeasible)."];

(* --- (2) which cheap features separate Realized from BudgetHit, within m --- *)
fk = Keys[First[recs]["features"]];
y = If[#["label"] == "Realized", 1., 0.] & /@ recs;
(* standardise each feature within its m group to remove the m confound *)
zwithin[v_] := Module[{lk},
  lk = Association[(#[[1, 1]] -> {Mean[#[[All, 2]]], StandardDeviation[#[[All, 2]]]}) & /@
      GatherBy[Transpose[{ms, v}], First]];
  MapThread[Function[{mm, x}, With[{s = lk[mm]}, If[s[[2]] == 0, 0., (x - s[[1]])/s[[2]]]]], {ms, v}]];
val[k_] := N[#["features"][k] & /@ recs];
rank = SortBy[Table[{k, Quiet@Correlation[zwithin[val[k]], y]}, {k, fk}], -Abs[#[[2]]] &];
Print["\nwithin-m point-biserial corr with realize=1 (negative = harder to realise):"];
Do[Print["  ", StringPadRight[r[[1]], 22], Round[r[[2]], 0.01]], {r, Take[Select[rank, NumberQ[#[[2]]] &], 8]}];
