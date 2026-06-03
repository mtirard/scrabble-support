(* Identifiability + robustness of the achievable-score fit (docs/research/0005).

   Three empirical questions the scaling/feature-widening plan turns on:
     (1) RANK — how many of the 21 geometric features are linearly independent in
         the clean crossing family? (Determines what is *learnable* at any n.)
     (2) REDUNDANCY — which features are exact functions of the others? (Names the
         identities; flags in-span features whose fitted coefficients are artifacts.)
     (3) ROBUSTNESS — bootstrap CIs of the steering signal + a learning curve, to
         separate "need more rows" from "structurally unlearnable".

   Reads the same gitignored dataset as achievable.wl.
   Run: wolframscript -file docs/research/identifiability.wl *)

dir = "/Users/mtirard/Developer/scrabble-support/build/datasets";
recs = Flatten[Import[#, "RawJSON"] & /@ FileNames["*.json", dir]];
real = Select[recs, #["label"] == "Realized" &];
n = Length[real];
fk = Keys[First[real]["features"]];
allK = Append[fk, "m"];                          (* 20 geometric + m *)
fvec[r_] := Append[Values[r["features"]], r["params"]["m"]];
X = N[fvec /@ real];
best = N[#["best_score"] & /@ real];
nf = Length[allK];
Print["realized records: ", n, "   features: ", nf];

(* --- (1) numerical rank of the centred feature matrix --- *)
cols = Transpose[X];
sd = StandardDeviation /@ cols;
Z = Transpose[Table[If[sd[[j]] == 0, 0. cols[[j]], (cols[[j]] - Mean[cols[[j]]])/sd[[j]]], {j, nf}]];
sv = SingularValueList[Z];
rank = Count[sv, _?(# > 10.^-7 sv[[1]] &)];
Print["\nnumerical rank = ", rank, " of ", nf,
  "  ->  ", nf - rank, " exact linear dependencies (structural to the family)"];

(* --- (2) which features are exact functions of the others (R^2 via LeastSquares,
   robust to the rank-deficiency that breaks LinearModelFit here) --- *)
ones = ConstantArray[1., n];
r2on[j_] := Module[{A, y, b},
  A = Transpose[Append[Delete[cols, j], ones]];   (* other features + intercept *)
  y = cols[[j]]; b = LeastSquares[A, y];
  1 - Total[(y - A.b)^2]/Total[(y - Mean[y])^2]];
deps = SortBy[Table[{allK[[j]], r2on[j]}, {j, nf}], -#[[2]] &];
Print["\nfeature  R^2-on-all-others  (1.000 = exactly redundant):"];
Do[Print["  ", StringPadRight[d[[1]], 18], Round[N[d[[2]]], 0.0001]], {d, Take[deps, 8]}];
(* the named identities behind the dependencies *)
g[k_] := cols[[Position[allK, k][[1, 1]]]];
Print["\nidentities:  word_count==m ? ", g["word_count"] === g["m"],
  "    max|cyclomatic-(total_reuse-m+1)| = ", Max[Abs[g["cyclomatic"] - (g["total_reuse"] - g["m"] + 1)]]];

(* --- (3a) bootstrap CIs of the within-size steering correlation at n --- *)
mI = Position[allK, "m"][[1, 1]]; lsI = Position[allK, "word_len_sum"][[1, 1]];
steerCorr[fkk_, idx_] := Module[{xm = X[[idx]], y = best[[idx]], sm, fit, resid, j},
  sm = Transpose[{xm[[All, mI]], xm[[All, lsI]]}];
  fit = LinearModelFit[MapThread[Append, {sm, y}], {a, b}, {a, b}];
  resid = y - (fit @@@ sm);
  j = Position[allK, fkk][[1, 1]];
  If[StandardDeviation[xm[[All, j]]] == 0, 0., Correlation[xm[[All, j]], resid]]];
SeedRandom[7]; B = 2000;
Print["\nbootstrap steering corr at n=", n, " (mean [2.5%, 97.5%]), B=", B, ":"];
Do[Module[{v = Table[steerCorr[fkk, RandomChoice[Range[n], n]], {B}]},
   Print["  ", StringPadRight[fkk, 16], Round[Mean[v], 0.001], "  [",
     Round[Quantile[v, 0.025], 0.001], ", ", Round[Quantile[v, 0.975], 0.001], "]"]],
  {fkk, {"max_word_mult", "tw", "tl", "stacked_words"}}];

(* --- (3b) learning curve: does best_score OOS R^2 / the signal plateau in n? --- *)
Xin = MapThread[Append, {X, N[#["upper_bound"] & /@ real]}];
nin = nf + 1;
predR2[itr_, ite_] := Module[{f, yh, yt},
  f = LinearModelFit[MapThread[Append, {Xin[[itr]], best[[itr]]}], Array[a, nin], Array[a, nin]];
  yh = f @@@ Xin[[ite]]; yt = best[[ite]];
  1 - Total[(yh - yt)^2]/Total[(yt - Mean[yt])^2]];
SeedRandom[11]; K = 40;
Print["\nlearning curve (K=", K, " resamples): n -> OOS R^2 (sd) | max_word_mult steer (sd)"];
Do[Module[{r2, mw, s, kk},
   {r2, mw} = Transpose[Table[s = RandomSample[Range[n], ns]; kk = Round[0.7 ns];
      {predR2[s[[;; kk]], s[[kk + 1 ;;]]], steerCorr["max_word_mult", s]}, {K}]];
   Print["  n=", StringPadRight[ToString[ns], 4], "OOS R^2 ", Round[Mean[r2], 0.001],
     " (", Round[StandardDeviation[r2], 0.001], ")   mwm ", Round[Mean[mw], 0.001],
     " (", Round[StandardDeviation[mw], 0.001], ")"]],
  {ns, {40, 60, 80, 100, 120, 140}}];
