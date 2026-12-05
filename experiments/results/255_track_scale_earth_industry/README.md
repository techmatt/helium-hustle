# 255: tracks of 50,000, Earth industry as a calendar curve, ship calibration

Rules revision 87. Matt's rulings (Dec 5): [docs/rulings/earth-tech.md](../../../docs/rulings/earth-tech.md),
*Track scale*; [docs/rulings/battle.md](../../../docs/rulings/battle.md), *Shipyards*, *Earth
industry*, *Arrival-wave difficulty*.

## The recipe

`read.sh` is 248's `fresh.sh` with a `--config` argument: the skilled player, timelines 1 and
2, passive Earth Tech alone (`none`) and a 20% funnel with 2 Proving Grounds (`20,2`).
`tally.py` is 248's at the 50,000 track end, plus waves won and a per-read summary.
`sweep.py` writes one config per (X, Y) pair (`industry_base`, `industry_growth`) and runs
`read.sh` on each (paths are this item's `out/`); `heavy.sh` plays timeline 1 at `50,4` and
`80,6`. About 8 s a two-timeline career; a 12-seed pair about 100 s at three at a time.

## Tuning (spent seeds 3983-3994, 248's two reads)

Tables per pair: [tuning/](tuning/). Wave 1 won, mean fleet at the arrival:

| X, Y | seeds | TL1 none | TL1 20,2 | TL2 none | TL2 20,2 |
|---|---|---|---|---|---|
| 1200, 9 (about the old passive curve) | 3989-3994 | 2 of 6 (10.8) | 1 of 6 (11.3) | 3 of 6 (14.2) | 6 of 6 (13.5) |
| 600, 14 | 3989-3994 | 2 of 6 (10.2) | 0 of 6 (11.2) | 0 of 6 (12.5) | 2 of 6 (10.7) |
| 300, 17 | 3989-3994 | 1 of 6 (9.8) | 0 of 6 (11.2) | 0 of 6 (12.0) | 1 of 6 (10.2) |
| 300, 12 (shipped) | 3983-3994 | 0 of 12 (7.1) | 0 of 12 (7.2) | 0 of 12 (9.0) | 1 of 12 (8.2) |
| 0, 14 | 3983-3994 | 0 of 12 (6.2) | 0 of 12 (6.4) | 0 of 12 (7.2) | 0 of 12 (7.7) |
| 0, 11 | 3983-3994 | 0 of 12 (4.8) | 0 of 12 (4.5) | 0 of 12 (6.2) | 0 of 12 (6.3) |

**What decides wave 1 is intel rank as much as fleet size.** Every passive-alone timeline 1
win in the tuning came at intel rank 2 (8 to 12 ships); at rank 3 or more, 13 ships lost.
248's seed 3984 won with 7 ships at rank 2. At 300, 12 the passive fleets are 3 to 9 ships
(rank 1 to 6) and none won; the largest, 9 ships, lost at rank 4.

**The funnel no longer grows the fleet.** With industry off the tracks, `20,2` builds the same
fleet as passive alone (7.2 vs 7.1 at 300, 12); its extra track points buy ship types, ship
tech and the growth rows, none of which beat wave 1 here. Heavier sends do no better
([tuning/heavy_300_12.md](tuning/heavy_300_12.md): `50,4` 0 of 12, mean fleet 6.7; `80,6` 0
of 12, 6.9; a big funnel starves science, so the tracks gain less). So the ruling's other
half, that a significant deliberate investment can beat timeline 1's wave 1, has no lever
in this read: asked as a design question (default: ship 300, 12 and report it).

**Timeline 2** (Matt: 250's ship tech took it from 6 to 10 of 12 on main): at 300, 12 its
wave 1 is won 1 of 24, and its fleet (9.0) is little above timeline 1's: a later timeline's
head start is 2100 to 2160, when the curve is low.

## The investment lever (MESSAGE 8310)

Matt: keep 300, 12; put the Industry growth rows past passive's third (about 17,000+), strong
(×1.25-×1.5), ship tech likewise; bar: an Industry and Space investor beats timeline 2's
wave 1 on about half of seeds, passive almost never, timeline 1 a loss. The investor is
`--earth-tech 20,2,industry+space` (ticks both tracks; new in 255).

**No sim player picked "Pick one" branches.** A reached branch holds its track's later rows,
so the investor's Industry stalled at 7 of 13 rows and Space at 5 of 9 with 40,000-66,000
points ([tuning/m1_rows_x1.5_no_picks.md](tuning/m1_rows_x1.5_no_picks.md): timeline 2 won
1 of 12). The knob now picks each waiting branch's first part. Every earlier Act 2 read with
a track past its first branch (248, 250) had the same stall.

Spent seeds 3983-3994, X 300, Y 12, Fire Control at 17,500, growth rows at 17,500 and 24,000:

| growth rows | TL1 none | TL1 investor | TL2 none | TL2 investor |
|---|---|---|---|---|
| ×1.5, no picks (m1) | 0 of 12 (6.8) | 0 of 12 (8.2) | 0 of 12 (9.0) | 1 of 12 (9.8) |
| ×1.5, picks (m2) | 0 of 12 (6.8) | 1 of 12 (8.6) | 0 of 12 (9.0) | 11 of 12 (13.2) |
| **×1.25, picks (m3, shipped)** | 0 of 12 (6.8) | 0 of 12 (7.9) | 0 of 12 (9.0) | 8 of 12 (11.5) |

8 of 12 is Matt's "roughly half" within one standard error (±14 points); ×1.25 is his range's
low end. The investor's ticked tracks pass 50,000 by timeline 2's arrival (106-148%), so
Industry's capstone, Total Mobilization (×1.5 at once), is held on most of those seeds too
(13 of 13 rows), and Space's ship tech rows all; how much each contributes was not split out.

## The fresh read (seeds 4013-4024)

Shipped rules, `read.sh` (none, 20,2 and 20,2 ticking Industry and Space), skilled,
`--timelines 2`; full rows: [fresh_read.md](fresh_read.md). Wave 1 won (mean fleet):

| player | timeline 1 | timeline 2 |
|---|---|---|
| none | 0 of 12 (6.9) | 0 of 12 (9.6) |
| 20,2 | 0 of 12 (7.2) | 3 of 12 (10.0) |
| 20,2, Industry and Space | 1 of 12 (8.2) | 9 of 12 (11.5) |

Done-when met: no passive timeline 1 fleet wins wave 1. Timeline 1's investor won once
(seed 4022, 8 ships, its tracks at 93%); timeline 2's investor 9 of 12, above "roughly half".

## Browser check

[check.mjs](check.mjs) against `vite preview`: 6 of 6. The dropdown read "Earth's base 300,
60 years' growth since 2100 721, Industry a year 1,021, It grows 12 a year by the calendar";
Shipyards: "Each type has its own build time (Picket 2, Cutter 2.6, Hornet 2.7 years)".
Timeline 1's yards never built a small and a big keel at once by 2189, so it checks the open
types' times instead: Picket 2, Tender 2.2, Cutter 2.6, Hornet 2.7, Carrier 3.4 years.
