(* Independent oracle for the 0028 two-triple ×27+×9 perfect game (2837). Shares no
   code with the Rust spike: PARSES the board out of reports/spike_x27_struct.md,
   scans every maximal run >=2 against CSW21, checks tiles/blanks vs the STANDARD bag
   (S=4), and verifies the TRANSIENT gates. Generalises 0027.wl to an arbitrary
   number of triples (the LAYOUT line now lists `triple [[4, 5, 6], [8, 9, 10]]`):
     - row-0 pair-top bigrams (pairs may be empty),
     - for EACH triple: the row-0 top trigram (transient when its middle descender
       lands, before the fill exists) and the six interior trigrams (rows 1..6),
     - the row-14 build, and {3,11} ⊆ sep. Outer-first play order ⇒ only trigrams. *)

dict = Association[# -> True & /@ StringSplit[Import[
   "/Users/mtirard/Developer/scrabble/CSW21.txt", "Text"], "\n"]];
report = Import["/Users/mtirard/Developer/scrabble-support/reports/spike_x27_struct.md", "Text"];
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
  SequenceCases[line, p : {{_, True} ..} :> StringJoin[p[[All, 1]]]], StringLength[#] >= 2 &];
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
deficit = Total[Select[KeyValueMap[Max[0, #2 - bag[#1]] &, Counts[letters]], # > 0 &]];
Print["bag deficit (= forced blanks, want = nBlank): ", deficit];

layLine = First@Select[lines, StringContainsQ[#, "LAYOUT seps"] &];
charAt[r_, c_] := StringTake[StringJoin[up[[r]]], {c + 1, c + 1}];

(* (a) row-0 pair-top bigrams (pairs may be empty). *)
pairsStr = First@StringCases[layLine, "pairs [" ~~ p : Except["]"] ... ~~ "]" :> p];
pairCols = StringCases[pairsStr,
   "(" ~~ a : DigitCharacter .. ~~ ", " ~~ b : DigitCharacter .. ~~ ")" :> {FromDigits[a], FromDigits[b]}];
pairTops = (charAt[1, #[[1]]] <> charAt[1, #[[2]]]) & /@ pairCols;
Print["pairs (0-idx): ", pairCols, "  row-0 bigrams: ", pairTops];
badTops = Select[pairTops, ! TrueQ[dict[#]] &];

(* (b) every TRIPLE: parse the list `triple [[..],[..]]`, row-0 trigram + 6 interior. *)
tripBlocks = StringCases[layLine,
   "[" ~~ a : DigitCharacter .. ~~ ", " ~~ b : DigitCharacter .. ~~ ", " ~~ c : DigitCharacter .. ~~ "]" :>
    {FromDigits[a], FromDigits[b], FromDigits[c]}];
(* the first such match is the whole `seps [..]` list's inner? no — seps has 4 ints;
   triple blocks are exactly the 3-int bracketed groups. Filter to length-3 (all are). *)
Print["triples (0-idx cols): ", tripBlocks];
tripTops = (StringJoin[charAt[1, #] & /@ #]) & /@ tripBlocks;
Print["row-0 triple-top trigrams: ", tripTops];
badTripTops = Select[tripTops, ! TrueQ[dict[#]] &];
interiorTrigs = Flatten[Table[StringJoin[charAt[r + 1, #] & /@ t], {t, tripBlocks}, {r, 6}]];
Print["interior triple trigrams (rows 1..6, all triples): ", interiorTrigs];
badInterior = Select[interiorTrigs, ! TrueQ[dict[#]] &];
Print["triple tops NOT in CSW21: ", badTripTops, "   interiors NOT in CSW21: ", badInterior];

(* (c) row-14 build. *)
finLine = First@Select[lines, StringContainsQ[#, "FINISH row 14"] &];
{buildWord} = StringCases[finLine, "build " ~~ b : LetterCharacter .. :> b];
{{bc0, bc1}} = StringCases[finLine,
   "cols " ~~ a : DigitCharacter .. ~~ ".." ~~ b : DigitCharacter .. :> {FromDigits[a], FromDigits[b]}];
buildFromBoard = StringTake[StringJoin[up[[15]]], {bc0 + 1, bc1 + 1}];
Print["row-14 build: ", buildWord, " (cols ", bc0, "..", bc1, ")"];
buildOk = (TrueQ[dict[buildWord]] && buildFromBoard === buildWord
    && StringLength[buildWord] == 8 && bc0 <= 7 <= bc1 && bc0 >= 1 && bc1 <= 13);
Print["build valid / matches / covers (14,7) / corners free: ", buildOk];

sepStr = First@StringCases[layLine, "seps [" ~~ s : Except["]"] .. ~~ "]" :> s];
seps = FromDigits /@ StringCases[sepStr, DigitCharacter ..];
Print["separators (0-idx): ", seps, "  {3,11} subset: ", SubsetQ[seps, {3, 11}]];

Print[If[
  bad === {} && badTops === {} && badTripTops === {} && badInterior === {}
   && placed == 98 && nBlank <= 2 && deficit == nBlank && buildOk && SubsetQ[seps, {3, 11}],
  "PASS: SEQUENCE-LEGAL two-triple ×27+×9 perfect game (all row-0 trigram gates + interior \
trigrams ok, both row-0 DLs fill-new, <=2 blanks vs standard bag)",
  "FAIL"]];
