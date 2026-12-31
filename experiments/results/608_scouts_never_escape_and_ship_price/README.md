# 608: scouts never escape, then one sizing by ship price

(618: every "Insight made" and "Insight kept" here reads low from timeline 2 on, by the Insight the timeline began with; `scripts/farm_pair.py` is fixed.)

48 fresh seeds (8247-8294), paired, Nationalist: skilled over 4 timelines, medium 6, casual 8. Base: main at 895aa92c
(revision 270). Each step holds the one before: part 1 (the scouts), parts 1 and 2 (A Ship of Your Own's 2,000 Science
for its second ship), then the ship price 1.5 (was 2.04). The sim players are as they were.
Every timeline and measure, with paired differences and SEs: [tables.md](tables.md) (`read.py DIR base,part1,parts12,price`).

## The three steps

| Tier | First won by timeline | Main | Part 1 | Parts 1 and 2 | Price 1.5 |
|---|---|---|---|---|---|
| skilled | 2 / 3 / 4 | 26 / 37 / 43 | 6 / 12 / 14 | 3 / 12 / 17 | **22 / 42 / 46** |
| medium | 2 / 3 / 4 | 6 / 8 / 11 | 2 / 2 / 3 | 0 / 1 / 3 | **10 / 24 / 32** |
| medium | 5 / 6 | 16 / 18 | 4 / 5 | 3 / 3 | **37 / 40** |
| casual | by 8 | 0 | 0 | 0 | **0** |

| Timeline 2 | Tier | Main | Part 1 | Parts 1 and 2 | Price 1.5 |
|---|---|---|---|---|---|
| Waves won | skilled | 2.54 | **-0.48** | **-0.60** | -0.08 |
|  | medium | 2.12 | **-0.29** | **-0.42** | +0.08 |
|  | casual | 0.96 | **-0.25** | **-0.65** | **-0.33** |
| Fleet at wave 1 | skilled | 209 | +0.00 | **-7.10** | **+21.1** |
|  | medium | 194 | +0.00 | **-9.80** | **+12.4** |
|  | casual | 139 | +0.00 | **-6.99** | -1.43 |
| Own ships | skilled | 68.8 | +0.00 | +1.56 | **+33.4** |
|  | medium | 54.7 | +0.00 | +0.34 | **+23.4** |
|  | casual | 17.2 | +0.00 | +1.77 | **+9.59** |
| Earth's yards | skilled | 71.7 | +0.00 | **-4.90** | **-5.86** |
|  | medium | 73.4 | +0.00 | **-5.34** | **-5.39** |
|  | casual | 73.7 | +0.00 | **-5.73** | **-5.29** |
| Launches and Drydocks | skilled | 68.3 | +0.00 | **-3.77** | **-6.49** |
|  | medium | 66.1 | +0.00 | **-4.80** | **-5.62** |
|  | casual | 47.6 | +0.00 | **-3.04** | **-5.72** |
| Intel rank | skilled | 0.33 | **+0.75** | **+0.98** | **+0.62** |
|  | medium | 0.19 | **+0.79** | **+0.94** | **+0.71** |
|  | casual | 0.73 | **+0.92** | **+1.25** | **+0.92** |
| Days at 4 | skilled | 538 | **+518** | **+635** | +330 |
|  | medium | 443 | **+441** | **+576** | **+337** |
|  | casual | 682 | +472 | **+590** | +455 |
| Credits k | skilled | 1,217 | -1.11 | +14.8 | -31.3 |
|  | medium | 1,199 | **-6.68** | **-28.1** | -25.3 |
|  | casual | 603 | **-3.76** | -4.54 | **-18.7** |
| Insight made | skilled | 45,095 | -52.3 | +574 | -2,126 |
|  | medium | 24,488 | **-77.0** | -134 | +156 |
|  | casual | 14,111 | **-81.4** | -7.82 | -28.7 |
| Earth Tech made | skilled | 5,563 | -2.22 | -338 | -300 |
|  | medium | 4,081 | -4.92 | -42.4 | +384 |
|  | casual | 23,473 | -199 | +950 | +219 |
| Scout Study k, if held | skilled | 0.80 | **+0.75** | **+0.90** | **+0.61** |
|  | medium | 0.65 | **+0.61** | **+0.76** | **+0.52** |
|  | casual | 0.90 | **+0.52** | **+0.83** | **+0.63** |

**Bold** is past 3 SE, each against main. A career counts up to its second win, so later timelines' averages lose the strongest players.

Part 2 alone costs a fleet of timeline 2 about 7 to 10 strength, one light ship: the free one counted among Earth's yards. Part 1 changes no
fleet, only the intel. At the final price skilled and medium win about as many waves in timeline 2 as on main, by their own ships; casual,
who builds two or three, wins fewer (0.63 against 0.96).

