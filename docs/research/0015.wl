(* 0015 — which support features buy score? (docs/research/0015-support-features-vs-score.md)

   SCAFFOLD — runnable skeleton, not a finished analysis. Loads the per-support dataset
   emitted by `harness::dataset_json` and sets up the regression with the two mandatory
   guardrails BEFORE any score-coefficient is read:

     TRAP 1 (selection bias): we only observe `score` on Realized supports, but
       realizability is correlated with the features. So we FIRST report realization
       rate per feature bucket (from `label`), then E[score | realized]. Do not collapse
       these into one regression.
     TRAP 2 (cyclomatic artifact, per research/0005): check cyclomatic's collinearity
       with total_reuse / max_degree / word_count BEFORE trusting its coefficient.

   Run: wolframscript -file docs/research/0015.wl [docs/research/0015/supports.json] *)

SeedRandom[1];
path = If[Length[$ScriptCommandLine] >= 2, $ScriptCommandLine[[2]],
   "/Users/mtirard/Developer/scrabble-support/docs/research/0015/supports.json"];
rows = Import[path, "RawJSON"];   (* a JSON array of records, dataset_json format *)
Print["records: ", Length[rows]];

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

(* ---- TRAP 1: realization rate per feature bucket -------------------------------- *)
(* Does premium density / cyclomatic SUPPRESS realizability? Report rate per quartile
   bucket BEFORE the score fit so the survivorship is visible. *)
rateByBucket[key_, nb_: 4] := Module[{vals, qs, buck},
   vals = #[key] & /@ data;
   qs = Quantile[vals, Range[nb - 1]/nb];
   buck = With[{v = #[key]}, LengthWhile[qs, # <= v &]] & /@ data;
   KeySort@GroupBy[Transpose[{buck, #["realized"] & /@ data}],
     First -> Last, N@Mean[#] &]];
Print["\n== TRAP 1: realization rate by bucket =="];
Do[Print[k, " -> ", rateByBucket[k]], {k, {"cyclomatic", "tw", "word_mult_sum", "bbox_fill"}}];

(* ---- TRAP 2: collinearity of cyclomatic with the reuse/degree cluster ----------- *)
confoundKeys = {"cyclomatic", "total_reuse", "max_degree", "max_overlaps_per_word",
   "word_count", "word_len_sum"};
mat = Transpose[(#[#2] & @@ {#, #} & ) ];  (* placeholder; build the design matrix below *)
designOf[keys_, sel_: (True &)] :=
   Transpose[Function[k, N[#[k] & /@ Select[data, sel]]] /@ keys];
Print["\n== TRAP 2: confound-cluster correlation matrix =="];
Print[confoundKeys];
Print[Correlation[designOf[confoundKeys]] // MatrixForm];
(* TODO: if cyclomatic corr > ~0.8 with any of these, its score coefficient is not
   identifiable on its own (research/0005 lesson). Residualise or drop. *)

(* ---- E[score | realized]: the per-support regression ---------------------------- *)
realized = Select[data, #["realized"] == 1 &];
Print["\nrealized supports: ", Length[realized]];
(* prefer best_score; fall back to greedy score if --best-score was not run *)
response = If[AllTrue[realized, NumberQ[#["best_score"]] &], "best_score", "score"];
Print["response = ", response];

scoreKeys = {"tw", "dw", "tl", "dl", "word_mult_sum", "max_word_mult", "stacked_words",
   "double_dip", "reuse_on_premium", "cyclomatic", "bbox_fill"};
(* TODO: drop any scoreKey flagged collinear in TRAP 2 before fitting. *)
X = designOf[scoreKeys, #["realized"] == 1 &];
y = N[#[response] & /@ realized];
fit = LinearModelFit[Join[X, Transpose[{y}], 2] // Normal, Array[b, Length[scoreKeys]],
   Array[b, Length[scoreKeys]]];
(* NB: LinearModelFit wants {x1,..,xk,y} rows; the line above assembles them. Adjust
   variable symbols as needed — this is a skeleton. *)
Print["\n== E[score|realized] regression (", response, " ~ features) =="];
Print["R^2 = ", fit["RSquared"]];
Print[TableForm[Transpose[{scoreKeys, fit["BestFitParameters"]}],
   TableHeadings -> {None, {"feature", "coef"}}]];

(* ---- SECONDARY: lexical tax vs premium density ---------------------------------- *)
(* Does premium density cost MORE dictionary tax (eroding its own ceiling gain)? *)
Print["\n== SECONDARY: lexical_tax vs upper_bound / premium density =="];
Print["corr(upper_bound, lexical_tax | realized) = ",
   Correlation[N[#["upper_bound"] & /@ realized], N[#["lexical_tax"] & /@ realized]]];

(* TODO (fresh session): interpret. Lead the write-up with the bucket table (trap 1) and
   the correlation matrix (trap 2). A null — premium density not netting positive once
   realizability cost is subtracted — is a publishable finding for 0015. *)
