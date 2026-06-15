(* Independent oracle for the 0024 score-maximised x27-edge perfect game (2473).
   Shares no code with the Rust spike: reads CSW21, scans every maximal run >=2
   on the realised board, and checks the tile multiset / blank count against the
   STANDARD bag (S=4 — a mistyped S=2 spuriously reports 4 blanks; see 0023). *)

dict = Association[# -> True & /@ StringSplit[Import[
   "/Users/mtirard/Developer/scrabble/CSW21.txt", "Text"], "\n"]];

(* Board: '.' empty; lowercase = blank tile (shows its assumed letter).
   The score-maximised SEQUENCE-LEGAL game (2388): METHOXYBENZENES x27 fill,
   LEATHERJACKETS spine. *)
rows = {
  "METHOXYBENZENES",
  ".QI.U.A.ME.F.A.",
  ".UT.T.W.PO.F.R.",
  ".Ah.P.m.AL.R.L.",
  ".LO.S.E.NO.A.O.",
  ".IN.Y.T.AG.I.B.",
  ".SI.C.E.DI.D.E.",
  "LEATHERJACKETS.",
  "...R......I.I..",
  "...O......N.G..",
  "...U......G.R..",
  "...V......W.I..",
  "...E......O.D..",
  "...U......O.I..",
  "...R......D.A.."};

grid = Characters /@ rows;                 (* 15x15 chars, '.' = empty *)
occ = Map[# =!= "." &, grid, {2}];
blankMask = Map[LowerCaseQ[#] && LetterQ[#] &, grid, {2}];
up = Map[ToUpperCase, grid, {2}];

(* maximal runs >=2 on a line of (letter,occupied) entries *)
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

(* blanks: lowercased cells *)
nBlank = Total[Boole /@ Flatten[blankMask]];
Print["blanks on board (want <=2): ", nBlank];

(* standard bag, S=4 *)
bag = AssociationThread[CharacterRange["A", "Z"] ->
   {9,2,2,4,12,2,3,2,9,1,1,4,2,6,8,2,1,6,4,6,4,2,2,1,2,1}];
letters = Flatten[up] /. "." -> Nothing;
counts = Counts[letters];
deficit = Total[Select[KeyValueMap[Max[0, #2 - bag[#1]] &, counts], # > 0 &]];
Print["bag deficit (= forced blanks, want = nBlank): ", deficit];

(* TRANSIENT row-0 pair-top bigrams: a descender pair's two tops sit adjacent on
   row 0 (cols {1,2} and {8,9}); the 2nd pair descender forms that bigram as a
   played word BEFORE the x27 fill exists, so it must be a valid word. The
   final-board scan above MISSES it (row 0 is one 15-run on the final board) —
   this is exactly the legality gap 0023 had (QUIZZIFICATIONS -> UI/CA, invalid). *)
pairTops = {StringTake[rows[[1]], {2, 3}], StringTake[rows[[1]], {9, 10}]};
Print["row-0 pair-top bigrams: ", pairTops];
badTops = Select[pairTops, ! TrueQ[dict[#]] &];
Print["pair tops NOT in CSW21: ", badTops];

Print[If[bad === {} && badTops === {} && placed == 98 && nBlank <= 2 && deficit == nBlank,
  "PASS: SEQUENCE-LEGAL perfect game, <=2 blanks vs standard bag",
  "FAIL"]];
