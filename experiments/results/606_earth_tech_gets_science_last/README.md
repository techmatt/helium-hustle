# 606: Earth Tech gets its science last

Rules revision 269 against main at 9c0ea547 (268). The rule: [earth_tech.md](../../../docs/rules/earth_tech.md) and
[the ruling](../../../docs/rulings/earth-tech.md), *The funnel*. No number was tuned.

- **Browser check:** [check.mjs](check.mjs), against a `vite preview`.
- **Tables:** [read.py](read.py); everything else with `python scripts/farm_pair.py base=F rule=F new=F`.

## The sides

Each cell is main's mean; then the paired difference (its SE) of **the rule** with the old sim players (772cfd9c); then
of **the rule and the new players** together (d903bed1). **Bold** is past 3 SE; 0 is the same game on every seed. The new
players changed two things that only work together: the slider stays open while a project owes science, and a project then
asks for the day's new science as well as what is saved. So nothing here splits those two.

## Nationalist

48 fresh seeds (8151-8198), timelines 1 to 3.

| Tier | T. | Earth Tech made | Rows | Science made, k | Research lines | Projects | Credits, k | Fleet strength | Waves won |
|---|---|---|---|---|---|---|---|---|---|
| skilled | 1 | 8,036; -30.3 (24.7); **+3,222 (348)** | 11.0; 0; +0.02 (0.02) | 47.6; -0.12 (0.21); **+3.75 (0.98)** | 57.1; +0.08 (0.20); -2.46 (0.82) | 7.58; 0; +0.12 (0.11) | 781; +2.93 (2.51); +7.20 (12.0) | 104; 0; +0.03 (1.04) | 0.00; 0; 0 |
| skilled | 2 | 5,114; -352 (218); +539 (190) | 11.8; -0.08 (0.07); -0.10 (0.09) | 60.6; +0.48 (0.49); +0.02 (0.43) | 46.5; -0.04 (0.19); -0.58 (0.24) | 16.6; +0.04 (0.18); -0.19 (0.19) | 1,221; +16.0 (11.0); -7.76 (9.85) | 211; -0.14 (1.86); -2.39 (1.94) | 2.52; +0.02 (0.08); +0.00 (0.10) |
| skilled | 3 | 4,653; +228 (367); +635 (349) | 14.0; 0; -0.02 (0.02) | 62.4; +1.44 (0.98); +0.92 (0.80) | 49.8; -0.29 (0.71); -1.00 (0.70) | 18.4; +0.08 (0.18); +0.27 (0.18) | 1,369; -0.47 (14.7); +8.04 (11.5) | 221; +1.08 (2.47); +1.84 (2.64) | 2.79; +0.02 (0.08); -0.12 (0.10) |
| medium | 1 | 12,448; -23.5 (12.5); **+3,572 (418)** | 11.0; 0; 0 | 50.9; +0.05 (0.05); +2.66 (0.89) | 56.7; +0.04 (0.03); **-2.83 (0.81)** | 6.56; 0; +0.10 (0.10) | 744; -0.09 (0.32); +19.3 (10.8) | 103; 0; +0.19 (1.14) | 0.00; 0; 0 |
| medium | 2 | 3,908; -0.30 (184); +402 (195) | 11.2; +0.10 (0.07); -0.02 (0.08) | 58.6; +0.23 (0.68); +0.16 (0.63) | 47.4; +0.02 (0.24); -0.69 (0.43) | 13.4; +0.35 (0.16); -0.12 (0.13) | 1,185; +11.8 (8.88); +19.6 (10.8) | 192; **+3.73 (1.18)**; +2.34 (1.33) | 2.10; +0.06 (0.08); -0.04 (0.05) |
| medium | 3 | 3,417; -408 (240); +331 (261) | 13.6; +0.08 (0.13); -0.35 (0.16) | 61.5; -0.20 (0.62); -0.13 (0.66) | 49.7; +0.00 (0.62); -0.08 (0.56) | 14.6; +0.08 (0.15); -0.17 (0.14) | 1,231; +0.85 (13.0); -13.3 (12.4) | 195; -0.44 (1.49); -0.59 (1.67) | 2.15; -0.04 (0.04); +0.00 (0.07) |
| casual | 1 | 33,414; 0; +1,654 (923) | 11.6; 0; +0.02 (0.10) | 65.6; 0; **-3.32 (1.07)** | 48.3; 0; **-4.71 (0.36)** | 5.12; 0; -0.06 (0.05) | 437; 0; -31.0 (11.0) | 91.6; 0; -0.82 (1.10) | 0.00; 0; 0 |
| casual | 2 | 23,123; +240 (397); +401 (613) | 12.0; 0; 0 | 61.9; -0.19 (0.53); -0.12 (0.74) | 38.1; -0.54 (0.30); -0.62 (0.32) | 7.96; -0.04 (0.09); +0.06 (0.10) | 602; -2.74 (3.02); -4.51 (5.32) | 139; -0.15 (1.31); -0.01 (1.60) | 0.96; -0.08 (0.05); +0.02 (0.06) |
| casual | 3 | 22,777; +68.7 (644); +245 (699) | 11.9; -0.08 (0.09); -0.10 (0.10) | 61.7; +0.45 (0.77); +1.20 (0.95) | 37.4; -0.06 (0.35); -0.06 (0.36) | 8.54; +0.00 (0.13); +0.00 (0.12) | 629; -11.4 (4.38); **-16.1 (4.74)** | 134; -2.17 (1.15); -1.41 (1.09) | 0.98; -0.15 (0.06); **-0.21 (0.07)** |

