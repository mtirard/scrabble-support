# Perfect drawn game — pinwheel_5 — common score **829**

A vanilla 2-player perfect game (m=14, K=7) whose two final scores are **equal**. Strict alternation: **P1** plays the odd plays (1,3,…,13), **P2** the even (2,4,…,14). P2 is the out-player and banks P1's 3 leftover rack point(s) (ADR-0009/0010).

- **final(P1) = 829**, **final(P2) = 826 + 3 rack bonus = 829** ⇒ **DRAW at 829**
- Board total 1658 = 2 × 829 (zero balance tax — the full board splits evenly)

### Final board
```
     0  1  2  3  4  5  6  7  8  9 10 11 12 13 14
 0   B  R  O  W  S  E  R  S  .  .  .  .  A  .  B
 1   .  .  .  .  y  .  .  .  .  .  .  .  U  .  O
 2   .  .  .  .  N  .  .  .  .  .  .  .  T  .  V
 3   .  .  .  .  A  .  .  m  .  .  .  .  O  .  I
 4   .  .  J  .  N  .  .  A  I  R  W  O  M  A  N
 5   .  .  I  .  O  .  .  C  .  .  .  .  A  .  E
 6   .  .  G  .  N  .  .  H  .  .  .  .  T  .  L
 7   L  .  G  .  S  Q  U  I  F  F  Y  .  E  .  Y
 8   I  .  E  .  .  U  .  S  .  .  C  .  .  .  .
 9   X  E  R  O  D  E  R  M  A  .  L  .  .  .  .
10   I  .  E  .  .  A  .  O  .  .  E  .  .  .  .
11   V  .  D  .  .  Z  .  .  .  .  E  .  .  .  .
12   I  .  .  .  T  I  T  T  U  P  P  E  D  .  .
13   A  .  .  .  .  E  .  .  .  .  E  .  .  .  .
14   L  .  .  .  .  R  .  H  A  N  D  K  N  I  T
```
_lowercase = blank tile (scores 0)._

### Schedule (legal alternating play order)

| # | player | word | dir | at (r,c) | score | P1 running | P2 running |
|--:|:------:|------|:---:|:--------:|------:|-----------:|-----------:|
| 1 | P1 | **SQUIFFY** | H | (7,4) | 100 | 100 | 0 |
| 2 | P2 | **MACHISMO** | V | (3,7) | 64 | 100 | 64 |
| 3 | P1 | **SYNANONS** | V | (0,4) | 64 | 164 | 64 |
| 4 | P2 | **YCLEEPED** | V | (7,10) | 82 | 164 | 146 |
| 5 | P1 | **BROWSERS** | H | (0,0) | 203 | 367 | 146 |
| 6 | P2 | **AIRWOMAN** | H | (4,7) | 76 | 367 | 222 |
| 7 | P1 | **HANDKNIT** | H | (14,7) | 239 | 606 | 222 |
| 8 | P2 | **BOVINELY** | V | (0,14) | 203 | 606 | 425 |
| 9 | P1 | **QUEAZIER** | V | (7,5) | 80 | 686 | 425 |
| 10 | P2 | **XERODERMA** | H | (9,0) | 71 | 686 | 496 |
| 11 | P1 | **AUTOMATE** | V | (0,12) | 72 | 758 | 496 |
| 12 | P2 | **LIXIVIAL** | V | (7,0) | 248 | 758 | 744 |
| 13 | P1 | **JIGGERED** | V | (4,2) | 71 | 829 | 744 |
| 14 | P2 | **TITTUPPED** | H | (12,4) | 82 | 829 | 826 |
| | P2 | _end-game rack bonus_ | | | 3 | 829 | 829 |

**final(P1) = 829 = final(P2) = 826 + 3 = 829.** Drawn game.