## The price

Medium alone, 4 timelines, on spent seeds (6657-6704, 7863-7910, 7911-7958), parts 1 and 2 in, by `farm/p*.json`:

| Price | Credits a light | Against 2.04 | Careers | First won by 3 | First won by 4 |
|---|---|---|---|---|---|
| 1.8 | 72,900 | 12% cheaper | 48 | 15% | 21% |
| 1.7 | 68,850 | 17% | 144 | 15% | 26% |
| 1.6 | 64,800 | 22% | 144 | 22% | 35% |
| **1.5** | **60,750** | **26%** | **144** | **37%** | **48%** |
| 1.45 | 58,725 | 29% | 144 | 42% | 63% |
| 1.4 | 56,700 | 31% | 96 | 55% | 74% |
| 1.1 | 44,550 | 46% | 48 | 100% | 100% |

12% cheaper is far too dear once scouts stay. 1.5 was frozen as the dearest price at about half, the harder side of an even choice.
The fresh 48 came out high (24 by timeline 3, 32 by 4: 67%, 2.3 SE over the search), so 144 more fresh seeds (8495-8638) were
read at the same price, with the rule set first: 1.5 stays if, over all 192, 40 to 60% have won by timeline 4 and under half by 3.
They gave 53 by 3 and 74 by 4 (51%); **all 192 fresh: 40% by 3, 55% by 4**, so it stayed.

## Earth's default fleet

`scouts::default_read`: timeline 1's Earth with no help. Fire tuned on seeds 1-120 (on 1-40 also 0.0008, 0.0012, 0.0025 and 0.0032), then read
at the chosen 0.0016 on 200 fresh (8295-8494).

| Fire | Came | Destroyed | Days at 4 | Intel rank | Mean years, flights 1 to 5 |
|---|---|---|---|---|---|
| 0.0014 | 11.4 | 10.2 | 14.6% | 3.3 | 6.2, 8.2, 4.6, 4.3, 3.0 |
| **0.0016** | 11.6 | 10.7 | 12.1% | 2.9 | 5.5, 7.2, 4.1, 3.9, 2.7 |
| 0.0018 | 12.1 | 11.2 | 10.7% | 2.7 | 5.0, 6.5, 3.7, 3.7, 2.6 |
| 0.0022 | 12.5 | 11.5 | 9.5% | 2.2 | 4.3, 5.0, 3.4, 3.1, 2.3 |
| **0.0016, fresh** | **11.5** | **10.4** | **11.6%** | **2.8** | **5.5, 7.0, 4.1, 3.8, 2.8** |

The rule: the weakest fire at which every flight falls, on average, inside the 8 years to the next. At 0.0014 flight 2 doesn't.
Days at 4 come almost all from a single flight of four; two flights add up to it on 0.1% of days or fewer. **Hardest:** flight 2, up
to four scouts before the yards have grown. Then flight 1. **Easier:** each one after. Flight 6 comes too late to be fought down: about
one of its scouts in seven falls before the arrival.

A skilled player's scouts live 3.2, 1.9, 1.2, 1.3 and 0.8 years in timeline 2 (flights 1 to 5) against the default's 5.5, 7.0, 4.1,
3.8 and 2.8, with intel rank 1.0 at the arrival against 2.8. In timeline 1, where no one has ships of their own, launches and Nationalist rank take the intel rank to 2.2.

## What else part 1 moves

- **The First Kill** in timeline 1: median 2168.7 (skilled), 2169.2 (medium) and 2165.5 (casual), the last career 2174.6, so 25 years or more before the arrival (before: 2167.9, 2167.6 and 2163.3); none before the first run after
  First Contact. The first scout came in a gap in 13, 17 and 14 careers of 48; before, 12, 15 and 1 of them told both stories together, now none.
  A second flight in that same gap, which is hunted: 1 career of 144.
- **Scout Study:** no sim player takes the row. Held all timeline, it would make about twice the science: 0.65k to 1.26k (medium,
  timeline 2), 0.80k to 1.55k (skilled); at the final price 1.17k and 1.41k.
- **Quests:** Busy Skies and First Encounter still finish in timeline 2 for skilled and medium; casual's moved from 2.0 to 2.3 and
  2.7 at the final price. A Ship of Your Own is timeline 2 for all.
- **Achievements** (careers of 48, main, part 1, final): Iron Wall skilled 10, 0, 21, medium 1, 1, 8; Overwhelming Force skilled 10, 1, 31,
  medium 0, 0, 2; Full Roster medium 39, 42, 45, casual 0, 0, 42. The last is the price, not the scouts.
- **Drydocks** fall from 2 a timeline to 1 at the final price: the players weigh one against a ship of their own.

The browser check: `check.mjs`.
