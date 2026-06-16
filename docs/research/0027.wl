(* Independent oracle for the 0027 triple ×27+×9 perfect game. Shares no code with
   the Rust spike: it PARSES the board straight out of reports/spike_x27_triple.md,
   scans every maximal run >=2 against CSW21, checks the tile multiset / blank count
   vs the STANDARD bag (S=4), and — what the final-board scan CANNOT do — verifies
   the TRANSIENT word requirements this structure creates:

     (a) row-0 pair-top bigrams (the 0024 lesson) — pairs PARSED from the LAYOUT line.
     (b) the row-14 BUILD (P13): maximal at its turn, hidden under the 15-run finish.
     (c) NEW: the row-0 TRIPLE-top TRIGRAM. The triple is laid OUTER-FIRST (cols c0,
         c2, then the middle c1); when the middle descender lands it forms the row-0
         run at the three triple columns (= the fill's letters there) as a played
         3-letter word, BEFORE the ×27 fill exists. So those three fill letters must
         be a valid CSW21 trigram. Generalises the 0024 row-0 pair-top bigram gate.
     (d) the six interior triple trigrams (rows 1..6 at the triple columns). These
         ARE final-board 3-runs (caught by the scan) but we confirm them explicitly:
         outer-first, the middle descender forms all six at once and each must be a
         valid trigram. (Left-to-right order would also need bigrams; this build
         commits to OUTER-FIRST, so only trigrams.) *)

dict = Association[# -> True & /@ StringSplit[Import[
   "/Users/mtirard/Developer/scrabble/CSW21.txt", "Text"], "\n"]];

report = Import["/Users/mtirard/Developer/scrabble-support/reports/spike_x27_triple.md", "Text"];
lines = StringSplit[report, "\n"];

