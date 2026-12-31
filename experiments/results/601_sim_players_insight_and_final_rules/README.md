# 601: the sim players learn Insight and the current rules

Rules unchanged (revision 265). The players: [generalist-insight.md](../../../docs/generalist-insight.md) and the pages it links. The old
players are main's at c2545193.

- **Insight is in order** in every timeline all three play: skilled makes 31,000 to 47,000 a timeline, medium 20,000 to 27,000, casual 11,000 to 14,000 (skilled
  made the least before, in every one of them).
- **It repays its cost.** Skilled's fleet is 135, 203, 226 and 224 (was 126, 171, 180, 185), medium's 133, 185, 196, 197 (was 133, 174, 190, 194), casual's about 105, then 132 to 136.
- **First wins:** skilled 14 careers of 48 in timeline 2 and 43 by timeline 4 (was 1); medium 25 by timeline 6 (was 13); casual none by 8.

## The read

48 fresh seeds (7863-7910), the same for old and new players, Nationalist, farmed as `hh-sim timelines --json`: skilled over 4 timelines,
medium 6, casual 8. "old → new", means; a star marks a paired difference past 3 SE. The old players were played under this item's tables, so
both sides hold every column. A career's timelines after its second win are left out: a later act cuts their calendar short. The tables:
`read.py`; what else moved: *Other measures*.

### Insight

Processors on Introspect are counted over the days it is open. Matt's ranges: skilled 2 to 3, medium 1 to 2, casual no more than medium.

| Tier | Timeline | Insight made | Kept | Paid to ATLAS | Processors on Introspect | Talent points | Artificial Cognition built, % |
|---|---|---|---|---|---|---|---|
| skilled | 1 | 14,528 → 30,605* | 5,598 → 21,441* | 8,929 → 9,164 | 0.94 → 2.11* | 5.10 → 8.00* | 100 → 100 |
| skilled | 2 | 14,319 → 47,392* | 7,333 → 28,356* | 6,986 → 19,036* | 0.76 → 2.14* | 6.06 → 9.00* | 0.00 → 95.8* |
| skilled | 3 | 13,615 → 43,422* | 6,474 → 23,961* | 7,141 → 19,461* | 0.75 → 2.13* | 6.04 → 9.15* | 0.00 → 91.7* |
| skilled | 4 | 12,906 → 43,742* | 6,450 → 24,241* | 6,456 → 19,500* | 0.72 → 2.15* | 6.14 → 9.22* | 0.00 → 94.6* |
| medium | 1 | 21,284 → 19,715* | 6,635 → 14,707* | 14,649 → 5,008* | 1.37 → 1.40 | 5.58 → 7.00* | 100 → 100 |
| medium | 2 | 20,954 → 25,489* | 7,650 → 18,851* | 13,305 → 6,639* | 1.07 → 1.35* | 6.02 → 8.00* | 0.00 → 0.00 |
| medium | 3 | 19,505 → 27,182* | 7,243 → 19,116* | 12,261 → 8,066* | 1.03 → 1.42* | 6.44 → 8.54* | 0.00 → 52.1* |
| medium | 4 | 21,251 → 26,303* | 7,700 → 18,235* | 13,552 → 8,069* | 1.12 → 1.42* | 6.71 → 8.67* | 0.00 → 52.1* |
| medium | 5 | 19,356 → 24,850* | 7,164 → 17,001* | 12,193 → 7,849* | 1.05 → 1.40* | 6.67 → 8.57* | 0.00 → 42.9* |
| medium | 6 | 19,105 → 22,352 | 7,307 → 15,477* | 11,798 → 6,875* | 1.06 → 1.36* | 6.80 → 8.53* | 0.00 → 22.5* |
| casual | 1 | 18,313 → 11,341* | 18,259 → 11,341* | 53.9 → 0.00 | 1.80 → 0.94* | 7.58 → 6.60* | 100 → 100 |
| casual | 2 | 23,558 → 14,172* | 21,928 → 14,172* | 1,630 → 0.00 | 1.65 → 0.92* | 8.71 → 7.83* | 0.00 → 0.00 |
| casual | 3 | 21,879 → 12,934* | 19,298 → 12,934* | 2,582 → 0.00* | 1.60 → 0.92* | 8.77 → 8.00* | 0.00 → 0.00 |
| casual | 4 | 20,705 → 12,825* | 18,506 → 12,825* | 2,199 → 0.00* | 1.53 → 0.92* | 8.79 → 8.00* | 0.00 → 0.00 |
| casual | 5 | 21,357 → 12,772* | 19,545 → 12,772* | 1,812 → 0.00* | 1.60 → 0.92* | 8.83 → 8.00* | 0.00 → 0.00 |
| casual | 6 | 21,250 → 12,920* | 17,754 → 12,920* | 3,497 → 0.00* | 1.57 → 0.92* | 8.69 → 8.00* | 0.00 → 0.00 |
| casual | 7 | 20,232 → 12,868* | 17,927 → 12,868* | 2,305 → 0.00* | 1.52 → 0.92* | 8.79 → 8.00* | 0.00 → 0.00 |
| casual | 8 | 20,457 → 12,809* | 16,281 → 12,809* | 4,176 → 0.00* | 1.54 → 0.92* | 8.62 → 8.00* | 0.00 → 0.00 |

