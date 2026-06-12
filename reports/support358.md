<!-- Generated: supports 15 7 14 --crossing --samples 400 --seed 101 --only 358 --report-json --best-score --cap 300 | render_report.py. Top realized support in the research/0015 harvest (1490 > support128's 1478). -->

## Support #358  —  m=14, 5 loops (cyclomatic)

- **Optimized score: 1490**  (feasibility realisation: 1490; geometry upper-bound: 2003)
- Sum of per-play scores: 1490

### Final board

```
    0  1  2  3  4  5  6  7  8  9 10 11 12 13 14
 0  .  .  .  .  .  .  .  T  S  A  D  D  I  Q  S
 1  .  .  .  .  .  .  .  .  .  .  .  .  .  U  .
 2  .  .  .  .  .  .  .  .  .  .  .  .  .  I  .
 3  W  H  I  T  E  C  O  M  B  .  D  .  .  L  .
 4  A  .  .  .  N  .  .  .  O  .  E  .  .  L  .
 5  T  .  W  .  C  H  I  P  M  U  N  K  .  A  .
 6  E  .  A  .  R  .  .  .  B  .  I  .  .  J  .
 7  R  .  G  .  I  .  .  z  Y  z  Z  Y  V  A  .
 8  L  .  G  .  N  .  .  .  X  .  E  .  I  .  .
 9  O  .  O  .  A  .  .  .  E  .  N  .  T  .  .
10  G  E  N  T  L  E  N  E  S  S  E  .  I  .  .
11  .  .  E  .  .  .  .  .  .  .  D  .  A  .  .
12  A  I  R  P  R  O  O  F  .  .  .  .  T  .  .
13  .  .  .  .  .  .  .  .  .  .  .  .  O  .  .
14  .  .  .  .  .  .  .  F  A  V  O  U  R  E  R
```
_lowercase = blank tile (scores 0); '.' = empty cell._

### Plays (in turn order)

| # | word | dir | origin (r,c) | new | blanks | crossings | premiums | score |
|--:|------|:---:|:---:|--:|:--:|:--|:--|--:|
| 1 | **ZYZZYVA** | H | (7,7) | 7 | 0,2 | — | DW×1 DL×1 | 104 |
| 2 | **BOMBYXES** | V | (3,8) | 7 | — | @5→T1 | DL×2 | 85 |
| 3 | **QUILLAJA** | V | (0,13) | 7 | — | @8→T1 | DW×1 TL×1 | 102 |
| 4 | **CHIPMUNK** | H | (5,4) | 7 | — | @5→T2 | TL×2 | 81 |
| 5 | **ENCRINAL** | V | (3,4) | 7 | — | @3→T4 | DW×2 | 90 |
| 6 | **TSADDIQS** | H | (0,7) | 7 | — | @7→T3 | TW×2 DL×1 | 239 |
| 7 | **WHITECOMB** | H | (3,0) | 7 | — | @5→T5 @9→T2 | DW×1 DL×2 | 106 |
| 8 | **WATERLOG** | V | (3,0) | 7 | — | @1→T7 | TW×1 | 86 |
| 9 | **DENIZENED** | V | (3,10) | 7 | — | @3→T4 @5→T1 | DW×2 | 130 |
| 10 | **GENTLENESSE** | H | (10,0) | 7 | — | @1→T8 @5→T5 @9→T2 @11→T9 | — | 62 |
| 11 | **WAGGONER** | V | (5,2) | 7 | — | @6→T10 | DW×1 DL×2 | 82 |
| 12 | **VITIATOR** | V | (7,12) | 7 | — | @1→T1 | DW×1 DL×1 | 74 |
| 13 | **AIRPROOF** | H | (12,0) | 7 | — | @3→T11 | DL×1 | 64 |
| 14 | **FAVOURER** | H | (14,7) | 7 | — | @6→T12 | TW×2 DL×1 | 185 |
|   |      |     |     |     |    |    | **total** | **1490** |

_crossings `@i→Tj` = this word's position i reuses turn j's tile._
