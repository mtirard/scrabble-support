(* 0015 — which support features buy score? (docs/research/0015-support-features-vs-score.md)

   Loads the per-support dataset emitted by `harness::dataset_json` and runs the
   regression behind the two mandatory guardrails BEFORE any score-coefficient is read:

     TRAP 1 (selection bias): we only observe `score` on Realized supports, but
       realizability is correlated with the features. So we FIRST report realization
       rate per feature bucket (from `label`), then E[score | realized]. The headline
       is the two-stage product P(realize) * E[score | realize], not one regression.
     TRAP 2 (cyclomatic artifact, per research/0005): check cyclomatic's collinearity
       with total_reuse / max_degree / word_count BEFORE trusting its coefficient;
       drop the collinear cluster down to one representative before fitting.

   Run: wolframscript -file docs/research/0015.wl [docs/research/0015/supports.json]
   (Tables are printed with StringPadRight columns; TableForm/Grid do not render to
   stdout under wolframscript -file.) *)

SeedRandom[1];
path = If[Length[$ScriptCommandLine] >= 2, $ScriptCommandLine[[2]],
   "/Users/mtirard/Developer/scrabble-support/docs/research/0015/supports.json"];
rows = Import[path, "RawJSON"];   (* a JSON array of records, dataset_json format *)
Print["dataset: ", path];
Print["records: ", Length[rows]];

