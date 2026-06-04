(* Step-2 kill-switch for the data-driven greedy heuristic (docs/research/0014).

   The hybrid realiser's restart churn, harvested by REALISE_TAILLOG, is a stream
   of (committed-prefix residual-bag) -> tail-SAT/UNSAT rows. A learned feasibility
   prior can only help greedy if, WITHIN a single support, the residual bag that
   finally admits a tail completion differs SYSTEMATICALLY from the bags that did
   not. If there is no within-support signal, no value/variable-ordering heuristic
   built on these features can lift the rate -- stop before fitting anything.

   Mechanical note: the hybrid returns on the first SAT, so each realized support
   contributes many UNSAT prefixes + exactly one SAT prefix (its winning draw), and
   budget-hit/exhausted supports contribute UNSAT only. The SAT row is therefore
   always the support's LAST call, so `call` index is a perfect rank-confound with
   the verdict and is excluded. The real test is the residual-bag features.

   Harvest (t=5 tail / t=6 restart, 24 supports, ~62 min):
     rm -f build/realizability/taillog_t6.jsonl
     REALISE_TAILLOG=build/realizability/taillog_t6.jsonl REALISE_ORDER=hybrid \
       REALISE_HYBRID_PREFIX=failfirst REALISE_TAIL_GROUND=1 REALISE_SEED=1 \
       REALISE_TAIL=5 REALISE_RESTART_T=6 REALISE_RESTART_CAP=50000 \
       supports 15 7 14 --crossing --sparse --samples 24 --seed 101 \
       --max-attempts 500000 --max-steps 300000 \
       --dataset build/realizability/rate_taillog_t6.json

   Run: wolframscript -file docs/research/realizability_signal.wl [path.jsonl] *)

path = If[Length[$ScriptCommandLine] >= 2, $ScriptCommandLine[[2]],
   "/Users/mtirard/Developer/scrabble-support/build/realizability/taillog_t6.jsonl"];
rows = ImportString[#, "RawJSON"] & /@
   Select[StringSplit[Import[path, "Text"], "\n"], StringLength[#] > 0 &];
Print["rows: ", Length[rows], "  from ", Length[Union[#["support"] & /@ rows]], " supports"];

(* --- cheap residual-bag features (rem is 1-based A..Z) --- *)
power = {10, 17, 24, 26}; (* J Q X Z *)
vowels = {1, 5, 9, 15, 21}; (* A E I O U *)
ent[v_] := Module[{t = Total[v], p}, If[t == 0, 0., p = N@Select[v/t, # > 0 &]; -Total[p Log[p]]]];
feats[r_] := Module[{rem = r["rem"], t},
   t = Total[rem];
   <|"total" -> N[t],
     "entropy" -> ent[rem],
     "power" -> N[Total[rem[[power]]]],
     "vowels" -> N[Total[rem[[vowels]]]],
     "vowel_frac" -> If[t == 0, 0., N[Total[rem[[vowels]]]/t]],
     "exhausted" -> N[Count[rem, 0]],
     "blanks" -> N[r["blanks"]]|>];
fk = Keys[feats[First[rows]]];

sat = If[#["sat"] === True, 1., 0.] & /@ rows;
supp = #["support"] & /@ rows;

(* --- per-support class balance: which supports can even carry a signal --- *)
bySupp = GatherBy[Transpose[{supp, sat}], First];
classOf[g_] := With[{ys = g[[All, 2]]},
   Which[Total[ys] == 0, "all-UNSAT", Total[ys] == Length[ys], "all-SAT", True, "mixed"]];
Print["\nper-support class balance (only 'mixed' carry within-support signal):"];
Print["  mixed=", Count[bySupp, _?(classOf[#] == "mixed" &)],
  "  all-UNSAT=", Count[bySupp, _?(classOf[#] == "all-UNSAT" &)],
  "  all-SAT=", Count[bySupp, _?(classOf[#] == "all-SAT" &)],
  "   (of ", Length[bySupp], " supports)"];

fvals = Association[Table[k -> ((feats[#][k]) & /@ rows), {k, fk}]];
mixed = Select[bySupp, classOf[#] == "mixed" &][[All, 1, 1]]; (* support ids *)

(* NB: a pooled within-support point-biserial correlation is the WRONG estimator
   here -- the hybrid returns on the first SAT, so each support is ~1000 UNSAT : 1
   SAT, and Pearson r is mechanically diluted to ~0 regardless of how extreme the
   single SAT point is. The right question is per-support: is the lone SAT prefix
   systematically extreme within its own support's UNSAT cloud? Two robust readings: *)

(* --- (1) within-support AUC (Mann-Whitney): the SAT prefix's percentile in the
   support's UNSAT distribution. 0.5 = no signal; ->1 SAT bags are high on the
   feature, ->0 they are low. Mean over mixed supports + sign-consistency vs 0.5. *)
percentile[ss_, us_] := Mean[N@Boole[# < First[ss] & /@ us]] +
   0.5 Mean[N@Boole[# == First[ss] & /@ us]];
perSupport[k_, f_] := Module[{tbl = Transpose[{supp, fvals[k], sat}]},
   Select[Function[sid, Module[{g, us, ss},
       g = Select[tbl, #[[1]] == sid &];
       us = Select[g, #[[3]] == 0. &][[All, 2]]; ss = Select[g, #[[3]] == 1. &][[All, 2]];
       If[Length[us] < 2 || Length[ss] == 0, $Failed, f[ss, us]]]] /@ mixed, NumberQ]];
Print["\n(1) within-support AUC = SAT prefix's percentile in the UNSAT cloud"];
Print["    (mean over usable mixed supports; #above-0.5 / n; far from 0.5 = signal):"];
auc = SortBy[Table[{k, perSupport[k, percentile]}, {k, fk}], -Abs[Mean[#[[2]]] - 0.5] &];
Do[Module[{a = r[[2]], n}, n = Length[a];
   Print["  ", StringPadRight[ToString[r[[1]]], 12], "AUC=",
     StringPadRight[ToString[Round[Mean[a], 0.01]], 6], "  >0.5: ",
     Count[a, _?(# > 0.5 &)], "/", n]], {r, auc}];

(* --- (2) matched per-support z-score of the SAT prefix vs that support's UNSAT
   distribution (parametric companion to (1); sign-test across mixed supports). *)
zscore[ss_, us_] := With[{sd = StandardDeviation[us]},
   If[sd == 0, $Failed, (Mean[ss] - Mean[us])/sd]];
Print["\n(2) per-support z of the SAT prefix vs UNSAT bags (mean z; sign+ / n):"];
Do[Module[{zs = perSupport[k, zscore], n, mz},
   n = Length[zs]; mz = If[n == 0, 0., Mean[zs]];
   Print["  ", StringPadRight[ToString[k], 12], "mean_z=",
     StringPadRight[ToString[Round[mz, 0.01]], 7], "  sign+=", Count[zs, _?(# > 0 &)], "/", n]],
  {k, fk}];

Print["\nVERDICT: features whose AUC sits far from 0.5 with consistent sign across ",
  "supports ARE a within-support feasibility signal -> candidate ordering prior for ",
  "step 3. n is small (only mixed supports with >=2 UNSAT prefixes contribute), so ",
  "directions must be confirmed on a wider support harvest before fitting."];
