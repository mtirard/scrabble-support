(* Build & score a concrete 3-play geometric prefix realising a 15-letter x9
   third play. W = MATHEMATICIZING on row 7; opener HEMATIC (cols 3-9);
   play 2 = vertical word through col 2 merging row 7 -> THEMATIC. *)

vals = <|"A"->1,"B"->3,"C"->3,"D"->2,"E"->1,"F"->4,"G"->2,"H"->4,"I"->1,"J"->8,
         "K"->5,"L"->1,"M"->3,"N"->1,"O"->1,"P"->3,"Q"->10,"R"->1,"S"->1,"T"->1,
         "U"->1,"V"->4,"W"->4,"X"->8,"Y"->4,"Z"->10|>;
v[ch_] := vals[ch];

(* ---- premium maps (from src/premium.rs), D4-symmetric ---- *)
mirror[pairs_] := DeleteDuplicates@Flatten[
   ({{#1, #2}, If[#1 != 7, {14 - #1, #2}, Nothing]} & @@@ pairs), 1];
expand[top_] := mirror@Flatten[Table[{r, #} & /@ cols, {rc, top}, {r, {rc[[1]]}}, {cols, {rc[[2]]}}] /. Null -> Nothing, 2];
tw = mirror@Flatten[Function[rc, {rc[[1]], #} & /@ rc[[2]]] /@ {{0, {0, 7, 14}}, {7, {0, 14}}}, 1];
dw = mirror@Flatten[Function[rc, {rc[[1]], #} & /@ rc[[2]]] /@ {{1, {1, 13}}, {2, {2, 12}}, {3, {3, 11}}, {4, {4, 10}}, {7, {7}}}, 1];
tl = mirror@Flatten[Function[rc, {rc[[1]], #} & /@ rc[[2]]] /@ {{1, {5, 9}}, {5, {1, 5, 9, 13}}}, 1];
dl = mirror@Flatten[Function[rc, {rc[[1]], #} & /@ rc[[2]]] /@ {{0, {3, 11}}, {2, {6, 8}}, {3, {0, 7, 14}}, {6, {2, 6, 8, 12}}, {7, {3, 11}}}, 1];
twQ[r_, c_] := MemberQ[tw, {r, c}]; dwQ[r_, c_] := MemberQ[dw, {r, c}];
tlQ[r_, c_] := MemberQ[tl, {r, c}]; dlQ[r_, c_] := MemberQ[dl, {r, c}];

words = ReadList["/Users/mtirard/Developer/scrabble/CSW21.txt", String];
w7set = AssociationThread[Select[words, StringLength[#] == 7 &] -> True];

(* English bag counts; 2 blanks cover deficits. *)
bag = <|"A"->9,"B"->2,"C"->2,"D"->4,"E"->12,"F"->2,"G"->3,"H"->2,"I"->9,"J"->1,
        "K"->1,"L"->4,"M"->2,"N"->6,"O"->8,"P"->2,"Q"->1,"R"->6,"S"->4,"T"->6,
        "U"->4,"V"->2,"W"->2,"X"->1,"Y"->2,"Z"->1|>; blanks = 2;
(* tiles fixed by plays 1 & 3 (the real Z is play 3's, on the col-11 DL) *)
fixed = Characters["HEMATIC"] ~Join~ {"M","A","I","Z","I","N","G"};
deficit[demand_] := Total[Select[Values@Merge[{Counts[demand], -bag}, Total], # > 0 &]];

(* score one word: cells = list of {r,c}, letters = chars, newMask = which are new this turn *)
wordScore[cells_, letters_, newMask_] := Module[{base = 0, wm = 1, r, c, ch, lm},
  Do[{r, c} = cells[[i]]; ch = letters[[i]];
   If[! newMask[[i]],
    base += v[ch],                         (* reused: face value, no mult *)
    lm = Which[tlQ[r, c], 3, dlQ[r, c], 2, True, 1];
    base += v[ch]*lm;
    Which[twQ[r, c], wm *= 3, dwQ[r, c], wm *= 2]],
   {i, Length[cells]}];
  base*wm];

(* ===== Play 1: opener HEMATIC, cols 3..9, row 7 ===== *)
p1cells = Table[{7, c}, {c, 3, 9}];
p1word = "HEMATIC"; p1 = wordScore[p1cells, Characters[p1word], ConstantArray[True, 7]] + 50;

(* ===== Play 2: vertical through col 2; T at (7,2) merges row7 -> THEMATIC =====
   try downward (rows 7..13, T at top) and upward (rows 1..7, T at bottom);
   pick the 7-letter word giving the best total play-2 score. *)
themCells = Table[{7, c}, {c, 2, 9}];                (* THEMATIC cols 2..9 *)
themChars = Characters["THEMATIC"];
themNew = Prepend[ConstantArray[False, 7], True];    (* only the new T at col2 is new this turn *)
themScore = wordScore[themCells, themChars, themNew];

cand[dir_] := Module[{cells, best = {-1, "", dir}},
  cells = If[dir === "down", Table[{r, 2}, {r, 7, 13}], Table[{r, 2}, {r, 1, 7}]];
  Do[
   If[(dir === "down" && StringTake[w, 1] == "T") || (dir === "up" && StringTake[w, -1] == "T"),
    (* the merge T at (7,2) is shared, so play 2 draws only the 6 off-row tiles *)
    If[deficit[fixed ~Join~ Drop[Characters[w], If[dir === "down", 1, -1]]] == 0,
     With[{sc = wordScore[cells, Characters[w], ConstantArray[True, 7]]},
      If[sc > best[[1]], best = {sc, w, dir}]]]],
   {w, Keys[w7set]}];
  best];
best2 = MaximalBy[{cand["down"], cand["up"]}, First][[1]];
{vScore, vWord, vDir} = best2;
p2 = vScore + themScore + 50;

(* ===== Play 3: MATHEMATICIZING completion, cols {0,1,10,11,12,13,14} new ===== *)
W = "MATHEMATICIZING"; Wc = Characters[W];
p3cells = Table[{7, c}, {c, 0, 14}];
p3new = Table[MemberQ[{0, 1, 10, 11, 12, 13, 14}, c], {c, 0, 14}];
p3 = wordScore[p3cells, Wc, p3new] + 50;

Print["opener   HEMATIC          play1 = ", p1];
Print["merge    THEMATIC (vert ", vWord, " ", vDir, ")  vWord=", vScore, " them=", themScore, "  play2 = ", p2];
Print["finish   MATHEMATICIZING  play3 = ", p3];
Print["3-play prefix total = ", p1 + p2 + p3];
Print["\nvertical word col2 = ", vWord, " (", vDir, ")"];
allTiles = fixed ~Join~ Drop[Characters[vWord], If[vDir === "down", 1, -1]];
Print["21-tile demand = ", Sort@Counts[allTiles]];
Print["blanks needed   = ", deficit[allTiles], "  (<= ", blanks, " ?)"];
