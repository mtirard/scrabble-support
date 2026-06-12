## Support #0  —  m=14, 1 loops (cyclomatic)

- **Optimized score: 1607**  (feasibility realisation: 1586; geometry upper-bound: 2302)
- Sum of per-play scores: 1607

### Final board

```
    0  1  2  3  4  5  6  7  8  9 10 11 12 13 14
 0  D  E  A  D  B  E  A  T  .  .  .  .  .  .  J
 1  .  .  L  .  O  .  .  .  .  .  .  .  .  .  O
 2  .  .  I  .  O  .  .  .  .  .  .  .  Q  .  C
 3  .  .  G  .  M  .  .  A  .  .  .  .  U  .  O
 4  .  .  N  .  B  .  .  L  A  D  Y  K  I  N  S
 5  .  .  I  .  U  .  .  I  .  .  .  .  E  .  I
 6  .  .  N  .  R  .  .  Z  .  .  .  .  T  .  T
 7  W  .  G  .  B  R  E  A  M  E  D  .  I  .  Y
 8  I  .  .  .  .  U  .  R  .  .  E  .  V  .  .
 9  R  .  .  .  .  N  .  I  .  .  c  .  E  .  .
10  E  X  T  R  A  P  O  S  E  .  L  .  .  .  .
11  W  .  .  .  .  R  .  .  .  .  U  .  .  .  .
12  O  .  .  .  .  O  .  N  A  E  T  H  I  N  G
13  V  .  .  .  .  O  .  .  .  .  C  .  .  .  .
14  E  .  .  .  .  F  .  A  S  P  H  A  L  T  S
```
_lowercase = blank tile (scores 0); '.' = empty cell._

### Plays (in turn order)

| # | word | dir | origin (r,c) | new | blanks | crossings | premiums | score |
|--:|------|:---:|:---:|--:|:--:|:--|:--|--:|
| 1 | **BREAMED** | H | (7,4) | 7 | 0 | — | DW×1 | 68 |
| 2 | **ALIZARIS** | V | (3,7) | 7 | — | @5→T1 | DL×1 | 68 |
| 3 | **BOOMBURB** | V | (0,4) | 7 | — | @8→T1 | DW×1 | 82 |
| 4 | **DECLUTCH** | V | (7,10) | 7 | 2 | @1→T1 | DW×1 | 76 |
| 5 | **LADYKINS** | H | (4,7) | 7 | — | @1→T2 | DW×1 | 82 |
| 6 | **DEADBEAT** | H | (0,0) | 7 | — | @5→T3 | TW×2 DL×1 | 176 |
| 7 | **JOCOSITY** | V | (0,14) | 7 | — | @5→T5 | TW×2 DL×1 | 239 |
| 8 | **ASPHALTS** | H | (14,7) | 7 | — | @4→T4 | TW×2 DL×1 | 176 |
| 9 | **NAETHING** | H | (12,7) | 7 | — | @4→T4 | DW×1 DL×1 | 76 |
| 10 | **ALIGNING** | V | (0,2) | 7 | — | @1→T6 | DW×1 DL×1 | 72 |
| 11 | **QUIETIVE** | V | (2,12) | 7 | — | @3→T5 | DW×1 DL×2 | 100 |
| 12 | **RUNPROOF** | V | (7,5) | 7 | — | @1→T1 | TL×2 | 67 |
| 13 | **EXTRAPOSE** | H | (10,0) | 7 | — | @6→T12 @8→T2 | DW×1 | 86 |
| 14 | **WIREWOVE** | V | (7,0) | 7 | — | @4→T13 | TW×2 DL×1 | 239 |
|   |      |     |     |     |    |    | **total** | **1607** |

_crossings `@i→Tj` = this word's position i reuses turn j's tile._
