(* Step-3 feasibility predictor (docs/research/0014).

   The kill-switch (realizability_signal.wl) confirmed a within-support signal:
   feasible (tail-SAT) prefixes leave a more balanced, power-tile-light, vowel-light
   residual bag. Each feature is modest alone (best single = entropy, AUC 0.68). This
   script fits a multivariate logistic feasibility model P(SAT | features) and asks two
   questions:
     (1) does combining the features beat the best single feature?
     (2) does the raw 26-letter bag alone (no topology) carry the signal -- i.e. can we
         drop the tail geometry, as hypothesised?

   HONEST EVALUATION. The deployable question is "given an UNSEEN support, does the model
   rank that support's feasible prefix above its infeasible ones?" So we split BY SUPPORT
   (hold out 30% of mixed supports), fit on the rest, and score each held-out support by
   its per-support AUC (the SAT prefix's percentile in that support's UNSAT cloud). This
   is the same rank metric the kill-switch used, now applied to a fitted model's score.

   BINDING CONSTRAINT: the hybrid returns on the first SAT, so there are only ~90 positive
   examples total (one per realized support). A 26-dim model on ~63 train positives is
   data-starved -- read raw-bag results as "is there even a hint", not a final model.

   Run: wolframscript -file docs/research/realizability_predict.wl [path.jsonl] *)

SeedRandom[1];
path = If[Length[$ScriptCommandLine] >= 2, $ScriptCommandLine[[2]],
   "/Users/mtirard/Developer/scrabble-support/build/realizability/taillog_wide.jsonl"];