(* ---- small text-table helpers (wolframscript stdout is plain text) -------------- *)
num[x_, d_ : 0.01] := If[NumberQ[x], ToString[Round[N[x], d]], ToString[x]];
prow[cells_, ws_] := Print[StringJoin[MapThread[StringPadRight[ToString[#1], #2] &, {cells, ws}]]];

(* ---- flatten one record to a feature association -------------------------------- *)
feat[r_] := Module[{f = r["features"]},
   <|
    "label" -> r["label"],
    "realized" -> If[r["label"] === "Realized", 1, 0],
    "score" -> r["score"],            (* greedy, ~15% low; Null unless Realized *)
    "best_score" -> r["best_score"],  (* achievable target; Null unless --best-score *)
    "upper_bound" -> r["upper_bound"],
    "lexical_tax" -> r["lexical_tax"],
    (* premium levers *)
    "tw" -> f["tw"], "dw" -> f["dw"], "tl" -> f["tl"], "dl" -> f["dl"],
    "word_mult_sum" -> f["word_mult_sum"], "max_word_mult" -> f["max_word_mult"],
    "stacked_words" -> f["stacked_words"], "double_dip" -> f["double_dip"],
    "reuse_on_premium" -> f["reuse_on_premium"],
    (* topology / suspected-confound cluster *)
    "cyclomatic" -> f["cyclomatic"], "total_reuse" -> f["total_reuse"],
    "max_degree" -> f["max_degree"], "max_overlaps_per_word" -> f["max_overlaps_per_word"],
    "word_count" -> f["word_count"], "word_len_sum" -> f["word_len_sum"],
    "longest_word" -> f["longest_word"], "words_over_kp1" -> f["words_over_kp1"],
    (* shape *)
    "bbox_fill" -> f["bbox_fill"], "centroid_offset" -> f["centroid_offset"]
   |>];
data = feat /@ rows;
Print["labels: ", Counts[#["label"] & /@ data]];

(* derived: premium-cell count (a single density scalar) *)
premCount[r_] := r["tw"] + r["dw"] + r["tl"] + r["dl"];

(* ---- TRAP 1: realization rate per feature bucket -------------------------------- *)
(* Does premium density / cyclomatic SUPPRESS realizability? Report rate + n per
   quantile bucket BEFORE the score fit so the survivorship is visible. *)
rateByBucket[key_, nb_ : 4] := Module[{vals, qs, buck, grp},
   vals = N[#[key] & /@ data];
   qs = DeleteDuplicates@Quantile[vals, Range[nb - 1]/nb];
   buck = With[{v = #[key]}, LengthWhile[qs, # <= v &]] & /@ data;
   grp = KeySort@GroupBy[Transpose[{buck, #["realized"] & /@ data}], First -> Last];
   KeyValueMap[{#1, Length[#2], N@Mean[#2]} &, grp]];
Print["\n== TRAP 1: realization rate by feature bucket (low->high) =="];
Do[
   Print["  ", key, ":"];
   prow[{"  bucket", "n", "P(realize)"}, {12, 6, 12}];
   Do[prow[{"  " <> ToString[b[[1]]], b[[2]], num[b[[3]], 0.001]}, {12, 6, 12}],
      {b, rateByBucket[key]}],
   {key, {"cyclomatic", "tw", "dw", "word_mult_sum", "double_dip", "bbox_fill",
          "max_degree", "total_reuse"}}];

(* ---- TRAP 2: collinearity of cyclomatic with the reuse/degree cluster ----------- *)
confoundKeys = {"cyclomatic", "total_reuse", "max_degree", "max_overlaps_per_word",
   "word_count", "word_len_sum"};
colOf[k_, sel_ : (True &)] := N[#[k] & /@ Select[data, sel]];
(* guarded: drop zero-variance columns so Correlation is defined *)
liveKeys[keys_, sel_ : (True &)] := Pick[keys, # > 0 & /@ (Variance[colOf[#, sel]] & /@ keys)];
corrMat[keys_, sel_ : (True &)] := Correlation[Transpose[colOf[#, sel] & /@ keys]];
Module[{lk, cm},
  lk = liveKeys[confoundKeys];
  cm = corrMat[lk];
  Print["\n== TRAP 2: confound-cluster correlation matrix =="];
  prow[Prepend[lk, ""], Prepend[ConstantArray[12, Length[lk]], 22]];
  Do[prow[Prepend[num[#, 0.01] & /@ cm[[i]], lk[[i]]],
       Prepend[ConstantArray[12, Length[lk]], 22]], {i, Length[lk]}];
  Print["  READ: a pair at >~0.9 is one axis; per research/0005 keep ONE (cyclomatic) ",
     "in the score fit and drop the rest."]];

(* ---- E[score | realized]: the per-support regression ---------------------------- *)
realized = Select[data, #["realized"] == 1 &];
Print["\nrealized supports: ", Length[realized]];
response = If[Length[realized] > 0 && AllTrue[realized, NumberQ[#["best_score"]] &],
   "best_score", "score"];
Print["response = ", response];

(* premium levers only, with ONE topology representative (cyclomatic) — the rest of
   the confound cluster is collinear (trap 2) and is left out of the score fit. *)
scoreKeys = {"tw", "dw", "tl", "dl", "word_mult_sum", "max_word_mult", "stacked_words",
   "double_dip", "reuse_on_premium", "cyclomatic", "bbox_fill"};

design[keys_] := Transpose[colOf[#, #["realized"] == 1 &] & /@ keys];

If[Length[realized] >= 12,
  Module[{live, Xc, y, vars, lm, beta, tstat, pval, sdx, sdy, sb},
   live = liveKeys[scoreKeys, #["realized"] == 1 &];
   Xc = Transpose[colOf[#, #["realized"] == 1 &] & /@ live];
   y = N[#[response] & /@ realized];
   vars = Array[xx, Length[live]];
   lm = LinearModelFit[MapThread[Append, {Xc, y}], vars, vars];  (* symbolic form => intercept *)
   beta = lm["BestFitParameters"];                 (* {intercept, b1, .., bk} *)
   tstat = lm["ParameterTStatistics"]; pval = lm["ParameterPValues"];
   (* standardized coefficient = b_i * sd(x_i) / sd(y) — comparable |importance| *)
   sdx = StandardDeviation /@ Transpose[Xc]; sdy = StandardDeviation[y];
   sb = MapThread[#1 sdx[[#2]]/sdy &, {Rest[beta], Range[Length[live]]}];
   Print["\n== E[score|realized] regression (", response, " ~ features), n = ", Length[y], " =="];
   Print["  R^2 = ", num[lm["RSquared"], 0.001], "   adj R^2 = ", num[lm["AdjustedRSquared"], 0.001]];
   prow[{"feature", "coef", "t", "p", "std.coef"}, {18, 11, 9, 8, 10}];
   prow[{"(intercept)", num[beta[[1]]], num[tstat[[1]]], num[pval[[1]], 0.001], "-"},
      {18, 11, 9, 8, 10}];
   Do[prow[{live[[i]], num[beta[[i + 1]]], num[tstat[[i + 1]]], num[pval[[i + 1]], 0.001],
        num[sb[[i]], 0.001]}, {18, 11, 9, 8, 10}], {i, Length[live]}]],
  Print["\n[skip] too few realized supports (", Length[realized],
     ") for an ", Length[scoreKeys], "-feature fit — report two-stage P(realize) only."]];

(* ---- SECONDARY: does premium density COST lexical tax? -------------------------- *)
(* If dense supports buy ceiling but also buy a bigger dictionary tax, the net score
   gain erodes. Regress lexical_tax on premium density among realized. *)
Print["\n== SECONDARY: lexical_tax vs premium density (realized) =="];
If[Length[realized] >= 12,
  Module[{ub, tax, dens, wms, vars, lmTax, b, p},
   ub = N[#["upper_bound"] & /@ realized];
   tax = N[#["lexical_tax"] & /@ realized];
   dens = N[premCount /@ realized];
   wms = N[#["word_mult_sum"] & /@ realized];
   Print["  corr(upper_bound,   lexical_tax) = ", num[Correlation[ub, tax], 0.001]];
   Print["  corr(prem_count,    lexical_tax) = ", num[Correlation[dens, tax], 0.001]];
   Print["  corr(word_mult_sum, lexical_tax) = ", num[Correlation[wms, tax], 0.001]];
   vars = Array[xx, 2];
   lmTax = LinearModelFit[MapThread[Append, {Transpose[{dens, wms}], tax}], vars, vars];
   b = lmTax["BestFitParameters"]; p = lmTax["ParameterPValues"];
   Print["  lexical_tax ~ {prem_count, word_mult_sum}: R^2 = ", num[lmTax["RSquared"], 0.001]];
   prow[{"feature", "coef", "p"}, {16, 11, 8}];
   MapThread[prow[{#1, num[#2], num[#3, 0.001]}, {16, 11, 8}] &,
      {{"(intercept)", "prem_count", "word_mult_sum"}, b, p}]],
  Print["  [skip] too few realized supports."]];

Print["\ndone."];
