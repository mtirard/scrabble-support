(* Research 0035 — score the REAL decomposition. The opener is YOHIMBE (7 tiles,
   through centre); its S is deferred and laid later by CALOTTES, whose play then
   scores the full YOHIMBES as a cross-word. Every other turn = its maximal word.
   Searches blank placement (1 A-cell + 1 S-cell) for the max, reports split.
   Run: wolframscript -file docs/research/0035.wl *)

words = {"HALFBEAK","AEPYORNIS","CALOTTES","OXAZEPAM","ANERGIA","YOHIMBES",
  "ABORIGINE","LIFTGATES","ADENOSINE","OLDSQUAW","LIGASES","TROUVEUR","REDINGOTE","VERJUICE"};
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

(* the real video play order *)
order = StringTrim /@ Select[StringSplit[Import["reports/youtube_play_order.md","Text"],"\n"], #=!="" &];

(* per-turn cell set: maximal word cells, EXCEPT the opener YOHIMBES drops its S
   at (8,11) — that tile is laid later, on CALOTTES's turn, completing YOHIMBES. *)
playCells[w_] := If[w == "YOHIMBES", DeleteCases[cellsOf[w], {8, 11}], cellsOf[w]];

scoreOrder[order_, blanks_] := Module[{F = ConstantArray[0, {15, 15}], tot = 0, p = {0,0}, k = 0, log = {}},
  tileVal[r_, c_] := If[MemberQ[blanks, {r, c}], 0, val[grid[{r, c}]]];
  Do[Module[{cells = playCells[w], dir = dirA = geomA[w][[1]], new, lsum = 0, wm = 1, cross = 0, sc, nnew, fullcells},
     (* main word = full contiguous line through these new cells incl. any reused tiles *)
     fullcells = cellsOf[w];
     new = Select[cells, F[[#[[1]], #[[2]]]] == 0 &]; nnew = Length[new];
     (* score the main word over its full extent that is on the board after this play *)
     Module[{line = Select[fullcells, (F[[#[[1]], #[[2]]]] == 1) || MemberQ[new, #] &]},
       Do[Module[{rr = cl[[1]], cc = cl[[2]], lv, pc}, lv = tileVal[rr, cc]; pc = P[[rr, cc]];
          If[MemberQ[new, {rr,cc}], Switch[pc, "d", lv *= 2, "t", lv *= 3, "D", wm *= 2, "T", wm *= 3]];
          lsum += lv], {cl, line}]];
     Do[Module[{rr = nc[[1]], cc = nc[[2]], a, b, cm = 1, cs = 0, kk, lv2, pc2},
        If[dir == "H",
          a = rr; While[a > 1 && F[[a-1, cc]] == 1, a--]; b = rr; While[b < 15 && F[[b+1, cc]] == 1, b++];
          If[b > a, Do[lv2 = tileVal[kk, cc]; pc2 = P[[kk, cc]];
             If[kk == rr, Switch[pc2, "d", lv2 *= 2, "t", lv2 *= 3, "D", cm *= 2, "T", cm *= 3]]; cs += lv2, {kk, a, b}]; cross += cs*cm],
          a = cc; While[a > 1 && F[[rr, a-1]] == 1, a--]; b = cc; While[b < 15 && F[[rr, b+1]] == 1, b++];
          If[b > a, Do[lv2 = tileVal[rr, kk]; pc2 = P[[rr, kk]];
             If[kk == cc, Switch[pc2, "d", lv2 *= 2, "t", lv2 *= 3, "D", cm *= 2, "T", cm *= 3]]; cs += lv2, {kk, a, b}]; cross += cs*cm]]], {nc, new}];
     sc = lsum*wm + cross + If[nnew == 7, 50, 0];
     tot += sc; k++; p[[Mod[k-1,2]+1]] += sc;
     AppendTo[log, {k, w, nnew, lsum*wm, cross, If[nnew==7,50,0], sc}];
     Do[F[[cl[[1]], cl[[2]]]] = 1, {cl, new}]], {w, order}];
  {tot, p, log}];

(* candidate blank cells: all A positions and all S positions on the board *)
aCells = Select[Keys[grid], grid[#] == "A" &];
sCells = Select[Keys[grid], grid[#] == "S" &];
best = -1; bestlog = {}; bestbl = {}; bestp = {};
Do[Module[{r}, r = scoreOrder[order, {ac, sc}];
   If[r[[1]] > best, best = r[[1]]; bestp = r[[2]]; bestlog = r[[3]]; bestbl = {ac, sc}]],
  {ac, aCells}, {sc, sCells}];
Print["A-cells: ", aCells];
Print["S-cells: ", sCells];
Print[];
Print["=== best blank placement: a@", bestbl[[1]], " s@", bestbl[[2]], " ==="];
Do[Print[StringPadLeft[ToString[r[[1]]],2],"  ",StringPadRight[r[[2]],10]," new=",r[[3]],"  ",r[[4]]], {r, bestlog}];
Print["TOTAL = ", best, "   P1(odd) = ", bestp[[1]], "   P2(even) = ", bestp[[2]]];
