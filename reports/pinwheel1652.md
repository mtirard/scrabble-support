## Support #1  —  m=14, 3 loops (cyclomatic)

- **Optimized score: 1652**  (feasibility realisation: 1652; geometry upper-bound: 2299)
- Sum of per-play scores: 1652

### Final board

```
    0  1  2  3  4  5  6  7  8  9 10 11 12 13 14
 0  Q  U  I  R  K  I  L  Y  .  .  .  .  .  .  G
 1  .  .  .  .  N  .  .  .  .  .  .  .  .  .  O
 2  .  .  .  .  O  .  .  .  .  .  .  .  B  .  N
 3  .  .  .  .  C  .  .  T  .  .  .  .  U  .  D
 4  .  .  .  .  K  .  .  O  P  T  A  T  I  V  E
 5  .  .  .  .  O  .  .  W  .  .  .  .  L  .  L
 6  .  .  G  .  F  .  .  N  .  .  .  .  D  .  A
 7  V  .  E  .  F  R  E  S  H  E  D  .  O  .  Y
 8  I  .  N  .  .  E  .  H  .  .  I  .  U  .  .
 9  R  .  T  .  .  A  .  I  .  .  S  .  T  .  .
10  A  Z  E  O  T  R  O  P  E  .  M  .  .  .  .
11  E  .  E  .  .  G  .  .  .  .  A  .  .  .  .
12  M  E  L  A  N  U  R  I  A  .  S  .  .  .  .
13  I  .  E  .  .  E  .  .  .  .  k  .  .  .  .
14  A  .  R  .  .  D  .  C  O  X  S  W  A  I  N
```
_lowercase = blank tile (scores 0); '.' = empty cell._

### Plays (in turn order)

| # | word | dir | origin (r,c) | new | blanks | crossings | premiums | score |
|--:|------|:---:|:---:|--:|:--:|:--|:--|--:|
| 1 | **FRESHED** | H | (7,4) | 7 | — | — | DW×1 | 78 |
| 2 | **TOWNSHIP** | V | (3,7) | 7 | — | @5→T1 | DL×1 | 67 |
| 3 | **KNOCKOFF** | V | (0,4) | 7 | 0 | @8→T1 | DW×1 | 88 |
| 4 | **DISMASKS** | V | (7,10) | 7 | 6 | @1→T1 | DW×1 | 70 |
| 5 | **OPTATIVE** | H | (4,7) | 7 | — | @1→T2 | DW×1 | 76 |
| 6 | **QUIRKILY** | H | (0,0) | 7 | — | @5→T3 | TW×2 DL×1 | 275 |
| 7 | **GONDELAY** | V | (0,14) | 7 | — | @5→T5 | TW×2 DL×1 | 185 |
| 8 | **COXSWAIN** | H | (14,7) | 7 | — | @4→T4 | TW×2 DL×1 | 266 |
| 9 | **REARGUED** | V | (7,5) | 7 | — | @1→T1 | TL×2 | 64 |
| 10 | **AZEOTROPE** | H | (10,0) | 7 | — | @6→T9 @8→T2 | DW×1 | 90 |
| 11 | **VIRAEMIA** | V | (7,0) | 7 | — | @4→T10 | TW×2 DL×1 | 176 |
| 12 | **BUILDOUT** | V | (2,12) | 7 | — | @3→T5 | DW×1 DL×2 | 78 |
| 13 | **MELANURIA** | H | (12,0) | 7 | — | @1→T11 @6→T9 | DW×1 DL×2 | 76 |
| 14 | **GENTEELER** | V | (6,2) | 7 | — | @5→T10 @7→T13 | DL×2 | 63 |
|   |      |     |     |     |    |    | **total** | **1652** |

_crossings `@i→Tj` = this word's position i reuses turn j's tile._
