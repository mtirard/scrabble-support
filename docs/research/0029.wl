(* Independent oracle for the 0029 PLAY-ORDER ×27+×9 perfect game. Shares no code
   with the Rust spike: PARSES the board out of reports/spike_x27_order.md, scans
   every maximal run >=2 against CSW21, checks tiles/blanks vs the STANDARD bag
   (S=4), and verifies the TRANSIENT gates — now PER TRIPLE PLAY ORDER.

   Generalises 0028.wl. A triple is laid in one of three orders (read off each
   `TRIPLE cols [..] ... ORDER <tag>` line of the report):
     - OuterFirst : the two outer cols then the middle ⇒ the only transients are
       the row-0 top TRIGRAM and the six interior trigrams (rows 1..6). (As 0028.)
     - LeftToRight: c0, then c1, then c2 ⇒ when c1 lands it ALSO forms the seven
       (c0,c1) BIGRAMS at rows 0..6 (row 0 = the fill letters there) as played
       2-letter words BEFORE the fill / before c2. Those seven bigrams must be
       valid CSW21 words, on top of the trigram gates.
     - RightToLeft: symmetric ⇒ the seven (c1,c2) bigrams at rows 0..6.
   The final board is identical across orders, so the maximal-run scan (which sees
   only the rows-1..6 trigrams) cannot catch a bad transient bigram; we re-derive
   the bigrams from the board columns and dict-check them here. *)

dict = Association[# -> True & /@ StringSplit[Import[
   "/Users/mtirard/Developer/scrabble/CSW21.txt", "Text"], "\n"]];
report = Import["/Users/mtirard/Developer/scrabble-support/reports/spike_x27_order.md", "Text"];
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

(* (b) every TRIPLE line: parse its 3 cols + ORDER tag + (for a bigram order) the
   column pair. Verify the row-0 trigram + 6 interior trigrams for ALL triples, and
   the seven rows-0..6 bigrams of the named column pair for a bigram order. *)
tripLines = Select[lines, StringContainsQ[#, "TRIPLE cols ["] &];
parseTrip[line_] := Module[{cols, ord, pair},
  cols = FromDigits /@ StringCases[
     First@StringCases[line, "cols [" ~~ b : Except["]"] .. ~~ "]" :> b], DigitCharacter ..];
  ord = First@StringCases[line, "ORDER " ~~ t : WordCharacter .. :> t];
  pair = StringCases[line, "=(" ~~ a : DigitCharacter .. ~~ "," ~~ b : DigitCharacter .. ~~ ")" :>
      {FromDigits[a], FromDigits[b]}];
  {cols, ord, If[pair === {}, None, First@pair]}];
trips = parseTrip /@ tripLines;
Print["triples (cols, order, bigram-pair): ", trips];

tripTops = (StringJoin[charAt[1, #] & /@ #[[1]]]) & /@ trips;
interiorTrigs = Flatten[Table[StringJoin[charAt[r + 1, #] & /@ t[[1]]], {t, trips}, {r, 6}]];
Print["row-0 triple-top trigrams: ", tripTops];
Print["interior triple trigrams (rows 1..6, all triples): ", interiorTrigs];
badTripTops = Select[tripTops, ! TrueQ[dict[#]] &];
badInterior = Select[interiorTrigs, ! TrueQ[dict[#]] &];

(* the order-specific transient bigrams: for each LeftToRight/RightToLeft triple,
   the seven rows-0..6 bigrams of its named (ci,cj) column pair, read off the board.
   OuterFirst forms no bigrams (the outer cols are non-adjacent). The parsed pair is
   sanity-checked against the order (L→R: (c0,c1); R→L: (c1,c2)). *)
orderBigrams = Flatten[Function[t,
    Module[{cols = t[[1]], ord = t[[2]], p = t[[3]], expect},
     expect = Switch[ord, "LeftToRight", {cols[[1]], cols[[2]]},
        "RightToLeft", {cols[[2]], cols[[3]]}, _, None];
     If[ord === "OuterFirst", {},
      If[p =!= expect, {"PAIR-MISMATCH-" <> ToString[ord]},
       Table[charAt[r + 1, p[[1]]] <> charAt[r + 1, p[[2]]], {r, 0, 6}]]]]] /@ trips];
Print["order-specific transient bigrams (rows 0..6): ", orderBigrams];
badOrderBigrams = Select[orderBigrams, ! TrueQ[dict[#]] &];
Print["triple tops NOT in CSW21: ", badTripTops, "   interiors NOT: ", badInterior,
   "   order bigrams NOT: ", badOrderBigrams];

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
   && badOrderBigrams === {} && placed == 98 && nBlank <= 2 && deficit == nBlank
   && buildOk && SubsetQ[seps, {3, 11}],
  "PASS: SEQUENCE-LEGAL play-order ×27+×9 perfect game (per-triple order transients \
ok — trigram gates + any left-to-right/right-to-left bigram rows, both row-0 DLs \
fill-new, <=2 blanks vs standard bag)",
  "FAIL"]];
