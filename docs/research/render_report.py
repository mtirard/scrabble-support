#!/usr/bin/env python3
"""Render a support report JSON (from `supports --report-json`) as markdown:
a final board grid + a per-play table. Usage: render_report.py <report.json>"""
import json, sys

r = json.load(open(sys.argv[1]))
board = r["board"]
n = r["n"]
turns = r["turns"]
play_sum = sum(t["score"] for t in turns)

print(f"## Support #{r['seed_index']}  —  m={r['m']}, {r['cyclomatic']} loops "
      f"(cyclomatic)\n")
print(f"- **Optimized score: {r['optimized_score']}**  "
      f"(feasibility realisation: {r['feasibility_score']}; "
      f"geometry upper-bound: {r['upper_bound']})")
print(f"- Sum of per-play scores: {play_sum}"
      + ("" if play_sum == r["optimized_score"] else "  ⚠ mismatch") + "\n")

# Board: monospace, column ruler, lowercase = blank tile, '.' = empty.
print("### Final board\n")
print("```")
print("   " + " ".join(f"{c:2d}" for c in range(n)))
for ri, row in enumerate(board):
    cells = " ".join(f"{ch if ch != '.' else ' .':>2}" for ch in row)
    print(f"{ri:2d} {cells}")
print("```")
print("_lowercase = blank tile (scores 0); '.' = empty cell._\n")

# Per-play table.
print("### Plays (in turn order)\n")
print("| # | word | dir | origin (r,c) | new | blanks | crossings | premiums | score |")
print("|--:|------|:---:|:---:|--:|:--:|:--|:--|--:|")
for t in turns:
    prem = " ".join(f"{k.upper()}×{t[k]}" for k in ("tw", "dw", "tl", "dl") if t[k])
    crosses = " ".join(f"@{o[0]}→T{o[1]}" for o in t["overlaps"]) or "—"
    blanks = ",".join(str(b) for b in t["blanks"]) or "—"
    print(f"| {t['id']} | **{t['word']}** | {t['dir']} | ({t['row']},{t['col']}) "
          f"| {t['new_tiles']} | {blanks} | {crosses} | {prem or '—'} | {t['score']} |")
print(f"|   |      |     |     |     |    |    | **total** | **{play_sum}** |")
print("\n_crossings `@i→Tj` = this word's position i reuses turn j's tile._")
