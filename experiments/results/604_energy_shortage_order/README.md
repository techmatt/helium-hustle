# 604: who is paid first in a shortage

(618: every "Insight made" and "Insight kept" here reads low from timeline 2 on, by the Insight the timeline began with; `scripts/farm_pair.py` is fixed.)

Rules revision 267 against main at 17b1af43 (266). The rule: [economy.md](../../../docs/rules/economy.md), *Daily
resolution*. No number was tuned. Each cell is base → 604 (the paired difference, its SE); **bold** is past 3 SE.

## What locks a base, and what doesn't

From the tests in `crates/hh-core/src/tests/shortage.rs`. A Solar Panel makes 8 energy a day here (Panel Efficiency). "Never" is
none of 1 to 12 panels.

| Base, from no energy and no propellant | 604 | Main |
|---|---|---|
| Matt's, by his log's counts | every building paid on day 1 | stuck after 100 days, no propellant made |
| Matt's, as a full Grid disruption lands (60%, 274 days) | the chain runs throughout; all paid by about day 250 | not run |
| 3 Solar Panels, 12 Fuel Cells | 204 energy a day, disrupted or not | 24 at most |
| The same with the Ice Extractor first in row 1 | 24 at most | |
| 1 Solar Panel, 12 Fuel Cells, programs on the Cortex's processors taking 5 of its 8 energy | 188 energy a day | |
| The same, taking all 8 | 8 a day: **locked** | |
| Regolith Electrolysis, no regolith in stock: fewest panels it comes back from | 6 | never |
| Fusion Plants, Helium-3 loaded onto pads every day: the same | 9 | 9 |
| Fusion Plants, Helium-3 left in stock: the same | **10** | **5** |

- **Programs.** Only programs that take every unit the day starts with keep the cells off. Any unit left reaches the
  Electrolysis Plants first. Programs on Data Center processors stop by themselves once the Data Centers go unpaid; the
  Cortex's don't.