### ATLAS, action by action

The new players' choices, a timeline's mean. "Cost" is what the player reckoned the action would take from the run with nothing paid, "price" the Insight
he asked for it at the player's worth of an Insight, both in credits, at the last look that settled it. Paying in full saves 90% of the cost, so "agree" is
the share paid with 90% of the cost above the price, or unpaid with it below. "Share met" is how much of the Insight asked was made
in time: what an action is given counts in proportion.

| Tier | Action | Timelines | Paid: actions, cost, price | share met | Unpaid: actions, cost, price | Agree |
|---|---|---|---|---|---|---|
| skilled | Land tax | 1 | 12.1, 1,907, 1,131 | 53% | 5.3, 1,062, 2,793 | 100.0% |
| skilled | Land tax | 2-4 | 21.2, 2,727, 1,513 | 59% | 7.3, 1,053, 2,133 | 100.0% |
| skilled | Grid disruption | 1 | 16.1, 4,930, 1,627 | 72% | 0.8, 672, 1,873 | 100.0% |
| skilled | Grid disruption | 2-4 | 25.5, 5,783, 1,705 | 64% | 2.5, 96, 1,342 | 100.0% |
| skilled | Lunar fracking | 1 | 4.6, 2,575, 1,004 | 19% | 11.8, 62, 1,788 | 99.6% |
| skilled | Lunar fracking | 2-4 | 18.5, 3,449, 1,486 | 30% | 9.4, 92, 2,008 | 99.7% |
| medium | Land tax | 1 | 10.2, 2,274, 1,537 | 25% | 7.2, 1,224, 3,334 | 100.0% |
| medium | Land tax | 2-6 | 19.3, 2,868, 1,786 | 23% | 8.8, 1,268, 2,768 | 100.0% |
| medium | Grid disruption | 1 | 15.4, 5,059, 2,030 | 45% | 1.7, 3,169, 4,012 | 100.0% |
| medium | Grid disruption | 2-6 | 25.2, 5,160, 2,133 | 39% | 2.5, 130, 1,511 | 100.0% |
| medium | Lunar fracking | 1 | 5.2, 2,714, 1,397 | 11% | 11.4, 123, 2,527 | 99.2% |
| medium | Lunar fracking | 2-6 | 6.7, 2,746, 1,476 | 9% | 20.8, 189, 2,241 | 99.7% |

Casual pays for none.

### Fleet strength in three columns

The fleet that met wave 1 and its three parts, which sum to it. The arrival often comes in a retirement's gap: ships the yards finished in it are split as the rest of theirs.
Timelines a career plays after its second win are left out, so skilled's fourth has 37 careers.

| Tier | Timeline | Careers | Fleet at wave 1 | The player's own ships | Earth's yards | What launches and Drydocks add |
|---|---|---|---|---|---|---|
| skilled | 1 | 48 | 126 → 135* | 18.8 → 28.3* | 65.2 → 65.2 | 42.5 → 41.1 |
| skilled | 2 | 48 | 171 → 203* | 48.7 → 71.3* | 65.0 → 67.3* | 57.6 → 64.1* |
| skilled | 3 | 48 | 180 → 226* | 49.0 → 83.2* | 66.1 → 70.4* | 65.1 → 72.8* |
| skilled | 4 | 37 | 185 → 224* | 50.6 → 83.1* | 67.2 → 68.8 | 67.0 → 72.5 |
| medium | 1 | 48 | 133 → 133 | 24.7 → 27.1 | 65.2 → 64.9 | 42.8 → 40.9* |
| medium | 2 | 48 | 174 → 185* | 48.2 → 58.0* | 66.2 → 66.9 | 59.9 → 59.9 |
| medium | 3 | 48 | 190 → 196* | 52.8 → 57.1* | 69.5 → 71.3* | 67.9 → 67.3 |
| medium | 4 | 48 | 194 → 197 | 54.9 → 57.2 | 71.0 → 71.9 | 67.9 → 68.0 |
| medium | 5 | 42 | 191 → 193 | 53.5 → 56.1 | 70.1 → 70.3 | 67.5 → 66.5 |
| medium | 6 | 40 | 187 → 186 | 52.7 → 54.4 | 68.5 → 67.8 | 65.4 → 63.9 |
| casual | 1 | 48 | 81.1 → 105* | 0.00 → 6.68* | 57.4 → 66.9* | 23.7 → 31.0* |
| casual | 2 | 48 | 130 → 133 | 16.3 → 19.2 | 71.4 → 69.3* | 42.1 → 44.0 |
| casual | 3 | 48 | 126 → 136* | 18.5 → 18.0 | 65.9 → 69.3* | 41.9 → 48.3* |
| casual | 4 | 48 | 129 → 133 | 18.0 → 17.1 | 66.7 → 68.4* | 43.9 → 47.7* |
| casual | 5 | 48 | 126 → 133* | 16.9 → 16.8 | 65.8 → 68.5* | 43.0 → 47.4* |
| casual | 6 | 48 | 129 → 132 | 19.2 → 16.3 | 66.2 → 68.1* | 44.0 → 47.9* |
| casual | 7 | 48 | 129 → 135* | 16.6 → 18.3 | 67.1 → 68.5* | 45.0 → 48.2* |
| casual | 8 | 48 | 129 → 134 | 18.2 → 17.2 | 66.5 → 68.4* | 44.8 → 48.2* |

