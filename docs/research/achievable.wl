(* Predictor for ACHIEVABLE score from cheap, dictionary-free geometry — the
   outer-loop oracle (see docs/research/0003). Target is currently greedy's
   achievable score; the planned upgrade is the clingo-maxed score (removes the
   ~15% greedy bias, docs/research/0001).

   Regenerate the dataset first (gitignored under build/):
     for m in 4 5 6 7 8; do for b in sparse dense; do
       supports 15 7 $m --crossing --$b --samples 16 --seed $((m*7+3)) \
         --max-attempts 120000 --dataset build/datasets/cross_m${m}_${b}.json \
         --max-steps 500000
     done; done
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
score = N[#["score"] & /@ real];
Xin = MapThread[Append, {Xm, ub}];

std[v_] := With[{mu = Mean[v], s = StandardDeviation[v]}, If[s == 0, 0 v, (v - mu)/s]];
standCols[mat_] := Transpose[std /@ Transpose[mat]];

(* --- interpretable standardised linear fit (all cheap features) --- *)
Zin = standCols[Xin];
ysd = std[score];
nf = Length[inKeys];
lm = LinearModelFit[MapThread[Append, {Zin, ysd}], Array[x, nf], Array[x, nf]];
Print["\nachievable ~ all cheap features (standardised): R^2 = ", lm["RSquared"]];
tbl = SortBy[Transpose[{inKeys, Rest[lm["BestFitParameters"]], Rest[lm["ParameterPValues"]]}], -Abs[#[[2]]] &];
Print[Grid[Prepend[Take[tbl, 10], {"feature", "std coef", "p"}], Frame -> All, Alignment -> Left]];

(* --- honest out-of-sample: repeated 70/30 split, linear predictor, predictive R^2 --- *)
SeedRandom[42];
predR2[idxTr_, idxTe_] := Module[{f, yhat, yte},
  f = LinearModelFit[MapThread[Append, {Xin[[idxTr]], score[[idxTr]]}], Array[a, nf], Array[a, nf]];
  yhat = f @@@ Xin[[idxTe]]; yte = score[[idxTe]];
  1 - Total[(yhat - yte)^2]/Total[(yte - Mean[yte])^2]];
splits = Table[
  Module[{idx = RandomSample[Range[Length[score]]], k},
   k = Round[0.7 Length[score]]; predR2[idx[[;; k]], idx[[k + 1 ;;]]]], {8}];
Print["\nout-of-sample predictive R^2 (8x 70/30): mean = ", Mean[splits],
  "  sd = ", StandardDeviation[splits]];

(* --- the within-size steering signal: what raises score BEYOND what size buys --- *)
mI = Position[allFeatKeys, "m"][[1, 1]];
lsI = Position[allFeatKeys, "word_len_sum"][[1, 1]];
sizeMat = Transpose[{Xm[[All, mI]], Xm[[All, lsI]]}];
sizeFit = LinearModelFit[MapThread[Append, {sizeMat, score}], {a, b}, {a, b}];
resid = score - (sizeFit @@@ sizeMat);
Print["\nsize (m + word_len_sum) alone: R^2 = ", sizeFit["RSquared"],
  ", residual sd = ", StandardDeviation[resid], " (of score sd ", StandardDeviation[score], ")"];
corrR = Table[{allFeatKeys[[j]], Correlation[Xm[[All, j]], resid]}, {j, Length[allFeatKeys]}];
Print["features most correlated with the size-residual (the within-size steering signal):"];
Print[Column[Take[SortBy[corrR, -Abs[#[[2]]] &], 8]
   /. {k_, c_} :> Row[{StringPadRight[k, 20], NumberForm[c, {4, 3}]}]]];