rows = ImportString[#, "RawJSON"] & /@
   Select[StringSplit[Import[path, "Text"], "\n"], StringLength[#] > 0 &];

power = {10, 17, 24, 26}; vowels = {1, 5, 9, 15, 21};
ent[v_] := Module[{t = Total[v], p}, If[t == 0, 0., p = N@Select[v/t, # > 0 &]; -Total[p Log[p]]]];
(* vowel_frac dropped: collinear with vowels (= vowels/total, total ~ constant), it
   rank-deficiency-blows-up the coefficient fit and is redundant for Classify too. *)
derivedKeys = {"total", "entropy", "power", "vowels", "exhausted", "blanks"};
derived[r_] := Module[{rem = r["rem"], t = Total[r["rem"]]},
   N@{t, ent[rem], Total[rem[[power]]], Total[rem[[vowels]]], Count[rem, 0], r["blanks"]}];
tailshape[r_] := Module[{l = r["tail_lens"]},
   N@{Length[l], Total[l], Max[l], r["tail_pins"], r["tail_internal"], r["tail_cyclo"]}];

data = <|"s" -> #["support"], "y" -> If[#["sat"] === True, 1, 0],
     "derived" -> derived[#], "tail" -> tailshape[#], "bag" -> N@#["rem"]|> & /@ rows;
bySupp = GatherBy[data, #["s"] &];
classOf[g_] := With[{n = Total[#["y"] & /@ g]},
   Which[n == 0, "all-UNSAT", n == Length[g], "all-SAT", True, "mixed"]];
mixed = Select[bySupp, classOf[#] == "mixed" &];
mixedUsable = Select[mixed, Count[#, _?(#["y"] == 0 &)] >= 2 &];
Print["supports: ", Length[bySupp], "  mixed=", Length[mixed],
  " (usable for AUC: ", Length[mixedUsable], ")   positives total=",
  Total[#["y"] & /@ data]];

fset["derived"] = #["derived"] &;
fset["derived+tail"] = Join[#["derived"], #["tail"]] &;
fset["bag"] = #["bag"] &;
fset["bag+tail"] = Join[#["bag"], #["tail"]] &;
entIdx = Position[derivedKeys, "entropy"][[1, 1]];

aucOf[scores_, g_] := Module[{ss, us},
   ss = Pick[scores, #["y"] == 1 & /@ g]; us = Pick[scores, #["y"] == 0 & /@ g];
   Mean[N@Boole[# < First[ss] & /@ us]] + 0.5 Mean[N@Boole[# == First[ss] & /@ us]]];

(* --- repeated random support-splits (30% held out) for a STABLE estimate; one split
   on 13 test supports is too noisy to trust. Each repeat: fresh split + fresh UNSAT
   downsample, batch-score every held-out support, mean per-support AUC. --- *)
names = {"derived", "derived+tail", "bag", "bag+tail"};
oneSplit[seed_] := Module[{testIds, isT, trainSupps, testSupps, trainRows, out},
   SeedRandom[seed];
   testIds = RandomSample[#["s"] & /@ mixedUsable[[All, 1]], Round[0.3 Length[mixedUsable]]];
   isT = MemberQ[testIds, #] &;
   trainSupps = Select[bySupp, ! isT[#[[1]]["s"]] &];
   testSupps = Select[mixedUsable, isT[#[[1]]["s"]] &];
   (* all SAT + <=50 UNSAT per train support; AUC is rank-based so this is unbiased *)
   trainRows = Flatten[Function[g, Join[Select[g, #["y"] == 1 &],
        RandomSample[Select[g, #["y"] == 0 &], UpTo[50]]]] /@ trainSupps, 1];
   out = Association[Function[name, Module[{f = fset[name], cl},
        cl = Quiet@Classify[(f[#] -> #["y"]) & /@ trainRows, Method -> "LogisticRegression"];
        name -> Mean[Function[g, aucOf[cl[f /@ g, "Probability" -> 1], g]] /@ testSupps]]] /@ names];
   out["entropy"] = Mean[Function[g, aucOf[#["derived"][[entIdx]] & /@ g, g]] /@ testSupps];
   out];

reps = 20;
splits = oneSplit /@ Range[reps];
agg[key_] := {Round[Mean[#], 0.01], Round[StandardDeviation[#], 0.01]} &[#[key] & /@ splits];
Print["\nheld-out per-support AUC, ", reps, " random support-splits (mean +/- sd; 0.5 = none):"];
Print["  ", StringPadRight["feature set", 16], "mean +/- sd"];
Do[With[{a = agg[key]},
   Print["  ", StringPadRight[key, 16], a[[1]], " +/- ", a[[2]]]],
  {key, {"entropy", "derived", "derived+tail", "bag", "bag+tail"}}];

(* --- interpretable coefficients: standardized logistic on derived features.
   Fit on ALL usable-mixed supports (all SAT + <=50 UNSAT each) for a stable read. --- *)
SeedRandom[1];
coefRows = Flatten[Function[g, Join[Select[g, #["y"] == 1 &],
     RandomSample[Select[g, #["y"] == 0 &], UpTo[50]]]] /@ mixedUsable, 1];
mat = #["derived"] & /@ coefRows; ys = #["y"] & /@ coefRows;
zmat = Standardize[mat] /. Indeterminate -> 0.; (* column-wise; zero-var col -> 0 *)
vars = Symbol["z" <> ToString[#]] & /@ Range[Length[derivedKeys]];
lm = LogitModelFit[Join[zmat, List /@ N[ys], 2], vars, vars];
Print["\nstandardized logistic coefficients (derived-7; |coef| = within-model importance):"];
Print["  ", StringPadRight["feature", 12], StringPadRight["coef", 9], "p-value"];
ptab = lm["ParameterTableEntries"];
MapThread[Function[{k, row},
   Print["  ", StringPadRight[k, 12],
     StringPadRight[ToString[Round[row[[1]], 0.01]], 9],
     ToString[Round[row[[4]], 0.001]]]],
  {Prepend[derivedKeys, "intercept"], ptab}];

Print["\nREAD: if no feature set's mean AUC clears entropy's ~0.68 by a useful margin, the ",
  "combined linear signal is flat -> the prior is weak; report the finding and decide ",
  "whether a positive-rich re-harvest (multi-SAT per support) is worth it before a NN. ",
  "If 'bag' ~ 'bag+tail', the topology is droppable (bag-only hypothesis holds)."];