### Credits, Dreams, Promotes, engines

| Tier | Timeline | Credits k | Earth Tech k | Dreams | Promotes | Engines at once | Runs |
|---|---|---|---|---|---|---|---|
| skilled | 1 | 648 → 655 | 11.5 → 8.34* | 36,942 → 24,831* | 7,974 → 6,871* | 4.88 → 3.08* | 5.00 → 5.00 |
| skilled | 2 | 1,016 → 1,180* | 4.41 → 4.85 | 42,109 → 39,188* | 10,650 → 10,183 | 5.81 → 6.27 | 4.83 → 4.31* |
| skilled | 3 | 1,105 → 1,370* | 2.88 → 5.82* | 44,634 → 39,913* | 11,551 → 10,951 | 6.25 → 7.38* | 4.77 → 4.08* |
| skilled | 4 | 1,128 → 1,368* | 3.25 → 6.02* | 45,666 → 38,385* | 11,397 → 11,021 | 6.59 → 7.22 | 4.68 → 4.11* |
| medium | 1 | 653 → 684* | 11.1 → 8.93* | 38,800 → 24,061* | 6,713 → 7,381* | 5.67 → 3.67* | 5.00 → 5.00 |
| medium | 2 | 1,058 → 1,182* | 4.67 → 4.16 | 46,011 → 39,832* | 9,923 → 10,772* | 5.79 → 5.92 | 4.35 → 4.00* |
| medium | 3 | 1,171 → 1,211 | 3.93 → 3.49 | 47,072 → 40,615* | 9,887 → 10,383 | 6.35 → 5.77* | 4.23 → 4.00* |
| medium | 4 | 1,206 → 1,223 | 3.48 → 3.53 | 48,784 → 41,664* | 10,358 → 10,449 | 6.46 → 6.02 | 4.06 → 4.02 |
| medium | 5 | 1,211 → 1,212 | 3.45 → 3.24 | 47,989 → 41,080* | 10,157 → 10,192 | 6.50 → 5.67* | 3.98 → 3.98 |
| medium | 6 | 1,177 → 1,178 | 3.46 → 3.91 | 48,116 → 39,175* | 9,652 → 10,001 | 6.40 → 5.70* | 3.98 → 3.95 |
| casual | 1 | 370 → 401* | 19.3 → 20.8 | 14,601 → 16,070 | 0.00 → 0.00 | 0.00 → 0.00 | 6.02 → 5.25* |
| casual | 2 | 590 → 602 | 23.5 → 22.0 | 22,013 → 22,259 | 0.00 → 0.00 | 0.00 → 0.00 | 5.38 → 4.96* |
| casual | 3 | 627 → 637 | 23.8 → 21.5 | 25,662 → 24,807 | 0.00 → 0.00 | 0.00 → 0.00 | 5.12 → 4.92* |
| casual | 4 | 643 → 638 | 25.0 → 21.1* | 27,186 → 24,032 | 0.00 → 0.00 | 0.00 → 0.00 | 5.08 → 4.92 |
| casual | 5 | 628 → 636 | 24.6 → 21.5* | 24,911 → 24,392 | 0.00 → 0.00 | 0.00 → 0.00 | 5.15 → 4.88* |
| casual | 6 | 647 → 644 | 23.8 → 20.7* | 26,344 → 24,578 | 0.00 → 0.00 | 0.00 → 0.00 | 5.02 → 4.94 |
| casual | 7 | 644 → 644 | 23.8 → 21.7* | 27,517 → 24,590 | 0.00 → 0.00 | 0.00 → 0.00 | 5.10 → 4.79* |
| casual | 8 | 649 → 646 | 25.5 → 21.7* | 27,669 → 24,680 | 0.00 → 0.00 | 0.00 → 0.00 | 5.12 → 4.96 |

### Each run