rulerPos = First@Flatten@Position[lines,
   _?(StringQ[#] && StringMatchQ[#, RegularExpression["\\s+0\\s+1\\s+2.*"]] &)];
rowLines = lines[[rulerPos + 1 ;; rulerPos + 15]];
cellAt[line_, j_] := StringTake[line, {6 + 3 j, 6 + 3 j}];
grid = Table[cellAt[rowLines[[r]], j], {r, 15}, {j, 0, 14}];

occ = Map[# =!= "." &, grid, {2}];
blankMask = Map[LetterQ[#] && LowerCaseQ[#] &, grid, {2}];
up = Map[ToUpperCase, grid, {2}];

runsOfLine[line_] := Select[
  SequenceCases[line, p : {{_, True} ..} :> StringJoin[p[[All, 1]]]],
  StringLength[#] >= 2 &];
hLines = Table[Transpose[{up[[r]], occ[[r]]}], {r, 15}];
vLines = Table[Transpose[{up[[All, c]], occ[[All, c]]}], {c, 15}];
runs = Join @@ (runsOfLine /@ Join[hLines, vLines]);
Print["maximal runs (>=2): ", Length[runs]];
bad = Select[runs, ! TrueQ[dict[#]] &];
Print["runs NOT in CSW21: ", bad];

placed = Total[Boole /@ Flatten[occ]];
Print["tiles placed (want 98): ", placed];
nBlank = Total[Boole /@ Flatten[blankMask]];
Print["blanks on board (want <=2): ", nBlank];

bag = AssociationThread[CharacterRange["A", "Z"] ->
   {9,2,2,4,12,2,3,2,9,1,1,4,2,6,8,2,1,6,4,6,4,2,2,1,2,1}];
letters = Flatten[up] /. "." -> Nothing;
counts = Counts[letters];
deficit = Total[Select[KeyValueMap[Max[0, #2 - bag[#1]] &, counts], # > 0 &]];
Print["bag deficit (= forced blanks, want = nBlank): ", deficit];

layLine = First@Select[lines, StringContainsQ[#, "LAYOUT seps"] &];
row0 = StringJoin[up[[1]]];

(* (a) TRANSIENT row-0 pair tops, pairs parsed from the LAYOUT line. *)
pairsStr = First@StringCases[layLine, "pairs [" ~~ p : Except["]"] .. ~~ "]" :> p];
pairCols = StringCases[pairsStr,
   "(" ~~ a : DigitCharacter .. ~~ ", " ~~ b : DigitCharacter .. ~~ ")" :>
    {FromDigits[a], FromDigits[b]}];
pairTops = (StringTake[row0, {#[[1]] + 1, #[[1]] + 1}] <>
      StringTake[row0, {#[[2]] + 1, #[[2]] + 1}]) & /@ pairCols;
Print["pairs (0-idx cols): ", pairCols, "  row-0 pair-top bigrams: ", pairTops];
badTops = Select[pairTops, ! TrueQ[dict[#]] &];
Print["pair tops NOT in CSW21: ", badTops];

(* (c)+(d) TRANSIENT triple. Parse the triple cols from the LAYOUT line, read the
   row-0 top trigram, and re-derive the six interior trigrams from the board. *)
tripStr = First@StringCases[layLine, "triple [" ~~ t : Except["]"] .. ~~ "]" :> t];
tripCols = FromDigits /@ StringCases[tripStr, DigitCharacter ..];
Print["triple (0-idx cols): ", tripCols];
charAt[r_, c_] := StringTake[StringJoin[up[[r]]], {c + 1, c + 1}];
tripTop = StringJoin[charAt[1, #] & /@ tripCols];          (* row 0 = WL row 1 *)
Print["row-0 triple-top trigram: ", tripTop];
tripTopOk = TrueQ[dict[tripTop]];
Print["row-0 triple top in CSW21: ", tripTopOk];
interiorTrigs = Table[StringJoin[charAt[r + 1, #] & /@ tripCols], {r, 6}]; (* rows 1..6 *)
Print["interior triple trigrams (rows 1..6): ", interiorTrigs];
badInterior = Select[interiorTrigs, ! TrueQ[dict[#]] &];
Print["interior triple trigrams NOT in CSW21: ", badInterior];

(* (b) TRANSIENT row-14 build. *)
finLine = First@Select[lines, StringContainsQ[#, "FINISH row 14"] &];
{buildWord} = StringCases[finLine, "build " ~~ b : LetterCharacter .. :> b];
{{bc0, bc1}} = StringCases[finLine,
   "cols " ~~ a : DigitCharacter .. ~~ ".." ~~ b : DigitCharacter .. :>
    {FromDigits[a], FromDigits[b]}];
row14 = StringJoin[up[[15]]];
buildFromBoard = StringTake[row14, {bc0 + 1, bc1 + 1}];
Print["row-14 build: ", buildWord, " (cols ", bc0, "..", bc1, ")"];
buildOk = (TrueQ[dict[buildWord]] && buildFromBoard === buildWord
    && StringLength[buildWord] == 8 && bc0 <= 7 <= bc1 && bc0 >= 1 && bc1 <= 13);
Print["build valid / matches board / covers (14,7) / corners free: ", buildOk];

(* both row-0 DLs (cols 3,11) must be separators (fill-NEW => DL scores x27). *)
sepStr = First@StringCases[layLine, "seps [" ~~ s : Except["]"] .. ~~ "]" :> s];
seps = FromDigits /@ StringCases[sepStr, DigitCharacter ..];
Print["separators (0-idx): ", seps, "  {3,11} subset: ", SubsetQ[seps, {3, 11}]];

Print[If[
  bad === {} && badTops === {} && tripTopOk && badInterior === {}
   && placed == 98 && nBlank <= 2 && deficit == nBlank && buildOk
   && SubsetQ[seps, {3, 11}],
  "PASS: SEQUENCE-LEGAL triple ×27+×9 perfect game (row-0 trigram gate + 6 interior \
trigrams ok, both row-0 DLs fill-new, <=2 blanks vs standard bag)",
  "FAIL"]];
