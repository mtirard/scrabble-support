## Support #128  —  m=14, 5 loops (cyclomatic)

- **Optimized score: 1478**  (feasibility realisation: 1478; geometry upper-bound: 1952)
- Sum of per-play scores: 1478

### Final board

```
    0  1  2  3  4  5  6  7  8  9 10 11 12 13 14
 0  .  .  .  .  .  .  .  Z  O  O  P  H  O  R  I
 1  .  .  P  .  .  .  .  .  .  .  A  .  .  .  .
 2  O  f  F  c  A  S  T  S  .  .  I  .  .  .  .
 3  .  .  E  .  .  .  .  .  M  .  R  .  .  .  .
 4  .  .  N  .  .  .  .  .  U  .  W  .  .  .  .
 5  .  A  N  T  H  E  R  A  L  .  I  .  .  .  .
 6  .  .  I  .  U  .  E  .  T  .  S  .  .  Q  .
 7  V  .  N  .  C  E  D  R  I  N  E  .  .  U  .
 8  A  .  G  .  K  .  E  .  J  .  .  .  .  A  .
 9  G  .  .  .  L  .  F  L  U  I  D  I  T  Y  .
10  A  .  .  .  E  .  E  .  G  .  .  .  .  S  .
11  B  .  .  .  B  E  C  L  A  M  O  R  .  I  .
12  O  .  .  .  O  .  T  .  T  .  .  .  .  D  .
13  N  .  .  .  N  .  .  .  E  .  .  .  .  E  .
14  D  R  I  V  E  W  A  Y  .  .  .  .  .  .  .
```
_lowercase = blank tile (scores 0); '.' = empty cell._

### Plays (in turn order)

| # | word | dir | origin (r,c) | new | blanks | crossings | premiums | score |
|--:|------|:---:|:---:|--:|:--:|:--|:--|--:|
| 1 | **CEDRINE** | H | (7,4) | 7 | — | — | DW×1 | 70 |
| 2 | **REDEFECT** | V | (5,6) | 7 | — | @3→T1 | DL×3 | 67 |
| 3 | **BECLAMOR** | H | (11,4) | 7 | — | @3→T2 | DW×1 DL×1 | 80 |
| 4 | **ANTHERAL** | H | (5,1) | 7 | — | @6→T2 | TL×2 | 65 |
| 5 | **PFENNING** | V | (1,2) | 7 | — | @5→T4 | DW×1 DL×2 | 84 |
| 6 | **OFFCASTS** | H | (2,0) | 7 | 1,3 | @3→T5 | DL×1 | 60 |
| 7 | **FLUIDITY** | H | (9,6) | 7 | — | @1→T2 | TL×2 | 75 |
| 8 | **QUAYSIDE** | V | (6,13) | 7 | — | @4→T7 | DW×1 | 92 |
| 9 | **PAIRWISE** | V | (0,10) | 7 | — | @8→T1 | DW×1 | 76 |
| 10 | **ZOOPHORI** | H | (0,7) | 7 | — | @4→T9 | TW×2 DL×1 | 284 |
| 11 | **HUCKLEBONE** | V | (5,4) | 7 | — | @1→T4 @3→T1 @7→T3 | DW×1 | 92 |
| 12 | **DRIVEWAY** | H | (14,0) | 7 | — | @5→T11 | TW×2 DL×1 | 248 |
| 13 | **VAGABOND** | V | (7,0) | 7 | — | @8→T12 | TW×1 DL×1 | 104 |
| 14 | **MULTIJUGATE** | V | (3,8) | 7 | — | @3→T4 @5→T1 @7→T7 @9→T3 | DL×3 | 81 |
|   |      |     |     |     |    |    | **total** | **1478** |

_crossings `@i→Tj` = this word's position i reuses turn j's tile._