| Tier | Timeline | Run | Careers | Days | Dreams a day | Credits k | Earth Tech k | Promotes | Engines |
|---|---|---|---|---|---|---|---|---|---|
| skilled | 1 | 1 | 48 → 48 | 1,962 → 1,959 | 0.00 → 0.00 | 21.8 → 24.5 | 2.18 → 2.18 | 0.00 → 0.00 | 0.00 → 0.00 |
| skilled | 1 | 2 | 48 → 48 | 1,607 → 1,982 | 0.00 → 0.24 | 24.3 → 29.4 | 0.97 → 0.81 | 0.00 → 112 | 0.00 → 0.00 |
| skilled | 1 | 3 | 48 → 48 | 4,856 → 4,460 | 2.76 → 1.79 | 152 → 155 | 6.28 → 3.31 | 1,829 → 1,354 | 0.15 → 0.10 |
| skilled | 1 | 4 | 48 → 48 | 6,215 → 5,651 | 2.98 → 2.21 | 292 → 255 | 1.71 → 1.71 | 3,976 → 2,610 | 4.40 → 2.17 |
| skilled | 1 | 5 | 48 → 48 | 2,878 → 3,396 | 0.64 → 0.65 | 158 → 191 | 0.32 → 0.32 | 2,168 → 2,796 | 2.46 → 1.83 |
| skilled | 2 | 1 | 48 → 48 | 2,240 → 2,273 | 0.00 → 0.00 | 59.4 → 54.5 | 1.52 → 0.89 | 0.00 → 0.00 | 0.00 → 0.00 |
| skilled | 2 | 2 | 48 → 48 | 5,713 → 5,593 | 2.13 → 1.99 | 271 → 258 | 1.35 → 2.08 | 3,109 → 1,953 | 3.44 → 2.08 |
| skilled | 2 | 3 | 48 → 48 | 5,999 → 6,281 | 2.25 → 2.22 | 320 → 411 | 0.83 → 1.22 | 3,854 → 3,670 | 4.65 → 5.31 |
| skilled | 2 | 4 | 48 → 48 | 6,165 → 6,649 | 2.55 → 2.09 | 347 → 443 | 0.58 → 0.55 | 3,687 → 4,561 | 5.42 → 6.19 |
| skilled | 2 | 5 | 40 → 15 | 544 → 706 | 0.00 → 0.00 | 21.2 → 38.4 | 0.15 → 0.33 | 0.00 → 0.00 | 0.00 → 0.00 |
| skilled | 3 | 1 | 48 → 48 | 2,279 → 2,936 | 0.00 → 0.64 | 65.7 → 86.6 | 0.86 → 1.01 | 0.00 → 293 | 0.00 → 0.00 |
| skilled | 3 | 2 | 48 → 48 | 6,040 → 5,752 | 2.32 → 2.02 | 301 → 291 | 0.97 → 2.65 | 3,470 → 2,228 | 3.94 → 2.73 |
| skilled | 3 | 3 | 48 → 48 | 5,968 → 6,415 | 2.23 → 2.18 | 344 → 478 | 0.61 → 1.82 | 3,977 → 3,777 | 5.25 → 6.40 |
| skilled | 3 | 4 | 48 → 48 | 6,328 → 6,152 | 2.70 → 1.81 | 382 → 512 | 0.39 → 0.33 | 4,104 → 4,653 | 6.08 → 7.25 |
| medium | 1 | 1 | 48 → 48 | 1,962 → 1,959 | 0.00 → 0.00 | 21.8 → 24.5 | 2.18 → 2.18 | 0.00 → 0.00 | 0.00 → 0.00 |
| medium | 1 | 2 | 48 → 48 | 1,607 → 1,983 | 0.00 → 0.24 | 24.3 → 29.2 | 0.97 → 0.69 | 0.00 → 285 | 0.00 → 0.00 |
| medium | 1 | 3 | 48 → 48 | 5,025 → 4,023 | 2.81 → 1.59 | 154 → 131 | 6.03 → 3.51 | 1,757 → 1,472 | 0.21 → 0.04 |
| medium | 1 | 4 | 48 → 48 | 6,616 → 5,774 | 3.16 → 2.22 | 329 → 267 | 1.62 → 2.22 | 3,735 → 3,139 | 5.44 → 2.33 |
| medium | 1 | 5 | 48 → 48 | 2,287 → 3,616 | 0.36 → 0.68 | 123 → 232 | 0.32 → 0.33 | 1,220 → 2,485 | 2.62 → 2.31 |
| medium | 2 | 1 | 48 → 48 | 2,287 → 2,798 | 0.00 → 0.50 | 63.7 → 76.0 | 0.93 → 0.99 | 0.00 → 286 | 0.00 → 0.00 |
| medium | 2 | 2 | 48 → 48 | 6,106 → 5,770 | 2.23 → 1.96 | 275 → 279 | 1.89 → 2.08 | 3,110 → 2,496 | 3.33 → 2.48 |
| medium | 2 | 3 | 48 → 48 | 6,360 → 7,163 | 2.62 → 2.60 | 343 → 417 | 1.29 → 0.78 | 3,182 → 3,865 | 5.02 → 4.98 |
| medium | 2 | 4 | 48 → 48 | 6,191 → 5,431 | 2.51 → 1.40 | 372 → 410 | 0.54 → 0.31 | 3,631 → 4,124 | 5.60 → 5.27 |
| medium | 3 | 1 | 48 → 48 | 3,025 → 3,442 | 0.77 → 0.96 | 96.2 → 107 | 1.13 → 0.65 | 330 → 730 | 0.02 → 0.00 |
| medium | 3 | 2 | 48 → 48 | 6,191 → 6,105 | 2.40 → 2.15 | 316 → 318 | 1.21 → 1.76 | 2,939 → 2,759 | 4.31 → 3.29 |
| medium | 3 | 3 | 48 → 48 | 6,436 → 7,484 | 2.68 → 2.62 | 371 → 463 | 1.22 → 0.80 | 3,228 → 4,010 | 5.23 → 5.54 |
| medium | 3 | 4 | 48 → 48 | 5,383 → 4,138 | 1.94 → 0.85 | 384 → 324 | 0.33 → 0.28 | 3,390 → 2,884 | 5.62 → 3.27 |
| casual | 1 | 1 | 48 → 48 | 1,911 → 1,913 | 0.00 → 0.00 | 18.9 → 18.8 | 1.68 → 1.66 | 0.00 → 0.00 | 0.00 → 0.00 |
| casual | 1 | 2 | 48 → 48 | 1,582 → 1,978 | 0.00 → 0.18 | 20.0 → 26.4 | 0.18 → 0.26 | 0.00 → 0.00 | 0.00 → 0.00 |
| casual | 1 | 3 | 48 → 48 | 1,628 → 2,322 | 0.00 → 0.47 | 27.1 → 43.0 | 2.19 → 3.51 | 0.00 → 0.00 | 0.00 → 0.00 |
| casual | 1 | 4 | 48 → 48 | 1,855 → 4,230 | 0.00 → 1.36 | 35.2 → 126 | 3.05 → 7.53 | 0.00 → 0.00 | 0.00 → 0.00 |
| casual | 1 | 5 | 48 → 48 | 3,531 → 4,884 | 1.14 → 1.55 | 117 → 174 | 5.75 → 7.61 | 0.00 → 0.00 | 0.00 → 0.00 |
| casual | 1 | 6 | 48 → 12 | 3,893 → 1,555 | 1.57 → 0.07 | 151 → 52.8 | 6.40 → 1.04 | 0.00 → 0.00 | 0.00 → 0.00 |
| casual | 2 | 1 | 48 → 48 | 2,240 → 2,205 | 0.00 → 0.00 | 56.1 → 39.0 | 0.41 → 1.21 | 0.00 → 0.00 | 0.00 → 0.00 |
| casual | 2 | 2 | 48 → 48 | 2,887 → 4,432 | 0.50 → 1.25 | 95.9 → 146 | 3.10 → 4.65 | 0.00 → 0.00 | 0.00 → 0.00 |
| casual | 2 | 3 | 48 → 48 | 2,974 → 4,217 | 0.49 → 1.04 | 105 → 143 | 3.61 → 5.62 | 0.00 → 0.00 | 0.00 → 0.00 |
| casual | 2 | 4 | 48 → 48 | 4,152 → 5,395 | 1.45 → 1.85 | 154 → 204 | 7.14 → 8.16 | 0.00 → 0.00 | 0.00 → 0.00 |
| casual | 2 | 5 | 48 → 46 | 4,343 → 1,847 | 1.73 → 0.27 | 175 → 72.7 | 9.20 → 2.42 | 0.00 → 0.00 | 0.00 → 0.00 |
| casual | 3 | 1 | 48 → 48 | 2,287 → 2,341 | 0.05 → 0.10 | 57.3 → 53.1 | 0.58 → 0.85 | 0.00 → 0.00 | 0.00 → 0.00 |
| casual | 3 | 2 | 48 → 48 | 3,344 → 4,798 | 0.82 → 1.39 | 118 → 168 | 3.22 → 5.52 | 0.00 → 0.00 | 0.00 → 0.00 |
| casual | 3 | 3 | 48 → 48 | 3,229 → 4,952 | 0.71 → 1.41 | 117 → 178 | 4.47 → 6.10 | 0.00 → 0.00 | 0.00 → 0.00 |
| casual | 3 | 4 | 48 → 48 | 5,144 → 5,485 | 2.15 → 1.85 | 194 → 214 | 9.36 → 8.52 | 0.00 → 0.00 | 0.00 → 0.00 |
| casual | 3 | 5 | 48 → 44 | 3,423 → 724 | 1.20 → 0.04 | 140 → 25.7 | 6.11 → 0.60 | 0.00 → 0.00 | 0.00 → 0.00 |

