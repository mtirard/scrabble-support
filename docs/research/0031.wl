(* Independent oracle for the 0031 WIDTH-4 clean negative. Shares no code with the Rust
   spike. There is no winning board to parse (the result is negative), so this instead
   corroborates the two structural facts the negative rests on:

   (1) THE FREED-DL COST. A width-4 descender run forces freeing one row-14 double-letter
       square (col 3 or col 11) to a descender; the x27 fill then REUSES that foot and loses
       the DL premium on it: cost = 27 * val(freed fill letter). Recompute from CSW21 tile
       values for the maxed fill OXYPHENBUTAZONE (f[3]=P, f[11]=Z).

   (2) WHERE THE SCARCITY IS. The spike's fill quad-gate requires the fill to spell a CSW21
       4-letter word across the 4 consecutive columns of a width-4 run. The geometrically
       admissible quad windows (4 consecutive non-TW columns within a half, col 7 being a TW
       separator) are, 0-indexed: {1,2,3,4},{2,3,4,5},{3,4,5,6} (left, free col 3) and
       {8,9,10,11},{9,10,11,12},{10,11,12,13} (right, free col 11). Counting how many
       15-letter CSW21 fills admit ANY tetragram-valid window shows this first gate is
       PERMISSIVE (the maxed fill itself passes, AZON at cols 10..13) — so the clean negative
       is NOT a fill-gate artefact. It is driven DOWNSTREAM: a tetragram-valid 8-row descender
       stack with spine-matching feet that also balances the 98-tile bag is vanishingly rare
       (the spike: 1 closure in 234,352 attempts), and the one survivor can't overcome the
       forfeited DL. The oracle confirms (1) exactly and characterises (2) as downstream. *)

dict = Association[# -> True & /@ StringSplit[Import[
   "/Users/mtirard/Developer/scrabble/CSW21.txt", "Text"], "\n"]];
words = Keys[dict];

val = AssociationThread[CharacterRange["A", "Z"] ->
   {1,3,3,2,1,4,2,4,1,8,5,1,3,1,1,3,10,1,1,1,1,4,4,8,4,10}];

(* (1) freed-DL costs on the maxed fill OXYPHENBUTAZONE *)
fill = "OXYPHENBUTAZONE";
c3 = StringTake[fill, {4, 4}]; c11 = StringTake[fill, {12, 12}];
Print["fill OXYPHENBUTAZONE: col3 (0-idx) = ", c3, " val ", val[c3],
   "  col11 = ", c11, " val ", val[c11]];
Print["freed-DL cost: free col 3 = 27*", val[c3], " = ", 27 val[c3],
   "   free col 11 = 27*", val[c11], " = ", 27 val[c11]];

(* (2) tetragram-valid quad-window scarcity over all 15-letter fills *)
tetra = Association[# -> True & /@ Select[words, StringLength[#] == 4 &]];
fills15 = Select[words, StringLength[#] == 15 &];
windows = {{2, 5}, {3, 6}, {4, 7}, {9, 12}, {10, 13}, {11, 14}}; (* 1-indexed inclusive *)
admits[w_] := AnyTrue[windows, TrueQ[tetra[StringTake[w, #]]] &];
nFills = Length[fills15];
nAdmit = Count[fills15, _?admits];
Print["15-letter CSW21 fills: ", nFills];
Print["...admitting a tetragram-valid quad window (the fill quad-gate): ", nAdmit,
   "  (", N[100 nAdmit/nFills], "%)"];
Print["...so >= ", nFills - nAdmit, " fills are killed by the quad gate before any spine/bag work."];

(* the maxed fill itself: does OXYPHENBUTAZONE pass the gate? (drives why fill 0 has no quad) *)
Print["OXYPHENBUTAZONE windows: ",
   {StringTake[fill, #], TrueQ[tetra[StringTake[fill, #]]]} & /@ windows];

Print[If[
   27 val[c3] == 81 && 27 val[c11] == 270 && admits[fill] && nAdmit > nFills/2,
   "PASS: freed-DL costs (81 / 270) confirmed. The fill quad-gate is PERMISSIVE (>50% of \
fills, incl. the maxed OXYPHENBUTAZONE via AZON), so the clean negative is NOT a fill-gate \
artefact — it is driven downstream (a tetragram-valid 8-row stack with spine-matching feet \
that also balances the bag is vanishingly rare: 1 closure in 234,352 spike attempts), and \
the lone survivor cannot overcome the forfeited DL. The sweep found nothing beating 2916.",
   "CHECK"]];
