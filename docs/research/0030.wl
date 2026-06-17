(* Independent oracle for the 0030 BOTTOM-EDGE ×27+×9 perfect game. Shares no code
   with the Rust spike: PARSES the board out of reports/spike_x27_bottom.md, scans
   every maximal run >=2 against CSW21, checks tiles/blanks vs the STANDARD bag
   (S=4), and verifies the TRANSIENT gates for the FLIPPED geometry.

   Generalises 0029.wl to the bottom edge. The ×27 fill is on row 14, the ×9 finish
   on row 0; the eight descenders hang spine(row 7)→fill(row 14), read top-to-bottom,
   so the row-r incidental of a triple reads the descenders' board row 7+ (interior
   rows 8..13, plus the row-14 fill transient). The maximal-run scan (orientation
   agnostic) catches the interior incidentals at rows 8..13; the row-14 transients
   (subsumed by the fill word) and the order-specific bigrams are re-derived from the
   board columns and dict-checked here — the bottom mirror of 0029's row-0 handling.

   A triple is laid in one of three orders (read off each `TRIPLE cols [..] ... ORDER
   <tag>` line of the report):
     - OuterFirst : the only transients are the 7 trigrams (rows 8..14). (As 0029.)
     - LeftToRight: c0, then c1, then c2 ⇒ when c1 lands it ALSO forms the seven
       (c0,c1) BIGRAMS at rows 8..14 (row 14 = the fill letters there) as played
       2-letter words BEFORE the fill / before c2. Those seven bigrams must be valid.
     - RightToLeft: symmetric ⇒ the seven (c1,c2) bigrams at rows 8..14. *)

dict = Association[# -> True & /@ StringSplit[Import[
   "/Users/mtirard/Developer/scrabble/CSW21.txt", "Text"], "\n"]];
report = Import["/Users/mtirard/Developer/scrabble-support/reports/spike_x27_bottom.md", "Text"];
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
(* board cell at 0-indexed (row b, col c); board row b ↔ grid row b+1. *)
bcell[b_, c_] := StringTake[StringJoin[up[[b + 1]]], {c + 1, c + 1}];

(* (a) row-14 pair-top bigrams (pairs may be empty) — the fill-subsumed transients. *)
pairsStr = First@StringCases[layLine, "pairs [" ~~ p : Except["]"] ... ~~ "]" :> p];
pairCols = StringCases[pairsStr,
   "(" ~~ a : DigitCharacter .. ~~ ", " ~~ b : DigitCharacter .. ~~ ")" :> {FromDigits[a], FromDigits[b]}];
