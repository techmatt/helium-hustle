# 295: Insight pace, early gauges, Bootstrap at Fringe row 4

Matt's three changes of 2026-12-08 (revision 105 → 106). Reads on the release `hh-sim`,
the generalist (`timelines`, default player), 3 timelines a seed.

## 1. Played days and the point base

Seeds 4159-4162, main's binary and config (`hh-sim timelines --config <main's baseline>
--seed S --timelines 3`; logs `days_*.log`). A timeline's ticks are its played days (gaps
take no ticks).

| Seed | Timeline 2 | Timeline 3 |
|---|---|---|
| 4159 | 18,037 | 18,250 |
| 4160 | 17,923 | 18,615 |
| 4161 | 18,250 | 18,250 |
| 4162 | 18,250 | 18,250 |

Mean 18,228; the usual value 18,250 is 11 runs with 10 five-year gaps (36,500 − 10 × 1,825).
Timeline 3 of seed 4160 ran into 2201 (the arrival's battle days).

One processor running only Introspect makes 1 Insight a played day (yield 1, one step a day),
so about **18,250 Insight** a timeline. Ten points cost `a × (1.15¹⁰ − 1) / 0.15 = 20.30 a`:

| `a` | 10 points cost | Points from 18,250 | Carry at 0.2 (3,650) buys |
|---|---|---|---|
| 900 | 18,273 | 9 (23 short) | 3 |
| **875 (shipped)** | **17,766** | **10** | **3** (4,369 needed for a 4th) |
| 850 | 17,258 | 10 | 3 |

875 is the cleanest number that still buys the 10th point on the median timeline (900 misses
by 23 Insight). `timeline_carry` 0.2 carries 3 points at the first carry (3,650 Insight; 3
points cost 3,038). A steady player's best timeline tends to `P / (1 − f)` = 22,800, whose
carry (4,560) buys 4. `unlock_points` (1) is on top.

What the generalist itself makes (its Introspect share, 25% of its earner's steps; fresh
seeds 4167-4170, revision 106): 7,190-7,590 Insight in timeline 2 and 8,240-8,520 in timeline
3 (the carry included), at most 6 and 7 points spent. Its path and share were left as they are.

## 3. Can a Fringe-focused generalist reach Fringe row 4 in one timeline?

Row 4's threshold is `track_total × 4/12` = 33,333 Fringe Earth Tech (thresholds untouched).
The player: `--knobs fringe=1` (new measuring switch: First Results' Fringe Institute
picked and its project funded first, Fringe the only track ticked; everything sent goes there).
Fresh seeds 4167-4170 (`fringe2_*.log`). Fringe's rows are 1, 2, 4, 6-12, so "3/10" is row 4.

| Seed | Timeline 1 | Timeline 2 | Timeline 3 |
|---|---|---|---|
| 4167 | 1,230 (row 0) | 19,457 (row 2) | **37,446 (row 4)** |
| 4168 | 1,212 (row 0) | 20,614 (row 2) | **34,122 (row 4)** |
| 4169 | 1,837 (row 0) | 22,086 (row 2) | 25,954 (row 2; 7,379 short) |
| 4170 | 2,095 (row 0) | 25,255 (row 2) | 32,438 (row 2; 895 short) |

So: row 4 within one timeline in 2 of 4 timeline 3s, none of timeline 2s (8,000-13,900
short), never in timeline 1 (Act 2 starts in 2120 and the Cortex quest takes the first half).
The plain generalist (`fringe_ticks_both_*.log`, seeds 4163-4166: it ticks a passive track
beside Fringe and keeps its Fringe Dividends pick) never reaches Fringe row 1 (5,900-7,500 at
best), so it never gets the Fringe Institute. Whether the focused player then also funds
Bootstrap (25,000 credits, 2,500 science, 1,000 circuits) in the timeline was not read.
