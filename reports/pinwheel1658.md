## Support #5  —  m=14, 2 loops (cyclomatic)

- **Optimized score: 1658**  (feasibility realisation: 1627; geometry upper-bound: 2280)
- Sum of per-play scores: 1658

### Final board

```
    0  1  2  3  4  5  6  7  8  9 10 11 12 13 14
 0  B  R  O  W  S  E  R  S  .  .  .  .  A  .  B
 1  .  .  .  .  Y  .  .  .  .  .  .  .  U  .  O
 2  .  .  .  .  N  .  .  .  .  .  .  .  T  .  V
 3  .  .  .  .  A  .  .  M  .  .  .  .  O  .  I
 4  .  .  J  .  N  .  .  A  I  R  W  O  M  A  N
 5  .  .  I  .  O  .  .  C  .  .  .  .  A  .  E
 6  .  .  G  .  N  .  .  H  .  .  .  .  T  .  L
 7  L  .  G  .  S  Q  U  I  F  F  Y  .  E  .  Y
 8  I  .  E  .  .  U  .  S  .  .  C  .  .  .  .
 9  X  E  R  O  D  E  R  M  A  .  L  .  .  .  .
10  I  .  E  .  .  A  .  O  .  .  E  .  .  .  .
11  V  .  D  .  .  Z  .  .  .  .  E  .  .  .  .
12  I  .  .  .  T  I  T  T  U  P  P  E  D  .  .
13  A  .  .  .  .  E  .  .  .  .  E  .  .  .  .
14  L  .  .  .  .  R  .  H  A  N  D  K  N  I  T
```
_lowercase = blank tile (scores 0); '.' = empty cell._

### Plays (in turn order)

| # | word | dir | origin (r,c) | new | blanks | crossings | premiums | score |
|--:|------|:---:|:---:|--:|:--:|:--|:--|--:|
| 1 | **SQUIFFY** | H | (7,4) | 7 | 6 | — | DW×1 | 92 |
| 2 | **MACHISMO** | V | (3,7) | 7 | 6 | @5→T1 | DL×1 | 67 |
| 3 | **SYNANONS** | V | (0,4) | 7 | — | @8→T1 | DW×1 | 72 |
| 4 | **YCLEEPED** | V | (7,10) | 7 | — | @1→T1 | DW×1 | 82 |
| 5 | **AIRWOMAN** | H | (4,7) | 7 | — | @1→T2 | DW×1 | 76 |
| 6 | **BROWSERS** | H | (0,0) | 7 | — | @5→T3 | TW×2 DL×1 | 203 |
| 7 | **BOVINELY** | V | (0,14) | 7 | — | @5→T5 | TW×2 DL×1 | 203 |
| 8 | **HANDKNIT** | H | (14,7) | 7 | — | @4→T4 | TW×2 DL×1 | 239 |
| 9 | **QUEAZIER** | V | (7,5) | 7 | — | @1→T1 | TL×2 | 80 |
| 10 | **AUTOMATE** | V | (0,12) | 7 | — | @5→T5 | DW×1 DL×1 | 72 |
| 11 | **XERODERMA** | H | (9,0) | 7 | — | @6→T9 @8→T2 | TL×1 | 71 |
| 12 | **LIXIVIAL** | V | (7,0) | 7 | — | @3→T11 | TW×2 DL×1 | 248 |
| 13 | **TITTUPPED** | H | (12,4) | 7 | — | @2→T9 @7→T4 | DW×1 DL×2 | 82 |
| 14 | **JIGGERED** | V | (4,2) | 7 | — | @6→T11 | DL×2 | 71 |
|   |      |     |     |     |    |    | **total** | **1658** |

_crossings `@i→Tj` = this word's position i reuses turn j's tile._