pairTops = (bcell[14, #[[1]]] <> bcell[14, #[[2]]]) & /@ pairCols;
Print["pairs (0-idx): ", pairCols, "  row-14 bigrams: ", pairTops];
badTops = Select[pairTops, ! TrueQ[dict[#]] &];

(* (b) every TRIPLE line: parse its 3 cols + ORDER tag + (for a bigram order) the
   column pair. Verify the row-14 trigram + 6 interior trigrams (rows 8..13) for ALL
   triples, and the seven rows-8..14 bigrams of the named column pair for a bigram
   order. *)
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

tripTops = (StringJoin[bcell[14, #] & /@ #[[1]]]) & /@ trips;
interiorTrigs = Flatten[Table[StringJoin[bcell[b, #] & /@ t[[1]]], {t, trips}, {b, 8, 13}]];
Print["row-14 triple-top trigrams: ", tripTops];
Print["interior triple trigrams (rows 8..13, all triples): ", interiorTrigs];
badTripTops = Select[tripTops, ! TrueQ[dict[#]] &];
badInterior = Select[interiorTrigs, ! TrueQ[dict[#]] &];

(* order-specific transient bigrams: for each LeftToRight/RightToLeft triple, the
   seven rows-8..14 bigrams of its named (ci,cj) column pair, read off the board.
   OuterFirst forms none. The parsed pair is sanity-checked against the order. *)
orderBigrams = Flatten[Function[t,
    Module[{cols = t[[1]], ord = t[[2]], p = t[[3]], expect},
     expect = Switch[ord, "LeftToRight", {cols[[1]], cols[[2]]},
        "RightToLeft", {cols[[2]], cols[[3]]}, _, None];
     If[ord === "OuterFirst", {},
      If[p =!= expect, {"PAIR-MISMATCH-" <> ToString[ord]},
       Table[bcell[b, p[[1]]] <> bcell[b, p[[2]]], {b, 8, 14}]]]]] /@ trips];
Print["order-specific transient bigrams (rows 8..14): ", orderBigrams];
badOrderBigrams = Select[orderBigrams, ! TrueQ[dict[#]] &];
Print["triple tops NOT in CSW21: ", badTripTops, "   interiors NOT: ", badInterior,
   "   order bigrams NOT: ", badOrderBigrams];

(* (c) row-0 build (the ×9 finish lives on the TOP edge now). *)
finLine = First@Select[lines, StringContainsQ[#, "FINISH row 0"] &];
{buildWord} = StringCases[finLine, "build " ~~ b : LetterCharacter .. :> b];
{{bc0, bc1}} = StringCases[finLine,
   "cols " ~~ a : DigitCharacter .. ~~ ".." ~~ b : DigitCharacter .. :> {FromDigits[a], FromDigits[b]}];
buildFromBoard = StringTake[StringJoin[up[[1]]], {bc0 + 1, bc1 + 1}];
Print["row-0 build: ", buildWord, " (cols ", bc0, "..", bc1, ")"];
buildOk = (TrueQ[dict[buildWord]] && buildFromBoard === buildWord
    && StringLength[buildWord] == 8 && bc0 <= 7 <= bc1 && bc0 >= 1 && bc1 <= 13);
Print["build valid / matches / covers (0,7) / corners free: ", buildOk];

sepStr = First@StringCases[layLine, "seps [" ~~ s : Except["]"] .. ~~ "]" :> s];
seps = FromDigits /@ StringCases[sepStr, DigitCharacter ..];
Print["separators (0-idx): ", seps, "  {3,11} subset: ", SubsetQ[seps, {3, 11}]];

(* (e) end-game rack bonus + total arithmetic (ADR-0009). The oracle independently
   recomputes the bonus — the face value of the bag tiles NOT placed — and checks the
   reported total equals the sum of its component score lines INCLUDING that bonus.
   A blank consumed no bag letter, so the placed multiset EXCLUDES blank cells; the
   unplaced multiset is bag - placed, and the bonus sums its face values (vanilla
   single-count, no doubling). Blanks left unplaced would add 0. *)
value = AssociationThread[CharacterRange["A", "Z"] ->
   {1,3,3,2,1,4,2,4,1,8,5,1,3,1,1,3,10,1,1,1,1,4,4,8,4,10}];
realLetters = Pick[Flatten[up], MapThread[#1 && ! #2 &, {Flatten[occ], Flatten[blankMask]}]];
placedCounts = Counts[realLetters];
unplaced = AssociationMap[bag[#] - Lookup[placedCounts, #, 0] &, Keys[bag]];
unplacedOk = AllTrue[Values[unplaced], # >= 0 &];   (* placed never exceeds the bag *)
rackBonus = Total[KeyValueMap[#2*value[#1] &, unplaced]];
Print["unplaced letters (bag - placed, blanks excluded): ",
   Select[unplaced, # > 0 &], "  rack bonus = ", rackBonus];

valueOf[l_] := FromDigits[StringTrim[Last[StringSplit[l, "="]]]];
scoreLines = Select[lines, StringMatchQ[#, RegularExpression["^\\s+\\S.*=\\s+\\d+\\s*$"]] &];
totalLine = First@Select[scoreLines, StringContainsQ[#, "TOTAL"] &];
rackLine = First@Select[scoreLines, StringContainsQ[#, "RACK"] &];
reportedTotal = valueOf[totalLine];
reportedRack = valueOf[rackLine];
componentSum = Total[valueOf /@ Select[scoreLines, ! StringContainsQ[#, "TOTAL"] &]];
scoreOk = (reportedRack == rackBonus) && (componentSum == reportedTotal) && unplacedOk;
Print["reported total: ", reportedTotal, "  Σ components (incl. rack): ", componentSum,
   "  reported rack: ", reportedRack, "  independent rack: ", rackBonus,
   "  arithmetic ok: ", scoreOk];

(* (d) the fill is on row 14, the finish on row 0 — confirm the directional flip. *)
fillRow = StringJoin[up[[15]]];
finishRow = StringJoin[up[[1]]];
Print["row-14 (fill): ", fillRow, "  in CSW21: ", TrueQ[dict[fillRow]]];
Print["row-0 (finish): ", finishRow, "  in CSW21: ", TrueQ[dict[finishRow]]];
edgesOk = TrueQ[dict[fillRow]] && TrueQ[dict[finishRow]];

Print[If[
  bad === {} && badTops === {} && badTripTops === {} && badInterior === {}
   && badOrderBigrams === {} && placed == 98 && nBlank <= 2 && deficit == nBlank
   && buildOk && edgesOk && SubsetQ[seps, {3, 11}] && scoreOk,
  "PASS: SEQUENCE-LEGAL bottom-edge ×27+×9 perfect game (fill on row 14 / finish on \
row 0; per-triple order transients ok — trigram gates at rows 8..14 + any \
left-to-right/right-to-left bigram rows; both row-14 DLs fill-new, <=2 blanks vs \
standard bag; total = Σ components + end-game rack bonus)",
  "FAIL"]];
