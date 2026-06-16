(* Independent oracle for the 0026 layout-freed ×27+×9 perfect game (2783). Shares
   no code with the Rust spike: it PARSES the board straight out of the spike's
   report (reports/spike_x27_layout.md — no hand-transcription), scans every
   maximal run >=2 on the realised board against CSW21, checks the tile multiset /
   blank count vs the STANDARD bag (S=4 — a mistyped S=2 spuriously reports extra
   blanks; see 0023), and — the checks the final-board scan CANNOT do — verifies the
   TRANSIENT word requirements this structure creates:

     (a) the row-0 pair-top bigrams: the 2nd descender of each Descender pair forms
         its two row-0 tops as a played 2-letter word BEFORE the ×27 fill exists
         (the 0024 lesson). UNLIKE 0024/0025 the pairs are LAYOUT-DEPENDENT (the
         separator set was freed to put cols 3 and 11 both fill-new), so the pair
         columns are PARSED from the report's LAYOUT line rather than hardcoded.
     (b) the row-14 BUILD: the 8-letter run laid on row 14 (P13) is maximal at that
         turn, but on the final board row 14 is one 15-run (the finish, P14), so the
         scan misses it — it must be a valid word, cover the mid-edge TW (14,7), and
         NOT cover the corners (14,0)/(14,14) (else those reuse, finish drops to ×3). *)

dict = Association[# -> True & /@ StringSplit[Import[
   "/Users/mtirard/Developer/scrabble/CSW21.txt", "Text"], "\n"]];

report = Import["/Users/mtirard/Developer/scrabble-support/reports/spike_x27_layout.md", "Text"];
lines = StringSplit[report, "\n"];

(* locate the board: the ruler line "   0  1  2 ..." then the next 15 row lines *)
rulerPos = First@Flatten@Position[lines,
   _?(StringQ[#] && StringMatchQ[#, RegularExpression["\\s+0\\s+1\\s+2.*"]] &)];
rowLines = lines[[rulerPos + 1 ;; rulerPos + 15]];

(* each row line is " r " (3 chars) then 15 cells of width 3; the cell's char is
   the 3rd of its group => 1-indexed position 6 + 3 j for column j = 0..14. *)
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

(* (a) TRANSIENT row-0 pair tops. Parse the pair columns (0-indexed) from the
   LAYOUT line "...pairs [(1, 2), (12, 13)]..." and read each bigram off row 0. *)
layLine = First@Select[lines, StringContainsQ[#, "LAYOUT seps"] &];
pairsStr = First@StringCases[layLine, "pairs [" ~~ p : Except["]"] .. ~~ "]" :> p];
pairCols = StringCases[pairsStr,
   "(" ~~ a : DigitCharacter .. ~~ ", " ~~ b : DigitCharacter .. ~~ ")" :>
    {FromDigits[a], FromDigits[b]}];
row0 = StringJoin[up[[1]]];
pairTops = (StringTake[row0, {#[[1]] + 1, #[[1]] + 1}] <>
      StringTake[row0, {#[[2]] + 1, #[[2]] + 1}]) & /@ pairCols;
Print["pairs (0-idx cols): ", pairCols];
Print["row-0 pair-top bigrams: ", pairTops];
badTops = Select[pairTops, ! TrueQ[dict[#]] &];
Print["pair tops NOT in CSW21: ", badTops];

(* (b) TRANSIENT row-14 build. Parse the build word + 0-indexed cols from the
   FINISH line "... build CARBOXYL (cols 4..11) ...", re-derive from the board. *)
finLine = First@Select[lines, StringContainsQ[#, "FINISH row 14"] &];
{buildWord} = StringCases[finLine, "build " ~~ b : LetterCharacter .. :> b];
{{c0, c1}} = StringCases[finLine,
   "cols " ~~ a : DigitCharacter .. ~~ ".." ~~ b : DigitCharacter .. :>
    {FromDigits[a], FromDigits[b]}];
row14 = StringJoin[up[[15]]];
buildFromBoard = StringTake[row14, {c0 + 1, c1 + 1}];
Print["row-14 build: ", buildWord, " (cols ", c0, "..", c1, ")"];
buildOk = (
   TrueQ[dict[buildWord]] && buildFromBoard === buildWord
    && StringLength[buildWord] == 8
    && c0 <= 7 <= c1
    && c0 >= 1 && c1 <= 13);
Print["build valid / matches board / covers (14,7) / corners free: ", buildOk];

(* both row-0 DLs (cols 3, 11) must carry a fill-NEW tile (i.e. a separator), which
   is what makes their DLs score at x27. Confirm cols 3 and 11 are in the sep set. *)
sepStr = First@StringCases[layLine, "seps [" ~~ s : Except["]"] .. ~~ "]" :> s];
seps = FromDigits /@ StringCases[sepStr, DigitCharacter ..];
Print["separators (0-idx): ", seps, "  {3,11} subset: ", SubsetQ[seps, {3, 11}]];

Print[If[
  bad === {} && badTops === {} && placed == 98 && nBlank <= 2
   && deficit == nBlank && buildOk && SubsetQ[seps, {3, 11}],
  "PASS: SEQUENCE-LEGAL layout-freed ×27+×9 perfect game, both row-0 DLs fill-new, <=2 blanks vs standard bag",
  "FAIL"]];
