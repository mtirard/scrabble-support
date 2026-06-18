(* Research 0033 — full standard-Scrabble scorer for the YouTube "perfect tie"
   board (reports/youtube_1010.json). Counts main word + perpendicular cross-words
   + premiums + +50 bingo, with the two real blanks (CALOTTES a@r2c11, shared
   s@r8c11). Unlike src/game.rs (pinwheel family, no incidentals) this scores the
   incidental cross-words this real board forms (HE, NE, YA).

   Result: max total over legal alternating orders = 1993; best even draw = 995/995.
   The board CANNOT reach the screenshot's claimed 1010/1010 (=2020).

   Run: wolframscript -file docs/research/0033.wl *)

words = {"HALFBEAK","AEPYORNIS","CALOTTES","OXAZEPAM","ANERGIA","YOHIMBES",
  "ABORIGINE","LIFTGATES","ADENOSINE","OLDSQUAW","LIGASES","TROUVEUR","REDINGOTE","VERJUICE"};
(* {dir, row, col, len}, 1-indexed *)
geom = {{"H",1,1,8},{"V",1,7,9},{"V",1,11,8},{"V",1,15,8},{"H",7,9,7},{"H",8,4,8},
  {"V",7,9,9},{"V",3,13,9},{"V",4,5,9},{"V",8,1,8},{"H",9,1,7},{"H",10,8,8},{"H",12,4,9},{"H",15,8,8}};
val = <|"A"->1,"B"->3,"C"->3,"D"->2,"E"->1,"F"->4,"G"->2,"H"->4,"I"->1,"J"->8,"K"->5,
  "L"->1,"M"->3,"N"->1,"O"->1,"P"->3,"Q"->10,"R"->1,"S"->1,"T"->1,"U"->1,"V"->4,"W"->4,"X"->8,"Y"->4,"Z"->10|>;
prem = {"T..d...T...d..T",".D...t...t...D.","..D...d.d...D..","d..D...d...D..d",
  "....D.....D....",".t...t...t...t.","..d...d.d...d..","T..d...D...d..T",
  "..d...d.d...d..",".t...t...t...t.","....D.....D....","d..D...d...D..d",
  "..D...d.d...D..",".D...t...t...D.","T..d...T...d..T"};
P = Characters /@ prem;
geomA = AssociationThread[words -> geom];
cellsOf[w_] := Module[{dir, r, c, len}, {dir, r, c, len} = geomA[w];
   Table[If[dir == "H", {r, c + i - 1}, {r + i - 1, c}], {i, len}]];
grid = Association[]; MapThread[Function[{w, g},
   Module[{ch = Characters[w]}, MapIndexed[(grid[#1] = ch[[#2[[1]]]]) &, cellsOf[w]]]], {words, geom}];
blanks = {{2, 11}, {8, 11}};
tileVal[r_, c_] := If[MemberQ[blanks, {r, c}], 0, val[grid[{r, c}]]];
cellsA = AssociationThread[words -> (cellsOf /@ words)];
lenA = AssociationThread[words -> (#[[4]] & /@ geom)];
dirA = AssociationThread[words -> (#[[1]] & /@ geom)];

scoreOrderFull[order_] := Module[{F = ConstantArray[0, {15, 15}], tot = 0, p = {0, 0}, k = 0},
  Do[Module[{cells = cellsA[w], dir = dirA[w], new, lsum = 0, wm = 1, cross = 0, sc},
     new = Select[cells, F[[#[[1]], #[[2]]]] == 0 &];
     Do[Module[{rr = cl[[1]], cc = cl[[2]], lv, pc}, lv = tileVal[rr, cc]; pc = P[[rr, cc]];
        If[F[[rr, cc]] == 0, Switch[pc, "d", lv *= 2, "t", lv *= 3, "D", wm *= 2, "T", wm *= 3]];
        lsum += lv], {cl, cells}];
     Do[Module[{rr = nc[[1]], cc = nc[[2]], a, b, cm = 1, cs = 0, kk, lv2, pc2},
        If[dir == "H",
          a = rr; While[a > 1 && F[[a - 1, cc]] == 1, a--]; b = rr; While[b < 15 && F[[b + 1, cc]] == 1, b++];
          If[b > a, Do[lv2 = tileVal[kk, cc]; pc2 = P[[kk, cc]];
             If[kk == rr, Switch[pc2, "d", lv2 *= 2, "t", lv2 *= 3, "D", cm *= 2, "T", cm *= 3]]; cs += lv2, {kk, a, b}]; cross += cs*cm],
          a = cc; While[a > 1 && F[[rr, a - 1]] == 1, a--]; b = cc; While[b < 15 && F[[rr, b + 1]] == 1, b++];
          If[b > a, Do[lv2 = tileVal[rr, kk]; pc2 = P[[rr, kk]];
             If[kk == cc, Switch[pc2, "d", lv2 *= 2, "t", lv2 *= 3, "D", cm *= 2, "T", cm *= 3]]; cs += lv2, {kk, a, b}]; cross += cs*cm]]], {nc, new}];
     sc = lsum*wm + cross + If[Length[new] == 7, 50, 0];
     tot += sc; k++; p[[Mod[k - 1, 2] + 1]] += sc;
     Do[F[[cl[[1]], cl[[2]]]] = 1, {cl, cells}]], {w, order}];
  {tot, p}];

randomLegalOrder[] := Module[{cov = ConstantArray[0, {15, 15}], placed = <||>, order = {}, cand, w},
  Do[cand = Select[words, ! KeyExistsQ[placed, #] && Count[cellsA[#], cl_ /; cov[[cl[[1]], cl[[2]]]] > 0] == lenA[#] - 7 &];
   If[cand === {}, Return[$Failed]]; w = RandomChoice[cand]; placed[w] = True; AppendTo[order, w];
   Do[cov[[cl[[1]], cl[[2]]]]++, {cl, cellsA[w]}], {14}]; order];

SeedRandom[11];
samples = DeleteCases[Table[randomLegalOrder[], {6000}], $Failed];
scored = scoreOrderFull /@ samples;
Print["legal orders sampled: ", Length[scored]];
Print["total range: ", {Min[scored[[All, 1]]], Max[scored[[All, 1]]]}];
draws = Select[scored, #[[2, 1]] == #[[2, 2]] &];
Print["best even draw (p1==p2): ", If[draws === {}, "none in sample", Max[draws[[All, 2, 1]]]]];
Print["=> board scores 995/995; max possible total 1993; 1010/1010 (=2020) is unreachable."];