Past 3 SE beside the table's:

- the rule alone: nothing;
- with the new players: science sent to Earth (timeline 1: skilled +3.24k, medium +3.59k), launches (medium, timeline 1:
  +28.6, SE 8.6) and the launch bonus with it, science on research (casual, timeline 1: -4.14k, SE 0.41).

## Rationalist

48 fresh seeds (8199-8246), the same three sides.

| Tier | T. | Earth Tech made | Rows | Science made, k | Research lines | Projects | Credits, k | Fleet strength | Waves won |
|---|---|---|---|---|---|---|---|---|---|
| skilled | 1 | 27,319; +112 (247); **+4,992 (1,146)** | 12.0; 0; **+0.23 (0.07)** | 72.2; +0.09 (0.25); +2.93 (1.09) | 65.1; +0.08 (0.05); **-3.29 (0.85)** | 8.81; 0; +0.15 (0.08) | 1,099; -0.24 (1.49); **+54.8 (15.0)** | 110; -0.21 (0.21); +2.75 (1.60) | 0.00; 0; 0 |
| skilled | 2 | 18,200; +1,725 (1,306); +208 (1,385) | 11.9; -0.04 (0.08); +0.06 (0.05) | 73.8; +0.20 (1.30); +0.36 (1.55) | 51.4; -0.25 (0.35); -0.31 (0.36) | 15.4; +0.19 (0.28); +0.17 (0.33) | 1,377; +35.1 (23.6); +13.3 (31.3) | 184; +3.49 (2.42); +2.61 (2.86) | 1.71; -0.08 (0.08); -0.08 (0.09) |
| skilled | 3 | 27,504; -1,515 (1,692); -1,577 (1,817) | 13.1; -0.12 (0.21); -0.23 (0.23) | 82.2; +0.24 (1.88); -2.24 (1.65) | 51.5; +0.44 (0.47); -0.52 (0.41) | 17.7; -0.08 (0.38); -0.46 (0.40) | 1,600; +9.00 (42.0); -41.4 (34.5) | 199; -0.88 (4.13); -4.85 (4.04) | 1.90; -0.08 (0.12); -0.23 (0.10) |
| medium | 1 | 31,733; +223 (120); +4,543 (1,709) | 11.8; 0; **+0.21 (0.06)** | 74.7; +0.50 (0.23); +3.02 (1.71) | 63.8; +0.12 (0.07); **-3.56 (0.70)** | 7.56; 0; +0.21 (0.12) | 981; +3.05 (1.74); **+66.8 (20.4)** | 106; 0; +3.54 (1.35) | 0.00; 0; 0 |
| medium | 2 | 31,328; +356 (1,155); +1,442 (1,013) | 12.0; +0.02 (0.02); +0.02 (0.02) | 81.1; +0.38 (1.58); +0.25 (1.50) | 51.8; -0.38 (0.35); **-1.48 (0.48)** | 13.6; +0.04 (0.16); +0.31 (0.18) | 1,427; +4.57 (24.7); +10.8 (24.4) | 177; -1.13 (2.02); -0.40 (2.10) | 1.33; +0.04 (0.06); -0.10 (0.10) |
| medium | 3 | 37,791; +521 (1,154); +497 (959) | 12.5; +0.23 (0.13); -0.02 (0.18) | 88.3; +3.15 (2.04); +2.44 (1.72) | 51.6; +0.67 (0.46); +0.08 (0.50) | 14.7; +0.06 (0.18); -0.04 (0.19) | 1,558; +50.3 (31.2); +32.7 (27.8) | 180; +1.15 (1.92); +0.47 (2.25) | 1.23; -0.02 (0.09); -0.04 (0.10) |
| casual | 1 | 39,716; 0; +2,162 (887) | 11.8; 0; -0.15 (0.08) | 71.5; 0; -2.82 (1.05) | 48.2; 0; **-5.23 (0.33)** | 5.04; 0; -0.04 (0.03) | 450; 0; **-26.8 (7.76)** | 93.4; 0; -0.49 (0.68) | 0.00; 0; 0 |
| casual | 2 | 28,846; +108 (412); +1,114 (632) | 12.0; 0; 0 | 68.8; +0.75 (0.61); +1.08 (0.76) | 39.7; +0.31 (0.33); -0.54 (0.55) | 8.19; +0.02 (0.07); -0.17 (0.13) | 634; +2.86 (3.76); +7.76 (4.87) | 128; +0.26 (0.62); -1.20 (1.17) | 0.33; -0.04 (0.07); +0.08 (0.10) |
| casual | 3 | 28,740; -639 (689); +1,078 (846) | 12.0; 0; 0 | 69.2; -0.63 (0.85); +0.84 (0.89) | 39.9; +0.15 (0.36); -0.33 (0.45) | 8.31; +0.04 (0.11); +0.04 (0.11) | 642; +2.26 (4.64); +9.90 (5.02) | 118; +0.41 (1.03); +2.28 (1.18) | 0.15; -0.02 (0.06); +0.00 (0.07) |

