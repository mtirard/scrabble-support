(* Extract the 15x15 Scrabble grid from a Woogles board screenshot.

   Usage:
     wolframscript -file examples/extract_board.wl /path/to/board.png

   Geometry is calibrated from TextRecognize anchor boxes on the source image
   (OLDSQUAW col 1, REDINGOTE cols 4&12, OXAZEPAM col 15, VERJUICE row 15):
     col-c  center x = 28   + (c-1)*44.5     (image x, left origin)
     row-r  center y = 651.5 - (r-1)*44.43   (Wolfram y, BOTTOM origin)
   ImageTake uses TOP-origin rows, so y is flipped via the image height.

   For each cell we crop a ~half-cell box, decide tile-vs-empty by darkness
   (Woogles tiles are dark purple / orange; empty squares are pale), boost
   contrast (white glyph on dark tile -> black glyph on white), and recognize a
   single letter. Output: the 15-row board plus a per-cell confidence grid so
   low-confidence cells can be eyeballed against the screenshot. *)

args = $ScriptCommandLine;
path = If[Length[args] >= 2, args[[2]], Abort[]];
img = Import[path];
{w, h} = ImageDimensions[img];
Print["image: ", path, "  dims=", {w, h}];

x1 = 28.0; pitchX = 44.5;       (* col 1 center, column pitch *)
yTop1 = 651.5; pitchY = 44.43;  (* row 1 center (bottom-origin), row pitch *)
half = 19;                       (* half-cell crop, < half-pitch to avoid bleed *)

cellImage[r_, c_] := Module[{cx, cyBottom, cyTop},
  cx = x1 + (c - 1)*pitchX;
  cyBottom = yTop1 - (r - 1)*pitchY;
  cyTop = h - cyBottom;          (* flip to ImageTake's top-origin rows *)
  ImageTake[img,
    {Round[cyTop - half], Round[cyTop + half]},
    {Round[cx - half], Round[cx + half]}]];

(* Mean grayscale brightness of the cell; dark => a tile sits here. *)
brightness[ci_] := Mean[Flatten[ImageData[ColorConvert[ci, "Grayscale"]]]];

recognize[ci_] := Module[{g, b},
  g = ColorConvert[ImageResize[ci, 3*ImageDimensions[ci]], "Grayscale"];
  b = ColorNegate[Binarize[g]];  (* white glyph on dark -> black on white *)
  StringReplace[
    ToUpperCase@TextRecognize[b, "Character",
      Masking -> All, RecognitionPrior -> "TextContent",
      Method -> {"Language" -> "English"}],
    Except[CharacterRange["A", "Z"]] -> ""]];

grid = Table[
   Module[{ci, br, txt},
     ci = cellImage[r, c];
     br = brightness[ci];
     If[br > 0.62,                 (* pale => empty square *)
       {".", br, ""},
       txt = recognize[ci];
       {If[StringLength[txt] >= 1, StringTake[txt, 1], "?"], br, txt}]],
   {r, 1, 15}, {c, 1, 15}];

letters = Map[#[[1]] &, grid, {2}];
Print["\n=== BOARD (raw OCR; '?' = tile detected but unread) ==="];
Do[Print[Row[Riffle[letters[[r]], " "]]], {r, 1, 15}];

Print["\n=== ROWS as strings ==="];
Do[Print["\"", StringJoin[letters[[r]]], "\","], {r, 1, 15}];

Print["\n=== brightness grid (debug; <0.62 = tile) ==="];
Do[Print[Row[Riffle[Map[ToString[NumberForm[#[[2]], {3, 2}]] &, grid[[r]]], " "]]], {r, 1, 15}];
