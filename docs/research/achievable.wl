(* Predictor for ACHIEVABLE score from cheap, dictionary-free geometry — the
   outer-loop oracle (see docs/research/0003).

   Target is now the clingo-maxed achievable score (best_score), the
   multiplier-aware target that removes greedy's ~15% feasibility-first bias
   (docs/research/0001, 0004). greedy's score is kept alongside only to show the
   steering signal shift (max_word_mult climbs under the maxed target).

   Regenerate the dataset first (gitignored under build/):
     for m in 4 5 6 7 8; do for b in sparse dense; do
       supports 15 7 $m --crossing --$b --samples 16 --seed $((m*7+3)) \
         --max-attempts 120000 --dataset build/datasets/cross_m${m}_${b}.json \
         --max-steps 500000 --cap 300 --best-score
     done; done   # --best-score logs the clingo-maxed target; omit it for greedy-only (high m)
   Then: wolframscript -file docs/research/achievable.wl *)

dir = "/Users/mtirard/Developer/scrabble-support/build/datasets";
recs = Flatten[Import[#, "RawJSON"] & /@ FileNames["*.json", dir]];
real = Select[recs, #["label"] == "Realized" &];
Print["realized records: ", Length[real]];

featKeys = Keys[First[real]["features"]];
allFeatKeys = Append[featKeys, "m"];           (* 20 geometric features + m *)
inKeys = Append[allFeatKeys, "upper_bound"];   (* + the analytic ceiling, also cheap *)
fvec[r_] := Append[Values[r["features"]], r["params"]["m"]];
Xm = N[fvec /@ real];
ub = N[#["upper_bound"] & /@ real];
greedy = N[#["score"] & /@ real];
best = N[#["best_score"] & /@ real];            (* the achievable target *)
Xin = MapThread[Append, {Xm, ub}];

Print["\nclingo-maxed uplift over greedy: mean = ", Mean[best - greedy],
  "  median = ", Median[best - greedy], "  max = ", Max[best - greedy],
  "  (as % of greedy: ", 100. Mean[(best - greedy)/greedy], "%)"];

std[v_] := With[{mu = Mean[v], s = StandardDeviation[v]}, If[s == 0, 0 v, (v - mu)/s]];
standCols[mat_] := Transpose[std /@ Transpose[mat]];

(* --- interpretable standardised linear fit (all cheap features) → best_score --- *)
Zin = standCols[Xin];
ysd = std[best];
nf = Length[inKeys];
lm = LinearModelFit[MapThread[Append, {Zin, ysd}], Array[x, nf], Array[x, nf]];
Print["\nachievable (best_score) ~ all cheap features (standardised): R^2 = ", lm["RSquared"]];
tbl = SortBy[Transpose[{inKeys, Rest[lm["BestFitParameters"]], Rest[lm["ParameterPValues"]]}], -Abs[#[[2]]] &];
Print[Grid[Prepend[Take[tbl, 10], {"feature", "std coef", "p"}], Frame -> All, Alignment -> Left]];

(* --- honest out-of-sample: repeated 70/30 split, linear predictor, predictive R^2 --- *)
SeedRandom[42];
predR2[y_, idxTr_, idxTe_] := Module[{f, yhat, yte},
  f = LinearModelFit[MapThread[Append, {Xin[[idxTr]], y[[idxTr]]}], Array[a, nf], Array[a, nf]];
  yhat = f @@@ Xin[[idxTe]]; yte = y[[idxTe]];
  1 - Total[(yhat - yte)^2]/Total[(yte - Mean[yte])^2]];
splits = Table[
  Module[{idx = RandomSample[Range[Length[best]]], k},
   k = Round[0.7 Length[best]]; predR2[best, idx[[;; k]], idx[[k + 1 ;;]]]], {8}];
Print["\nout-of-sample predictive R^2 for best_score (8x 70/30): mean = ", Mean[splits],
  "  sd = ", StandardDeviation[splits]];

(* --- the within-size steering signal: what raises score BEYOND what size buys.
   Computed for both targets so the maxed-target shift is explicit. The size
   model (m + word_len_sum) is refit per target; the steering signal is each
   feature's correlation with that target's size-residual. --- *)
mI = Position[allFeatKeys, "m"][[1, 1]];
lsI = Position[allFeatKeys, "word_len_sum"][[1, 1]];
sizeMat = Transpose[{Xm[[All, mI]], Xm[[All, lsI]]}];
steering[y_] := Module[{fit, resid},
  fit = LinearModelFit[MapThread[Append, {sizeMat, y}], {a, b}, {a, b}];
  resid = y - (fit @@@ sizeMat);
  {fit["RSquared"], StandardDeviation[resid],
   Association[Table[allFeatKeys[[j]] -> Correlation[Xm[[All, j]], resid], {j, Length[allFeatKeys]}]]}];
{gR2, gSd, gCorr} = steering[greedy];
{bR2, bSd, bCorr} = steering[best];
Print["\nsize (m + word_len_sum) alone → best_score: R^2 = ", bR2,
  ", residual sd = ", bSd, " (of best sd ", StandardDeviation[best], ")"];

(* Side-by-side steering signal, ranked by the maxed target, greedy beside it. *)
keysByBest = SortBy[allFeatKeys, -Abs[bCorr[#]] &];
Print["\nwithin-size steering signal — corr(feature, size-residual), best vs greedy:"];
Print[Grid[
   Prepend[
    Table[{k, NumberForm[bCorr[k], {4, 3}], NumberForm[gCorr[k], {4, 3}],
      NumberForm[bCorr[k] - gCorr[k], {4, 3}]}, {k, Take[keysByBest, 10]}],
    {"feature", "best", "greedy", "Δ(best-greedy)"}],
   Frame -> All, Alignment -> Left]];