Past 3 SE beside the table's:

- the rule alone: nothing;
- with the new players, all in timeline 1: skilled's Promotes, launches, launch bonus, science sent (+5.04k) and Insight
  (+1.80k made) up; medium's Promotes, launch strength, mix and talent points up; casual's launches (-30.0), launch
  strength (-1.7) and science on research (-4.44k) down, its days with a Data Center short down too.

## Humanist

The same seeds, main against the rule with the old players only: past 3 SE only medium's unfinished ships
in timeline 2. The new players weren't read (the farm was stopped).

## What it says

- **The rule by itself changes almost nothing for these players.** Over three ideologies, two measures passed 3 SE, each in
  one cell (medium's Nationalist strength in timeline 2, +3.7, and medium's Humanist unfinished ships), about what chance gives over so many cells. The old players
  shut the slider whenever something needed science, so there was little for the rule to protect.
- **The new players send more in timeline 1 and buy fewer research lines there.** Research lines fall at every tier, in
  both ideologies read. In the Nationalist read those that go missing most are Shipping Efficiency (all tiers), Market Awareness (skilled and
  medium) and Panel Efficiency (casual). The likely reason, not isolated by an arm: the slider shut for a project also
  let science pile up, and dearer lines were bought from the pile.
- **Casual pays for it, the others don't.** Casual's timeline 1 credits fall about 6 to 7% in both reads (-31.0k, SE
  11.0; -26.8k, SE 7.8). Skilled and medium earn as much or more.
- From timeline 2 on the players are level with main, but for casual's Nationalist timeline 3: credits -16.1k (SE 4.7) and
  waves won -0.21 (SE 0.07). The rule alone already gave most of both there (-11.4k, -0.15, each under 3 SE), and
  Rationalist shows neither.