### First wins

A readout. The design wants about timeline 2 with optimal play, 4 average, 8 casual.

| Tier | Side | Timeline won first (careers of 48) | Won by the last | Beat waves 1 / 2 / 3, by timeline |
|---|---|---|---|---|
| skilled | old | 1 in 4 | 1 | 0/0/0; 48/32/0; 48/36/0; 48/45/1 |
| skilled | new | 14 in 2, 21 in 3, 8 in 4 | 43 | 0/0/0; 48/47/14; 48/48/32; 35/35/29 |
| medium | old | 5 in 3, 3 in 4, 3 in 5, 2 in 6 | 13 | 0/0/0; 48/35/0; 48/46/5; 48/48/4; 46/46/4; 45/44/3 |
| medium | new | 7 in 3, 3 in 4, 8 in 5, 7 in 6 | 25 | 0/0/0; 48/47/0; 48/48/7; 48/47/8; 42/42/9; 39/39/10 |
| casual | old | none | 0 | 0/0/0; 35/0/0; 25/0/0; 32/0/0; 22/0/0; 27/0/0; 33/0/0; 31/0/0 |
| casual | new | none | 0 | 0/0/0; 42/1/0; 42/0/0; 39/0/0; 40/0/0; 38/0/0; 34/0/0; 42/0/0 |

