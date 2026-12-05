# 249: timeline 1's Act 2 runs, fresh seeds 3995-4006

`act2_read.py 3995 4006 OUT --tiers skilled,medium` (and `--root out/baseline/658a0a5`, main's
player at 658a0a5370, rules 84 on both sides: only the player differs). One career per seed
and setting, the live autoplayer's spec (`none` is `commit=1`, the same spec as the first
axis, so it stands for both). Act 2 runs: from the run the swarm is revealed in to the fall,
the run the fall cuts left out. "Stale" is a run the player retired itself (the generalist's
only voluntary retirement is the stale rule); every other run ended at boredom's cap.

**After (this item's player)**

| tier | ideology | careers | Act 2 runs | stale ends | stale with 0 research | any run 0 research | median research | median shipments |
|---|---|---|---|---|---|---|---|---|
| skilled | none | 12 | 96 | 0 | 0 | 0 | 7 | 23 |
| skilled | humanist | 12 | 96 | 0 | 0 | 0 | 7 | 22 |
| skilled | rationalist | 12 | 96 | 0 | 0 | 2 | 7 | 21 |
| medium | none | 12 | 96 | 0 | 0 | 0 | 7 | 23 |
| medium | humanist | 12 | 96 | 0 | 0 | 0 | 7 | 24 |
| medium | rationalist | 12 | 98 | 0 | 0 | 0 | 8 | 21 |

**Before (main's player)**

| tier | ideology | careers | Act 2 runs | stale ends | stale with 0 research | any run 0 research | median research | median shipments |
|---|---|---|---|---|---|---|---|---|
| skilled | none | 12 | 125 | 75 | 75 | 75 | 0 | 2 |
| skilled | humanist | 12 | 125 | 84 | 84 | 86 | 0 | 2 |
| skilled | rationalist | 12 | 124 | 86 | 86 | 88 | 0 | 2 |
| medium | none | 12 | 114 | 47 | 47 | 52 | 3 | 4 |
| medium | humanist | 12 | 104 | 39 | 39 | 41 | 4 | 10 |
| medium | rationalist | 12 | 112 | 42 | 42 | 47 | 3 | 9 |

Per Act 2 run, medians (all ideologies):

| | skilled before | skilled after | medium before | medium after |
|---|---|---|---|---|
| days | 885 | 1,653 | 1,428 | 1,615 |
| credits earned | 3,414 | 13,131 | 8,011 | 14,203 |
| buildings built | 14 | 31.5 | 24 | 34 |

Casual never reaches the reveal within the read's 18 retirements (dev seeds 1-8), on either
side, so it has no Act 2 runs here.

Dev seeds 1-8 (tuned on, not the bar) read the same way: after, 0 stale ends in 386 Act 2
runs (skilled and medium); before, 51-62 of 82-84 skilled runs per ideology and 22-31 of
73-78 medium runs ended stale with 0 research.
