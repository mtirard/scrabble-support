(* A/B of the bag-balance value-ordering prior (REALISE_BALANCE_W) vs hardest-first
   (research/0014, step 4). Reads the per-arm REALISE_HYBRID_STATS logs (one line per
   support, fixed support order under --seed 101, so line i is the SAME support across
   arms -> paired comparison). Reports per-arm realization rate; a McNemar paired test
   of each w>0 arm vs the w=0 baseline (the +N net realized could be chance, so test
   the budget-hit<->realized FLIPS); and median `outer` (restarts to first SAT) on
   commonly-realized supports -- the sensitive efficiency metric.

   Robust to partial/absent arms: uses whichever ab_w<W>.stats.log files exist and
   pairs on the common completed prefix. Run: wolframscript -file docs/research/ab_balance.wl *)

dir = "/Users/mtirard/Developer/scrabble-support/build/realizability";
weights = Select[{0, 5, 10, 20}, FileExistsQ[dir <> "/ab_w" <> ToString[#] <> ".stats.log"] &];
parseLine[l_] := Module[{lab, out},
   lab = StringCases[l, "-> " ~~ w : (LetterCharacter ..) ~~ ":" :> w];
   out = StringCases[l, "outer=" ~~ n : (DigitCharacter ..) :> FromDigits[n]];
   If[lab === {} || out === {}, Nothing, {First[lab], First[out]}]];
arm[w_] := DeleteCases[
   parseLine /@ Select[StringSplit[Import[dir <> "/ab_w" <> ToString[w] <> ".stats.log", "Text"], "\n"],
      StringContainsQ[#, "hybrid n="] &], Nothing];
arms = Association[# -> arm[#] & /@ weights];
Print["arms: ", Association[# -> Length[arms[#]] & /@ weights]];

Print["\nrealization rate by balance weight (each over its own completed supports):"];
Do[Module[{a = arms[w], r}, r = Count[a, {"Realized", _}];
   Print["  w=", StringPadLeft[ToString[w], 3], "  realized ", r, "/", Length[a],
     "  (", Round[100. r/Length[a], 0.1], "%)"]], {w, weights}];

mcnemar[b_, c_] := If[b + c == 0, 1., N@Min[1, 2 CDF[BinomialDistribution[b + c, 0.5], Min[b, c]]]];
base = arms[0];
Print["\npaired vs w=0 (McNemar on budget-hit<->realized flips; b=w0-only realized, ",
  "c=wN-only realized):"];
Do[Module[{m = Min[Length[base], Length[arms[w]]], b0, bw, b, c, common, mo0, moW},
   b0 = base[[;; m, 1]]; bw = arms[w][[;; m, 1]];
   b = Count[Transpose[{b0, bw}], {"Realized", x_} /; x =!= "Realized"];
   c = Count[Transpose[{b0, bw}], {x_, "Realized"} /; x =!= "Realized"];
   common = Select[Range[m], base[[#, 1]] == "Realized" && arms[w][[#, 1]] == "Realized" &];
   mo0 = N@Median[base[[#, 2]] & /@ common]; moW = N@Median[arms[w][[#, 2]] & /@ common];
   Print["  w=", StringPadLeft[ToString[w], 3], " (paired n=", m, "): w0-only=", b,
     " wN-only=", c, "  McNemar p=", Round[mcnemar[b, c], 0.001],
     "   | restarts-to-SAT on ", Length[common], " common: median w0=", mo0,
     " -> wN=", moW]], {w, DeleteCases[weights, 0]}];

Print["\nREAD: rate lift + flips favouring wN (c>b) + lower median restarts = the prior ",
  "beats hardest-first. McNemar p tells us if the rate flip is more than noise at this n."];