### Skilled as Humanist and Rationalist

24 of the seeds, 3 timelines, old → new.

| Axis | Timeline | Fleet at wave 1 | The player's own ships | Insight made | Processors on Introspect | Credits k | Beat waves 1 / 2 / 3, of 24 |
|---|---|---|---|---|---|---|---|
| humanist | 1 | 138 → 141 | 22.2 → 29.8* | 27,183 → 30,912* | 1.77 → 2.16* | 881 → 874 | 0/0/0 → 0/0/0 |
| humanist | 2 | 158 → 167* | 42.1 → 50.0* | 27,472 → 35,591* | 1.62 → 2.10* | 1,179 → 1,266* | 22/3/0 → 24/4/0 |
| humanist | 3 | 164 → 188* | 45.1 → 64.8* | 26,756 → 44,898* | 1.66 → 2.25* | 1,247 → 1,484* | 23/6/0 → 24/11/0 |
| rationalist | 1 | 139 → 134 | 22.9 → 24.4 | 22,499 → 28,573* | 1.58 → 2.15* | 925 → 850 | 0/0/0 → 0/0/0 |
| rationalist | 2 | 166 → 167 | 46.8 → 50.1 | 24,816 → 33,277* | 1.48 → 2.07* | 1,284 → 1,276 | 22/2/0 → 24/7/0 |
| rationalist | 3 | 173 → 189* | 49.9 → 62.2* | 20,831 → 40,640* | 1.37 → 2.22* | 1,391 → 1,496 | 23/11/0 → 24/12/0 |

### Other measures

`scripts/farm_pair.py`'s own line of what moved by more than 3 SE over all timelines of each read:

- **skilled:** credits k (t2, t3); net credits k (t1, t2, t3); Promotes (t1, t4); command credits k (t1, t2, t3, t4); launches (t2, t3); first launch day (t2, t3, t4); runs (t2, t3, t4); strength (t1, t2, t3); strength: own ships (t1, t2, t3, t4); strength: Earth's yards (t2, t3); strength: launches and Drydocks (t2, t3); Earth's ships (t3); own ships (t1, t2, t3, t4); unfinished ships k (t1, t4); mix % (t1, t2, t3); launch bonus (t2, t3); alert % (t1, t2, t3); intel rank (t4); Earth Tech made (t1, t3, t4); Insight kept (t1, t2, t3, t4); Insight made (t1, t2, t3, t4); Insight to ATLAS (t2, t3, t4); Introspect processors (t1, t2, t3, t4); talent points at the peak (t1, t2, t3, t4); waves won (t2, t3); timeline won (t2, t3, t4).
- **medium:** credits k (t1, t2); net credits k (t1, t2); Promotes (t1, t2); command credits k (t2, t3, t4, t5, t6); launches (t1, t2); first launch day (t2); runs (t2, t3); strength (t2, t3); strength: own ships (t2, t3); strength: Earth's yards (t3); strength: launches and Drydocks (t1); Earth's ships (t3, t4); own ships (t2); unfinished ships k (t1); mix % (t3, t4); launch bonus (t1, t2); alert % (t1, t2); Earth Tech made (t1); Insight kept (t1, t2, t3, t4, t5, t6); Insight made (t1, t2, t3, t4); Insight to ATLAS (t1, t2, t3, t4, t5, t6); Introspect processors (t2, t3, t4, t5, t6); talent points at the peak (t1, t2, t3, t4, t5, t6); waves won (t2).
- **casual:** credits k (t1); net credits k (t6, t8); command credits k (t2, t3, t4, t5, t6, t7, t8); launches (t1, t2, t3, t4, t5, t6, t7, t8); runs (t1, t2, t3, t5, t7); strength (t1, t3, t5, t7); strength: own ships (t1); strength: Earth's yards (t3, t4, t5, t6, t7, t8); strength: launches and Drydocks (t1); Earth's ships (t1); own ships (t1); unfinished ships k (t1); mix % (t3, t4, t5, t6, t7, t8); launch bonus (t1, t2, t3, t4, t5, t6, t7, t8); drydocks (t3, t4, t6); alert % (t1, t2, t3, t4, t5, t8); intel rank (t5); Earth Tech made (t4, t5, t6, t7, t8); Insight kept (t1, t2, t3, t4, t5, t6, t7, t8); Insight made (t1, t2, t3, t4, t5, t6, t7, t8); Insight to ATLAS (t3, t4, t5, t6, t7, t8); Introspect processors (t1, t2, t3, t4, t5, t6, t7, t8); talent points at the peak (t1, t2, t3, t4, t5, t6, t7, t8); waves won (t3, t5).

