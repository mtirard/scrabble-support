(* Reproduces docs/research/0002-lexical-tax-drivers.md.
   Regenerate the dataset first (gitignored under build/):
     for m in 4 5 6 7 8; do for b in sparse dense; do
       supports 15 7 $m --crossing --$b --samples 16 --seed $((m*7+3)) \
         --max-attempts 120000 --dataset build/datasets/cross_m${m}_${b}.json \
         --max-steps 500000
     done; done
   Then: wolframscript -file docs/research/lexical_tax.wl *)

dir = "/Users/mtirard/Developer/scrabble-support/build/datasets";
recs = Flatten[Import[#, "RawJSON"] & /@ FileNames["*.json", dir]];
real = Select[recs, #["label"] == "Realized" &];
Print["realized records: ", Length[real]];

featKeys = Keys[First[real]["features"]];
allFeatKeys = Append[featKeys, "m"];
fvec[r_] := Append[Values[r["features"]], r["params"]["m"]];
Xm = N[fvec /@ real];
ub = N[#["upper_bound"] & /@ real];
score = N[#["score"] & /@ real];
tax = N[#["lexical_tax"] & /@ real];
taxFrac = tax/ub;

Print["decoupling: Corr(ub,score)=", Correlation[ub, score],
  "  Corr(ub,tax)=", Correlation[ub, tax]];

(* the ceiling is a near-closed-form of the premium features *)
ubModel = Predict[Thread[(Values[#["features"]] & /@ real) -> ub], PerformanceGoal -> "Quality"];
ubResid = PredictorMeasurements[ubModel, Thread[(Values[#["features"]] & /@ real) -> ub]]["StandardDeviation"];
Print["upper_bound R^2 (premium features) = ", 1 - (ubResid/StandardDeviation[ub])^2];

(* size-normalised tax ~ curated non-collinear features, standardised *)
std[v_] := With[{m = Mean[v], s = StandardDeviation[v]}, If[s == 0, 0 v, (v - m)/s]];
sub = {"word_mult_sum", "m", "word_len_sum", "cyclomatic", "tl", "double_dip", "max_word_mult"};
si = Flatten[Position[allFeatKeys, #] & /@ sub];
Zsub = Transpose[std /@ Transpose[Xm[[All, si]]]];
ys = std[taxFrac];
lm = LinearModelFit[MapThread[Append, {Zsub, ys}], Array[x, Length[sub]], Array[x, Length[sub]]];
Print["tax/ub ~ subset: R^2=", lm["RSquared"], " adjR^2=", lm["AdjustedRSquared"]];
Print[Grid[Prepend[Transpose[{sub, Rest[lm["BestFitParameters"]], Rest[lm["ParameterPValues"]]}],
   {"feature", "std coef", "p"}], Alignment -> Left, Frame -> All]];

(* confound check: greedy effort vs the tax drivers *)
backtr = N[#["effort"]["backtracks"] & /@ real];
cyc = N[#["features"]["cyclomatic"] & /@ real];
Print["Corr(backtracks, cyclomatic)=", Correlation[backtr, cyc],
  "  Corr(backtracks, tax)=", Correlation[backtr, tax]];
