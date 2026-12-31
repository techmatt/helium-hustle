# 613: 8,000-energy prices, the Treaty sells first, Buy Energy

48 fresh seeds (8639-8686), paired, Nationalist, timelines 1 to 3, every tier. Before: ea10f24f (revision 273's rules, plus
the recorder this read needs). After: b0b77345 (revision 274). The sim players are as they were, and nothing was tuned.
Tables: `python read.py DIR`. The browser check: `check.mjs`.

**What the read can't say.** The new prices, the Uplink's +1 a day (was +2) and the Treaty's order changed together, so no
difference here is credited to one of them. No career in any tier paid into the Power Export Treaty on either side, so the
Treaty's order is not in these numbers at all; the engine's tests and the browser check cover it.

## Findings

- **Every tier still finishes the Grant in every career.** One finishes it much later: casual in timeline 1, by 2,059 days (about
  5.6 years: late 2124 to mid 2130). Everywhere else it moves by at most 242 days.
- **The Uplink is finished much later, or not at all.** In timelines 2 and 3 it comes 7,400 to 12,300 days (20 to 34 years)
  later for skilled and casual. Casual finishes it in 31 of 48 careers in timeline 2 (was 48) and 34 in timeline 3 (was 43);
  skilled in 41 in timeline 3 (was 47). Medium all but never finished it before, and still doesn't.
- **Overflow still pays most of the Uplink:** 59 to 65% of its energy for skilled and 85 to 86% for casual (it was 77 to 100%). Of
  the Grant's it pays 39 to 55% for skilled, 39 to 62% for medium and 66 to 81% for casual. The price makes overflow slow;
  only the Treaty, or the player's own excess switch, stops it.
- **Credits and strength** move past 3 SE only for casual: timeline 1's credits -39k of 406k and strength -3.5 of 91, and timeline
  2's strength -5.3 of 138.
- **Earth Tech:** no tier's Earth Tech made, or rows reached, moves past 3 SE.

A day is a calendar day counted from 2100 (timelines 2 and 3 start at day 7,300; the arrival is day 36,500). Overflow is recorded
as each day begins, so a run's last day is missing (at most 50 energy a project) and counts under the rate. The energy columns are
the mean over the careers that finished the project. **Bold** is past 3 SE; brackets hold the SE.

## Laser Uplink

| Tier | Timeline | finished it, before / after | day finished (both did) | energy before: overflow / rate | energy after: overflow / rate |
|---|---|---|---|---|---|
| skilled | 1 | 47 of 48 / 47 of 48 | 29,612 -237 (793) | 1,977 / 22.5 | 4,693 / 3,307 |
| skilled | 2 | 48 of 48 / 48 of 48 | 19,202 +8,118 (1,143) | 1,579 / 421 | 5,193 / 2,807 |
| skilled | 3 | 47 of 48 / 41 of 48 | 18,628 +7,482 (925) | 1,536 / 464 | 4,997 / 3,003 |
| medium | 1 | 0 of 48 / 0 of 48 |  |  |  |
| medium | 2 | 1 of 48 / 0 of 48 |  | 1,461 / 539 |  |
| medium | 3 | 0 of 48 / 0 of 48 |  |  |  |
| casual | 1 | 2 of 48 / 1 of 48 |  | 2,000 / 0.00 | 6,839 / 1,161 |
| casual | 2 | 48 of 48 / 31 of 48 | 16,846 +12,268 (1,115) | 1,945 / 54.9 | 6,833 / 1,167 |
| casual | 3 | 43 of 48 / 34 of 48 | 20,918 +7,442 (987) | 1,961 / 39.3 | 6,886 / 1,114 |

## Foundation Grant

| Tier | Timeline | finished it, before / after | day finished (both did) | energy before: overflow / rate | energy after: overflow / rate |
|---|---|---|---|---|---|
| skilled | 1 | 48 of 48 / 48 of 48 | 8,917 +242 (134) | 1,718 / 2,282 | 3,123 / 4,877 |
| skilled | 2 | 48 of 48 / 48 of 48 | 8,449 +104 (26.1) | 1,853 / 2,147 | 4,396 / 3,604 |
| skilled | 3 | 48 of 48 / 48 of 48 | 8,382 +90.2 (27.4) | 2,061 / 1,939 | 4,393 / 3,607 |
| medium | 1 | 48 of 48 / 48 of 48 | 8,917 +242 (134) | 1,718 / 2,282 | 3,123 / 4,877 |
| medium | 2 | 48 of 48 / 48 of 48 | 8,747 -26.5 (44.0) | 2,428 / 1,572 | 4,968 / 3,032 |
| medium | 3 | 48 of 48 / 48 of 48 | 8,563 +155 (44.8) | 2,094 / 1,906 | 4,771 / 3,229 |
| casual | 1 | 48 of 48 / 48 of 48 | 9,063 +2,059 (248) | 3,047 / 953 | 5,298 / 2,702 |
| casual | 2 | 48 of 48 / 48 of 48 | 8,575 +148 (22.7) | 3,130 / 870 | 6,263 / 1,737 |
| casual | 3 | 48 of 48 / 48 of 48 | 8,580 +76.9 (23.0) | 3,222 / 778 | 6,474 / 1,526 |