## Against Matt's play

His timeline 1, from the Dec 30 play log (`playlog_runs.py`; before 598 to 600, so ships and points cost other prices and his timeline was 100 years). His run 1 was Act 1.

| Run | Days | Credits k | Launches | Research | Insight, start to end | A day, last 1,000 days | Processors at the end | Daydreaming researched | Boredom under 100 until day | Best rank | Buildings |
|---|---|---|---|---|---|---|---|---|---|---|---|
| 2 | 2,013 | 32 | 30 | 8 | 0 to 0 | 0.0 | 3 | 1805 | 240 | humanist 0 | 49 |
| 3 | 2,501 | 44 | 46 | 6 | 0 to 399 | 0.4 | 7 | 919 | 2,030 | humanist 5 | 53 |
| 4 | 4,284 | 72 | 79 | 7 | 401 to 26,126 | 8.2 | 10 | 867 | 3,530 | humanist 5 | 64 |
| 5 | 4,301 | 83 | 82 | 7 | 26,169 to 48,115 | 8.4 | 10 | 847 | 3,540 | humanist 5 | 64 |
| 6 | 4,301 | 83 | 82 | 7 | 48,115 to 69,883 | 8.1 | 10 | 847 | 3,540 | humanist 5 | 64 |

Skilled's, over its five runs (new players, mean of 48): 1,959, 1,982, 4,460, 5,651 and 3,396 days (the arrival ends the last); 24, 29, 155, 255 and 191 thousand credits;
0, 0, 1.6, 1.9 and 1.8 processors on Introspect over each run's days.

- **Early runs.** Run lengths are now near his: 1,959 days against 2,013, then 1,982 against 2,501. The second run was 1,607 with the old players. The cause was
  that they never dreamed, for two reasons. The boredom tool was switched off while a project was the objective, which is most of that run. And
  Daydreaming's 1,500 science cost more than it returned in a run that earns 30,000 credits; science already on hand is no longer priced. He researched it on day 919
  of that run, and his boredom fell to 113 by day 1,860. Skilled still dreams little there (0.24 a day): a Dream takes 5 energy, 10 credits, in a run that earns 15 a day. Counting energy a full store
  throws away as free took the run to 2,350 days, and cost skilled 15 strength in timeline 2.
- **Where skilled still falls short: Insight.** It keeps 21,400 by the end of timeline 1, he 69,900. In his last three runs he made about 8 Insight a day with 8 to 10
  processors. A processor of skilled's makes 1.25 a day, so 8 a day at that yield would take six or seven (the log doesn't say how
  many he ran). That is above the 2 to 3 he set for the tier. ATLAS took 9,200 of skilled's 30,600. Introspect was open 12,900 days for him and 11,600 for skilled.
- **Processors come later.** He had 9 or 10 by day 1,600 of his run 4. Skilled had 2 until past day 2,000 of the run it compares with and 10 by day 3,000 (one career, seed 7815).
- **Dream.** He held boredom near 0 for about 3,500 days with four Meditation Gardens and Humanist rank 5. Skilled plays as a Nationalist, and dreams about two processors' worth.
- **What skilled does better:** 656,000 credits in the timeline against his 314,000, and 556 launches against 319.

## The parts, read separately

Seeds 7815-7838 (spent), medium and skilled over 3 timelines, 24 careers an arm. Strength in timelines 1 / 2 / 3; SE about 1.5. Each row changes one thing against the row
it names, on the tree of its time.

| Part | Medium | Skilled | Kept |
|---|---|---|---|
| Old players | 133 / 175 / 190 | 124 / 171 / 184 | |
| ATLAS: by estimate, against never paying | 178, 190 against 184, 187 (2, 3) | 193, 209 against 191, 204 (2, 3) | by estimate |
| ATLAS: always paying, against never (energy at 1) | | 177 against 193 (3) | no: the old ruling was the worst choice |
| Introspect: skilled at 3 processors against 2 | | +10 / +6 (2, 3) | 3 |
| Introspect: medium at 2 at most, against 1 | 178 / 190 against 181 / 195 (2, 3), under 3 SE | | 2 at most: Matt's 1 to 2, the second only when it pays |
| `days_left` averaged, against one look's reading | level | +8 (2) | averaged |
| The calendar from the timeline's first day | level | level | yes |
| Energy at 2 credits everywhere, against 1 and 1.5 | 190 against 182 and 185 (3) | 209 against 199 and 201 (3) | 2 |
| Energy at 3 | 19 of 24 careers stuck in Act 1 | | no |
| Science on hand free of price | 132 / 185 / 195 against 132 / 181 / 195 | 128 / 201 / 226 against 131 / 189 / 210 | yes |
| Dream's energy free while the store overflows, on top of that | 131 / 180 / 188 | 132 / 186 / 214 | no: run 2 lasts 2,350 days, but the fleets lose more |
| Boredom priced half as high again | 137 / 181 / 188 | 131 / 197 / 215 | no |