- **Fusion.** The one case the rows make worse: Fusion Plants wait for Helium-3 behind the ice chain, the Data Centers and
  the Excavators. Main's Refineries come before the ice chain and save some up. With Helium-3 in stock neither locks.
  Pausing a program or buying power helps (Matt, #21872: his rows stay).

## The read

48 fresh seeds (7959-8006), each tier, timelines 1 and 2, Nationalist. The base side is main with this item's counter of
days short added (2093a2d4).

| Tier | T. | Credits, k | Science, k | Earth Tech | Insight made | Fleet strength | Own ships |
|---|---|---|---|---|---|---|---|
| skilled | 1 | **723 → 788** (+65, 5) | 48.0 → 48.8 (+0.8, 0.8) | **9,235 → 8,076** (-1,159, 192) | **34,642 → 33,193** (-1,449, 411) | 102 → 104 (+1.5, 0.9) | 0 |
| skilled | 2 | **1,188 → 1,231** (+43, 10) | **62.4 → 60.6** (-1.8, 0.6) | 5,260 → 5,258 (-1, 226) | 46,685 → 46,087 (-599, 852) | 214 → 209 (-4.7, 2.1) | 7.62 → 7.25 (-0.38, 0.18) |
| medium | 1 | **711 → 742** (+32, 9) | 52.0 → 51.3 (-0.7, 0.8) | 13,198 → 12,567 (-631, 324) | 23,017 → 23,136 (+119, 489) | 101 → 103 (+1.7, 1.1) | 0 |
| medium | 2 | 1,182 → 1,194 (+13, 10) | 59.0 → 58.6 (-0.4, 0.5) | 4,140 → 4,107 (-33, 203) | 24,846 → 24,606 (-240, 170) | 196 → 194 (-2.5, 1.5) | 6.40 → 6.10 (-0.29, 0.14) |
| casual | 1 | 467 → 438 (-29, 10) | 65.8 → 65.7 (-0.1, 1.1) | 33,374 → 33,699 (+325, 857) | 12,480 → 11,979 (-501, 258) | 93 → 92 (-1.1, 0.8) | 0 |
| casual | 2 | 613 → 607 (-7, 5) | 61.4 → 61.9 (+0.4, 0.7) | 22,130 → 22,342 (+212, 603) | 14,051 → 13,978 (-74, 80) | 143 → 140 (-2.7, 1.5) | **2.33 → 1.96** (-0.38, 0.11) |

Also past 3 SE:

- **Launches:** skilled +66 (7) and +53 (6), medium +22 (7) and +24 (7), timelines 1 and 2. The launch bonus with them.
- **Credits net of command costs:** skilled +79k (5), medium +46k (6) in timeline 1; casual -23k (7) and -17k (5).
- **Promotes:** skilled +640 (145) and +1,331 (160), medium +748 (133) in timeline 2.
- **Command credits:** skilled -0.5k (0.1) and -2.1k (0.3), medium -1.1k (0.3) in timeline 2.
- **Skilled, timeline 1:** Insight to ATLAS -882 (157), processors on Introspect 2.39 → 2.32, the alert bar +0.3 points,
  strength from launches and Drydocks +1.9 (0.6). **Timeline 2:** 0.25 fewer runs (0.07), +43k credits in unfinished
  ships (11k).
- **Circuits into ships, timeline 2:** skilled 17.2k → 14.5k, medium 15.7k → 14.0k, casual 6.3k → 5.0k.

### Days a building ran short

| Building | Skilled 1 | Skilled 2 | Medium 1 | Medium 2 | Casual 1 | Casual 2 |
|---|---|---|---|---|---|---|
| Any | **3,361 → 3,950** | **4,004 → 4,855** | 1,890 → 2,230 | 3,210 → 3,372 | 3,876 → 3,847 | 4,196 → 4,200 |
| Electrolysis Plant | **143 → 4** | **361 → 55** | **50 → 1** | **166 → 3** | **233 → 73** | **339 → 122** |
| Regolith Electrolysis | 42 → 0 | **990 → 3** | **24 → 0** | **545 → 1** | 313 → 69 | 40 → 38 |
| Data Center | **12 → 56** | **13 → 61** | **4 → 17** | **13 → 32** | **21 → 34** | **17 → 39** |
| Excavator | **26 → 124** | **17 → 94** | **37 → 85** | **23 → 72** | **29 → 51** | **26 → 62** |
| Launch Pad | **2,359 → 933** | **2,602 → 591** | **1,160 → 432** | **1,641 → 285** | **1,138 → 118** | **1,256 → 132** |
| Smelter | **89 → 1,023** | **54 → 1,250** | **38 → 286** | **102 → 579** | **736 → 877** | **962 → 1,099** |
| Refinery | **254 → 1,954** | **127 → 1,572** | **114 → 1,017** | **264 → 1,083** | **1,124 → 1,394** | **1,288 → 1,550** |
| Research Lab | 924 → 1,145 | **1,563 → 1,321** | **452 → 235** | **1,246 → 840** | **2,812 → 1,613** | **2,797 → 1,636** |
| Arbitrage Engine | **1,355 → 2,131** | **2,096 → 2,808** | 767 → 1,038 | 1,336 → 1,432 | 0 | 0 |
| Fabricator | **1,532 → 3,422** | **1,070 → 4,557** | **832 → 2,057** | **1,223 → 2,907** | **1,528 → 3,454** | **1,825 → 3,709** |

A timeline is about 17,500 days in the first and 21,200 in the second.

### Fabricators a row earlier

An arm that changes only the Fabricators' place (first in row 5, e17d4de8), on the same seeds: against 604 nothing moved
by more than 3 SE for skilled or medium. Casual lost Earth Tech in timeline 1 (-2,693, 831). Own ships came back by +0.23 (0.13),
+0.08 (0.11) and +0.02 (0.13) for skilled, medium and casual, so being last is not shown to be what cost them.

## Act 1

| Read | Tier | Telescope, career day | Later / same / earlier | Days a Data Center was short |
|---|---|---|---|---|
| the 48 | skilled, medium | 2,884 → 2,963 (+79, 43) | 26 / 0 / 22 | 1.7 → 1.3 (-0.3, 0.2) |
| the 48 | casual | 3,362 → 3,333 (-29, 50) | 20 / 4 / 24 | 1.4 → 1.4 (-0.1, 0.2) |
| 144 more (8007-8150) | skilled, medium | 2,968 → 2,957 (-11, 27) | 73 / 3 / 68 | 1.9 → 1.6 (-0.3, 0.2) |
| 144 more | casual | 3,419 → 3,407 (-12, 32) | 68 / 2 / 74 | 1.3 → 1.3 (+0.1, 0.1) |

Skilled and medium play Act 1 alike. Every career finished it on both sides. No tier loses a processor for longer or finishes the
Telescope later. Casual finishes Full Load 30 days sooner (3) and Supply Line 33 days sooner (7) on the 144.

## Three timelines, every ideology

48 more fresh seeds (8007-8054), timelines 2 and 3 of `timelines --timelines 4`. Timeline 4 is left out: careers that won
before it don't play it.

| Player | Credits, k, 2 | Credits, k, 3 | Fleet strength, 2 | Fleet strength, 3 | Own ships, 2 | Own ships, 3 |
|---|---|---|---|---|---|---|
| skilled Nationalist | 1,205 +15 (13) | 1,405 -29 (12) | 215 -5.1 (1.8) | **229 -6.1** (2.0) | **7.85 -0.52** (0.14) | **8.60 -0.46** (0.12) |
| medium Nationalist | 1,184 +3 (15) | 1,228 -22 (11) | **198 -5.3** (1.7) | 197 -4.2 (1.8) | 6.42 -0.38 (0.15) | 6.17 -0.50 (0.17) |
| casual Nationalist | **621 -20** (5) | 640 -13 (5) | 142 -4.1 (1.7) | 135 -0.5 (1.6) | 2.21 -0.25 (0.12) | 2.04 -0.19 (0.11) |
| skilled Humanist | **1,429 +135** (32) | **1,595 +181** (38) | **189 +10.7** (2.9) | **207 +13.6** (3.2) | **6.44 +0.92** (0.23) | **7.75 +1.04** (0.25) |
| medium Humanist | **1,448 +87** (24) | 1,628 +18 (19) | 178 +4.6 (1.8) | 183 +2.3 (1.9) | 5.46 +0.27 (0.13) | 6.17 +0.06 (0.13) |
| casual Humanist | **667 -26** (5) | 669 -14 (5) | 129 -1.0 (1.4) | 122 -3.6 (1.2) | 1.98 -0.08 (0.10) | 2.17 -0.17 (0.10) |
| skilled Rationalist | 1,424 -14 (35) | 1,524 +95 (38) | 187 -1.3 (2.6) | 195 +6.9 (4.1) | 5.65 +0.06 (0.20) | 6.40 +0.79 (0.29) |
| medium Rationalist | 1,413 +23 (25) | 1,592 +8 (37) | 175 +2.9 (1.9) | 181 -1.1 (1.9) | 4.71 +0.12 (0.16) | 5.46 -0.17 (0.15) |
| casual Rationalist | **664 -23** (5) | 671 -13 (5) | 129 -1.4 (1.4) | 122 -2.6 (1.2) | 2.00 -0.06 (0.10) | 2.15 -0.12 (0.11) |

The Nationalist loss of ships holds on both sets of seeds (skilled, timeline 2, all 96: -0.45, 0.11). Timelines won moved
past 3 SE once: skilled Humanist in timeline 2, 0.04 → 0.21. Days a Data Center was short rose for every player here, from 1-19
to 3-62 a timeline.

## Hands-free play

The shipped program sets (`configs/sim/handsfree/`), 24 careers of eight timelines (8007-8030), by career. They were written for
main's order and are not retuned.

| Measure | Main | 604 | Fabricators first in row 5 |
|---|---|---|---|
| Credits a timeline, k | 334 | **-13.1** (1.0) | **-22.8** (3.7) |
| Fleet strength, timelines 2 on | 92.2 | **-6.5** (0.5) | -4.7 (1.9) |
| Fleet against wave 1, all timelines | 74.7% | **-6.7** points (0.9) | **-6.7** (1.6) |
| Achievements | 6.0 | -0.1 (0.3) | -0.5 (0.3) |

No career won a timeline on main or with the rows.

## Commands

    farm-seeds --at SHA 7959 48 OUT timelines --timelines 2 --player TIER --ideology nationalist --json
    farm-seeds --at SHA 7959 48 OUT generalist --tiers skilled,medium,casual
    python scripts/farm_pair.py base=OUT new=OUT
    python experiments/results/604_energy_shortage_order/read.py career|act1 BASE NEW

The browser check: `check.mjs`, its header.
