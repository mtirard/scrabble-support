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

(* exotic feature test: Fiedler lambda_2 of the crossing graph (from the emitted
   edge list, overlap-count weighted). Does it subsume cyclomatic? It does not. *)
fiedler[r_] := Module[{m = r["params"]["m"], es, wadj, ev},
  es = {#[[1]], #[[3]]} & /@ r["substrate"]["edges"];
  wadj = ConstantArray[0., {m, m}];
  Do[wadj[[e[[1]], e[[2]]]] += 1; wadj[[e[[2]], e[[1]]]] += 1, {e, es}];
  ev = Sort[Re[Eigenvalues[DiagonalMatrix[Total /@ wadj] - wadj]]];
  If[m >= 2, ev[[2]], 0.]];
lam2 = N[fiedler /@ real];
Print["Corr(lambda_2, tax/ub)=", Correlation[lam2, taxFrac],
  "  Corr(cyclomatic, tax/ub)=", Correlation[cyc, taxFrac],
  "  Corr(lambda_2, cyclomatic)=", Correlation[lam2, cyc]];
sub2 = {"word_mult_sum", "m", "word_len_sum", "max_word_mult"};
base = Transpose[std /@ Transpose[Xm[[All, Flatten[Position[allFeatKeys, #] & /@ sub2]]]]];
withBoth = MapThread[Join, {base, Transpose[{std[cyc], std[lam2]}]}];
lm3 = LinearModelFit[MapThread[Append, {withBoth, ys}], Array[x, 6], Array[x, 6]];
Print["tax/ub ~ base + cyclomatic + lambda_2: R^2=", lm3["RSquared"],
  "  (lambda_2 adds little over cyclomatic)"];