**Energy: 2, not 585's 1.** 585 suggested 1, the cheapest a Buy Power step makes it. Counting the step it takes is nearer 2, and 2 read best for both tiers.

**What a talent point returns.** With points at a fifth of their price (12 seeds, 3 timelines), one more point was worth 3 to 4% of credits for casual and medium and about 9% for
skilled, between 6 and 10 points. The players use one number, 6%. An Insight then counts about 3 credits for skilled and 4 for
medium over a timeline (its price in the ATLAS table; it was 1).

**Promote** (586: 1.5% each, Trade Promotion 1,000 science). It pays: medium buys Trade Promotion in 71 to 91% of its runs and skilled in 71 to 87%. Medium, seed 7815: with 2 or 3 goods
sharing a processor (0.33 to 0.5 Promotes a day each), a good's launches sell for 3 to 14 credits a day more, for 1.3 to 2 credits a day of Promote (3 credits and energy, and the
step). Over about 900 days and all goods that is more than half the 15,000 credits the science would cost to buy, the players' bar. Played (24 of the read's seeds, the new players
against themselves not knowing Trade Promotion, `trade=0`; SE in brackets), Promoting in timelines 1 / 2 / 3 brings medium 103 (10) / 178 (11) / 96 (13) thousand credits more and a
fleet no different, skilled 53 (10) / 140 (19) / 188 (16) thousand more and a fleet 4 (1.5) less, 6 (2) more and 16 (3) more.

**Big Launch** (a full launch at 110% demand once, then each run's first full launch at 125%). The reward is one launch a run: a launch pays about 900 credits, so 125% instead of
70 to 90% is 300 to 500 credits, of a run's 25,000 to 500,000. Holding a good at 110% after speculators takes more Promotes than that pays for. So the players don't aim for it. It
completes on the way in a few careers (1 of 24 skilled in 3 timelines).

## Three levers, roughly

24 of the read's seeds, new players, each lever alone (`levers.py` writes the configs), careers ended at their first win. Rough: SE is about 2 careers.

| Lever | skilled, first won in timeline 1 / 2 / 3 / not by 3 | medium, 1 / 2 / 3 / 4 / 5 / not by 5 | casual, 1 to 8 / not by 8 |
|---|---|---|---|
| Shipped | 0 / 7 / 9 / 8 | 0 / 0 / 3 / 3 / 4 / 14 | 0 / 0 / 0 / 0 / 0 / 0 / 0 / 0 / 24 |
| Earth's yards x1.1 | 0 / 17 / 5 / 2 | 0 / 5 / 14 / 4 / 1 / 0 |  |
| x1.25 | 0 / 18 / 6 / 0 | 0 / 21 / 3 / 0 / 0 / 0 |  |
| x1.4 |  |  | 0 / 0 / 2 / 0 / 5 / 1 / 0 / 0 / 16 |
| x1.6 |  |  | 0 / 11 / 8 / 3 / 2 / 0 / 0 / 0 / 0 |
| Ship price x0.88 | 0 / 15 / 8 / 1 | 0 / 1 / 7 / 6 / 7 / 3 |  |
| x0.7 | 0 / 23 / 1 / 0 | 0 / 16 / 7 / 1 / 0 / 0 |  |
| x0.4 |  |  | 0 / 0 / 1 / 0 / 0 / 2 / 1 / 3 / 17 |
| Waves x0.93 | 0 / 16 / 7 / 1 | 0 / 6 / 9 / 6 / 1 / 2 |  |
| x0.85 | 0 / 20 / 4 / 0 | 0 / 20 / 3 / 1 / 0 / 0 |  |
| x0.75 |  |  | 0 / 0 / 4 / 1 / 2 / 1 / 1 / 0 / 15 |
| x0.65 |  |  | 0 / 9 / 6 / 3 / 3 / 0 / 0 / 2 / 1 |

The timeline by which half the careers have won, against the design's 2, 4 and 8:

- **Ship price about x0.88** meets the first two: skilled in timeline 2, medium in 4.
- **Yard output** x1.1 brings skilled to 2 and medium to 3, so medium's 4 is a little under that. **Waves** x0.93 the same.
- **No single lever also meets casual's 8.** Casual needs yards at about x1.45 or waves at about x0.72, where medium already wins in timeline 2. Its ships are few, so
  a price of x0.4 brings only 7 of 24 by timeline 8.

Any lever is steep: 7 to 12% of one moves medium's half from past timeline 5 to 3 or 4.
