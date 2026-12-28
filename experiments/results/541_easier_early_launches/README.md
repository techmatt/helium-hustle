# 541: easier early launches

A Load places 4 cargo (was 3), a launch burns 16 propellant (was 20), Shipping Efficiency costs 250 science (was 500), and the
Selene stipend brings 20 propellant beside its credits. Revision 235.

Before is 7a90f781 (main at 540, plus the first-launch read in `timelines`); after is 1ed8b12d. `timelines --timelines 2 --ideology
nationalist --json`, 12 careers a cell, paired by seed on the fresh seeds 7181-7192, by [table.py](table.py). Credits and launches
are a timeline's mean. All four changes are on together, so nothing here says which of them did what.

| Tier | Timeline | Measure | Before | After | Change (SE) |
|---|---|---|---|---|---|
| casual | 1 | Credits | 114,582 | 132,037 | +17,456 (5,789), +15% |
| casual | 1 | Launches | 116.8 | 133.2 | +16.4 (8.0), +14% |
| casual | 1 | First run's first launch, day | 511 | 453 | -58 (0), -11%; medians 511, 453 |
| casual | 2 | Credits | 498,037 | 564,859 | +66,822 (37,742), +13% |
| casual | 2 | Launches | 475.1 | 555.2 | +80.1 (40.7), +17% |
| casual | 2 | First run's first launch, day | 353 | 205 | -148 (29), -42%; medians 406, 187 |
| medium | 1 | Credits | 224,333 | 449,009 | +224,676 (33,087), +100% |
| medium | 1 | Launches | 232.2 | 457.7 | +225.5 (30.6), +97% |
| medium | 1 | First run's first launch, day | 290 | 270 | -20 (0), -7%; medians 290, 270 |
| medium | 2 | Credits | 1,094,793 | 1,190,572 | +95,779 (43,247), +9% |
| medium | 2 | Launches | 994.2 | 1,001.7 | +7.5 (33.6), +1% |
| medium | 2 | First run's first launch, day | 82 | 47 | -34 (28), -42%; medians 42, 40 |
| skilled | 1 | Credits | 246,158 | 424,965 | +178,808 (30,138), +73% |
| skilled | 1 | Launches | 257.5 | 425.8 | +168.3 (27.3), +65% |
| skilled | 1 | First run's first launch, day | 290 | 270 | -20 (0), -7%; medians 290, 270 |
| skilled | 2 | Credits | 1,116,740 | 1,260,034 | +143,294 (47,830), +13% |
| skilled | 2 | Launches | 1,034.7 | 1,157.9 | +123.2 (42.3), +12% |
| skilled | 2 | First run's first launch, day | 274 | 237 | -38 (8), -14%; medians 267, 234 |

## Where timeline 1's credits come from

Skilled and medium earn about 30% more in each of their first two Act 2 runs, and that brings the timeline's projects forward by
11 to 23 years. Their big run is then the fourth or fifth, not the sixth. Median year finished, over the careers that finish it:

| Project | Medium before | Medium after | Skilled before | Skilled after |
|---|---|---|---|---|
| Foundation Grant | 2147 (12/12) | 2136 (12/12) | 2147 (12/12) | 2136 (12/12) |
| Blueprint Archive | 2161 (10/12) | 2148 (12/12) | 2161 (10/12) | 2148 (12/12) |
| Artificial Cognition | 2184 (11/12) | 2161 (12/12) | 2184 (11/12) | 2161 (12/12) |
| Lunar Cartography | 2187 (9/12) | 2164 (12/12) | 2187 (10/12) | 2165 (12/12) |

Mean credits by Act 2 run, skilled, first to sixth: 7.6k, 12.8k, 11.4k, 17.8k, 36.5k, 152.9k before; 9.8k, 16.5k, 22.9k, 111.8k,
203.1k, 55.3k after. A run's mean is over the careers that reach it.
