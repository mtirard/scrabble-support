(* Independent oracle for the 0025 ×27+×9 perfect game (2660). Shares no code
   with the Rust spike: it PARSES the board straight out of the spike's report
   (reports/spike_x27_max2.md — no hand-transcription, per the handoff's
   transcription-bug warning), scans every maximal run >=2 on the realised board
   against CSW21, checks the tile multiset / blank count vs the STANDARD bag
   (S=4 — a mistyped S=2 spuriously reports extra blanks; see 0023), and — the
   checks the final-board scan CANNOT do — verifies the two TRANSIENT word
   requirements this structure creates:

     (a) the row-0 pair-top bigrams (cols {1,2},{8,9}): the 2nd pair descender
         forms them as played words before the ×27 fill exists (the 0024 lesson);
     (b) the row-14 BUILD: the 8-letter run laid on row 14 (the build, P13) is a
         maximal word at that turn, but on the final board row 14 is one 15-run
         (the finish, P14), so the scan misses it — it must be a valid word, must
         cover the mid-edge TW (14,7), and must NOT cover the corners (14,0)/(14,14)
         (else those are reused, not new, and the finish would not score ×9). *)

dict = Association[# -> True & /@ StringSplit[Import[
   "/Users/mtirard/Developer/scrabble/CSW21.txt", "Text"], "\n"]];

report = Import["/Users/mtirard/Developer/scrabble-support/reports/spike_x27_max2.md", "Text"];
lines = StringSplit[report, "\n"];

(* locate the board: the ruler line "   0  1  2 ..." then the next 15 row lines *)
rulerPos = First@Flatten@Position[lines,
   _?(StringQ[#] && StringMatchQ[#, RegularExpression["\\s+0\\s+1\\s+2.*"]] &)];
rowLines = lines[[rulerPos + 1 ;; rulerPos + 15]];

(* each row line is " r " (3 chars) then 15 cells of width 3; the cell's char is
   the 3rd of its group ⇒ 1-indexed position 6 + 3 j for column j = 0..14. *)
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

(* (a) TRANSIENT row-0 pair tops (cols 1,2 and 8,9 → 1-indexed 2..3, 9..10). *)
row0 = StringJoin[up[[1]]];
pairTops = {StringTake[row0, {2, 3}], StringTake[row0, {9, 10}]};
Print["row-0 pair-top bigrams: ", pairTops];
badTops = Select[pairTops, ! TrueQ[dict[#]] &];
Print["pair tops NOT in CSW21: ", badTops];

(* (b) TRANSIENT row-14 build. Parse the build word + its 0-indexed cols from the
   report's FINISH line ("... build QUATTING (cols 6..13) ..."), then re-derive it
   from the parsed board and check it independently. *)
finLine = First@Select[lines, StringContainsQ[#, "FINISH row 14"] &];
{buildWord} = StringCases[finLine, "build " ~~ b : LetterCharacter .. :> b];
{{c0, c1}} = StringCases[finLine,
   "cols " ~~ a : DigitCharacter .. ~~ ".." ~~ b : DigitCharacter .. :>
    {FromDigits[a], FromDigits[b]}];
row14 = StringJoin[up[[15]]];
buildFromBoard = StringTake[row14, {c0 + 1, c1 + 1}];    (* 0-idx cols → 1-idx *)
Print["row-14 build: ", buildWord, " (cols ", c0, "..", c1, ")"];
buildOk = (
   TrueQ[dict[buildWord]] && buildFromBoard === buildWord
    && StringLength[buildWord] == 8
    && c0 <= 7 <= c1                (* covers the mid-edge TW (14,7) *)
    && c0 >= 1 && c1 <= 13);        (* excludes both corners ⇒ finish scores ×9 *)
Print["build valid / matches board / covers (14,7) / corners free: ", buildOk];

Print[If[
  bad === {} && badTops === {} && placed == 98 && nBlank <= 2
   && deficit == nBlank && buildOk,
  "PASS: SEQUENCE-LEGAL ×27+×9 perfect game, <=2 blanks vs standard bag",
  "FAIL"]];
