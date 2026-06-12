(* Spike: max score of a 3-play prefix's THIRD play -- a 15-letter row-7 word
   scored x9 (both TWs at cols 0,14 newly placed on play 3).
   base = sum of 15 face values + one DL doubling (col 3 or 11, whichever is new);
   score = base*9 + 50. *)

vals = <|"A"->1,"B"->3,"C"->3,"D"->2,"E"->1,"F"->4,"G"->2,"H"->4,"I"->1,"J"->8,
         "K"->5,"L"->1,"M"->3,"N"->1,"O"->1,"P"->3,"Q"->10,"R"->1,"S"->1,"T"->1,
         "U"->1,"V"->4,"W"->4,"X"->8,"Y"->4,"Z"->10|>;
v[ch_] := vals[ch];
wval[w_] := Total[v /@ Characters[w]];

words = ReadList["/Users/mtirard/Developer/scrabble/CSW21.txt", String];
byLen = GroupBy[words, StringLength];
w15 = byLen[15];
set8 = AssociationThread[byLen[8] -> True];
set7 = AssociationThread[byLen[7] -> True];
Print["counts: 15->", Length[w15], "  8->", Length[byLen[8]], "  7->", Length[byLen[7]]];

(* col c (0-indexed) -> WL Part c+1.  DL at cols 3,11 -> Parts 4,12. *)
dlpart3 = 4; dlpart11 = 12;

(* ---------- (I) idealized ceiling: ignore buildability ---------- *)
idealScore[w_] := Module[{ch = Characters[w], sumv},
  sumv = Total[v /@ ch];
  (sumv + Max[v[ch[[dlpart3]]], v[ch[[dlpart11]]]])*9 + 50];

idealRanked = ReverseSortBy[w15, idealScore];
Print["\n=== (I) IDEALIZED ceiling (any 15-letter word) ==="];
Do[Print[idealScore[w], "  ", w], {w, Take[idealRanked, 8]}];

(* ---------- (II) buildable: substring constraints ---------- *)
(* block [s,s+7] cols -> Parts [s+1,s+8]; s in 1..6, contains col7 (Part 8). *)
buildScore[w_] := Module[{ch = Characters[w], sumv, best = -1, bestS = 0, s, blk, op1, op2, dl},
  sumv = Total[v /@ ch];
  Do[
    blk = StringTake[w, {s + 1, s + 8}];
    If[KeyExistsQ[set8, blk],
      op1 = StringTake[w, {s + 1, s + 7}];
      op2 = StringTake[w, {s + 2, s + 8}];
      If[KeyExistsQ[set7, op1] || KeyExistsQ[set7, op2],
        (* new DL: s<=3 -> col11 new (Part12); s>=4 -> col3 new (Part4) *)
        dl = If[s <= 3, v[ch[[dlpart11]]], v[ch[[dlpart3]]]];
        With[{sc = (sumv + dl)*9 + 50},
          If[sc > best, best = sc; bestS = s]]]],
    {s, 1, 6}];
  {best, bestS}];

buildRes = {#, Sequence @@ buildScore[#]} & /@ w15;
buildOK = Select[buildRes, #[[2]] > 0 &];
Print["\nbuildable 15-letter words (>=1 valid (s, 8-word, 7-opener)): ", Length[buildOK]];
buildRanked = ReverseSortBy[buildOK, #[[2]] &];
Print["\n=== (II) BUILDABLE max (3-play opener exists) ==="];
Do[Print[r[[2]], "  s=", r[[3]], "  ", r[[1]],
   "   block8=", StringTake[r[[1]], {r[[3]] + 1, r[[3]] + 8}]],
   {r, Take[buildRanked, 12]}];