## Credits, fleet and Earth Tech

| Tier | Timeline | credits k | strength | Earth Tech made | Earth Tech rows | rows: Industry | rows: Aerospace | rows: Society | rows: Fringe |
|---|---|---|---|---|---|---|---|---|---|
| skilled | 1 | 814 -13.0 (9.05) | 104 +0.65 (0.66) | 12,170 -1,047 (388) | 11.0 -0.02 (0.02) | 4.00 +0.00 (0.00) | 4.02 -0.02 (0.02) | 3.00 +0.00 (0.00) | 0.00 +0.00 (0.00) |
| skilled | 2 | 1,172 +33.4 (14.6) | 226 +2.65 (2.62) | 5,380 -140 (262) | 11.3 -0.15 (0.07) | 4.00 +0.00 (0.00) | 4.33 -0.15 (0.07) | 3.00 +0.00 (0.00) | 0.00 +0.00 (0.00) |
| skilled | 3 | 1,307 +11.3 (11.4) | 252 -0.64 (2.08) | 5,426 -578 (347) | 13.6 +0.15 (0.13) | 4.73 +0.08 (0.08) | 5.00 +0.00 (0.00) | 3.83 +0.06 (0.05) | 0.00 +0.00 (0.00) |
| medium | 1 | 758 +1.28 (8.42) | 103 +0.36 (0.84) | 16,387 -778 (404) | 11.0 -0.04 (0.03) | 4.00 +0.00 (0.00) | 4.04 -0.04 (0.03) | 3.00 +0.00 (0.00) | 0.00 +0.00 (0.00) |
| medium | 2 | 1,164 +0.67 (10.4) | 204 -0.82 (1.85) | 4,489 -228 (262) | 11.1 -0.06 (0.05) | 4.00 +0.00 (0.00) | 4.08 -0.06 (0.05) | 3.00 +0.00 (0.00) | 0.00 +0.00 (0.00) |
| medium | 3 | 1,210 +7.79 (10.6) | 217 -0.64 (1.38) | 3,543 +325 (285) | 13.0 -0.17 (0.18) | 4.29 -0.06 (0.09) | 4.98 -0.06 (0.05) | 3.69 -0.04 (0.09) | 0.00 +0.00 (0.00) |
| casual | 1 | **406 -39.2 (9.88)** | **90.8 -3.52 (0.97)** | 34,966 -2,871 (1,060) | 11.7 +0.04 (0.08) | 4.00 +0.00 (0.00) | 4.71 +0.04 (0.08) | 3.00 +0.00 (0.00) | 0.00 +0.00 (0.00) |
| casual | 2 | 585 -12.3 (5.23) | **138 -5.34 (1.53)** | 22,860 -250 (653) | 11.9 -0.29 (0.14) | 3.96 -0.17 (0.07) | 4.92 -0.12 (0.08) | 3.00 +0.00 (0.00) | 0.00 +0.00 (0.00) |
| casual | 3 | 607 +6.77 (6.33) | 137 -2.23 (2.28) | 23,014 +194 (547) | 11.8 +0.08 (0.08) | 3.94 +0.02 (0.04) | 4.88 +0.06 (0.05) | 3.00 +0.00 (0.00) | 0.00 +0.00 (0.00) |

## Every measure past 3 SE

| Tier | Timeline | Measure | before, difference (SE) |
|---|---|---|---|
| skilled | 2 | command credits k | 13.3 -1.18 (0.26) |
| skilled | 3 | command credits k | 13.7 -0.78 (0.22) |
| skilled | 3 | mix % | 94.2 -0.30 (0.08) |
| casual | 1 | credits k | 406 -39.2 (9.88) |
| casual | 1 | net credits k | 228 -23.7 (7.69) |
| casual | 1 | command credits k | 11.5 +0.42 (0.13) |
| casual | 1 | launches | 421 -42.5 (10.4) |
| casual | 1 | strength | 90.8 -3.52 (0.97) |
| casual | 1 | strength: launches and Drydocks | 29.3 -3.10 (0.67) |
| casual | 1 | launch bonus | 1.53 -0.05 (0.01) |
| casual | 1 | alert % | 77.2 -0.70 (0.14) |
| casual | 1 | Insight kept | 11,165 -1,401 (310) |
| casual | 1 | Insight made | 11,165 -1,401 (310) |
| casual | 1 | days a building was short | 3,425 -608 (136) |
| casual | 1 | days a Data Center was short | 32.1 -7.40 (1.64) |
| casual | 1 | Introspect processors | 0.95 -0.01 (0.00) |
| casual | 2 | command credits k | 22.2 -2.55 (0.45) |
| casual | 2 | strength | 138 -5.34 (1.53) |
| casual | 2 | strength: Earth's yards | 68.9 -2.11 (0.57) |
| casual | 2 | strength: launches and Drydocks | 42.3 -1.57 (0.51) |
| casual | 2 | projects completed | 8.35 -0.50 (0.12) |
| casual | 2 | talent points at the peak | 7.69 -0.31 (0.09) |
| casual | 3 | command credits k | 22.4 -2.12 (0.43) |
