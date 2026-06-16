(* 0027 Step 1 — feasibility + value triage for a 3-wide descender TRIPLE.
   Decisive question: among 15-letter fills passing the row-0 TRIGRAM gate at the
   triple columns (and the pair bigram gate at cols 1,2), what is the best
   generalized fill_play_ub?  Compare to the 0026 champion fill VENTRILOQUIZING=1346.
   Independent of the Rust code. *)

words = Import["/Users/mtirard/Developer/scrabble/CSW21.txt", "Lines"];
byLen = GroupBy[words, StringLength];
w2 = byLen[2]; w3 = byLen[3]; w15 = byLen[15];
trig = Association[Thread[w3 -> True]];
big  = Association[Thread[w2 -> True]];

(* Scrabble tile values and standard-bag counts, A..Z *)
val = <|"A"->1,"B"->3,"C"->3,"D"->2,"E"->1,"F"->4,"G"->2,"H"->4,"I"->1,"J"->8,
        "K"->5,"L"->1,"M"->3,"N"->1,"O"->1,"P"->3,"Q"->10,"R"->1,"S"->1,"T"->1,
        "U"->1,"V"->4,"W"->4,"X"->8,"Y"->4,"Z"->10|>;
bag = <|"A"->9,"B"->2,"C"->2,"D"->4,"E"->12,"F"->2,"G"->3,"H"->2,"I"->9,"J"->1,
        "K"->1,"L"->4,"M"->2,"N"->6,"O"->8,"P"->2,"Q"->1,"R"->6,"S"->4,"T"->6,
        "U"->4,"V"->2,"W"->2,"X"->1,"Y"->2,"Z"->1|>;

(* generalized fill_play_ub: both DLs (cols 3,11 0-indexed -> chars 4,12) fill-new *)
fillUB[f_] := Module[{c = Characters[f], sum, base, cnt, forced},
  sum = Total[val /@ c];
  base = 27 (sum + val[c[[4]]] + val[c[[12]]]);  (* 0-idx 3,11 -> 1-idx 4,12 *)
  cnt = Counts[c];
  forced = Total[KeyValueMap[Function[{l, n}, Max[0, n - bag[l]] 27 val[l]], cnt]];
  base - forced + 50];

(* gates (0-indexed columns -> 1-indexed chars): pair (1,2)->chars 2,3 *)
bigOK[f_] := Module[{c = Characters[f]}, TrueQ@big[c[[2]] <> c[[3]]]];
(* triple {4,5,6}->chars 5,6,7 *)
trigLeft[f_]  := Module[{c = Characters[f]}, TrueQ@trig[c[[5]] <> c[[6]] <> c[[7]]]];
(* triple {8,9,10}->chars 9,10,11 *)
trigRight[f_] := Module[{c = Characters[f]}, TrueQ@trig[c[[9]] <> c[[10]] <> c[[11]]]];

ubAll = SortBy[{#, fillUB[#]} & /@ w15, -Last[#] &];
Print["total 15-letter fills: ", Length[w15]];
Print["top fill by UB (no gate): ", ubAll[[1]]];
Print["VENTRILOQUIZING UB = ", fillUB["VENTRILOQUIZING"], "  (champion realised 1346)"];
Print["DEMYTHOLOGIZING UB = ", fillUB["DEMYTHOLOGIZING"]];

(* Left-triple {4,5,6}: pair gate + trigram gate *)
left = Select[ubAll, bigOK[#[[1]]] && trigLeft[#[[1]]] &];
Print["\n== LEFT triple {4,5,6}: fills passing pair(1,2) bigram + trigram gate =="];
Print["count: ", Length[left]];
Print["top 15 by UB:"]; Print /@ Take[left, UpTo[15]];

(* Right-triple {8,9,10}: pair gate + trigram gate *)
right = Select[ubAll, bigOK[#[[1]]] && trigRight[#[[1]]] &];
Print["\n== RIGHT triple {8,9,10}: fills passing pair(1,2) bigram + trigram gate =="];
Print["count: ", Length[right]];
Print["top 15 by UB:"]; Print /@ Take[right, UpTo[15]];

(* For reference: best gated fill UB vs the 1346 the champion realises *)
Print["\nbest LEFT-gated fill UB:  ", left[[1]]];
Print["best RIGHT-gated fill UB: ", right[[1]]];
