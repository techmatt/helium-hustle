# 545: the swarm sized to the players

Revision 238. The goal (Matt, Dec 28): the Resonator first falls about timeline 2 with optimal play, 4 for an
average player, 8 for a casual one. The ruling: [rulings/battle.md](../../../docs/rulings/battle.md).

`hh-sim timelines --ideology nationalist --json --stop-won`, tables by [read.py](read.py), the arms of
`configs/battle.json` by [arms.py](arms.py). Tuned on seeds 6657-6704, confirmed on the fresh 7217-7264, 48 careers an
arm. Strength is as shown, wave 1 reading 100 at intel rank 0. A difference is paired by seed, its standard error in
brackets.

## The first win

| Player | Aim | Before (544): median, 10th to 90th | After: median, 10th to 90th | After, both seed sets |
|---|---|---|---|---|
| Optimal: skilled, Nationalist | 2 | 2, 2 to 2 | **2**, 2 to 3 | 2 (56 of 96 in timeline 2, the rest in 3) |
| Average: medium, Nationalist | 4 | 2, 2 to 2 | **3.5**, 3 to 5 | 4, 3 to 6 (44 of 96 by timeline 3, 67 by 4) |
| Casual, Nationalist | 8 | 2, 2 to 3 | **never in 10** | never in 10 (0 of 96) |

Before is 0d743639 with its own players, after is d5e6c795 with 545's; fresh seeds 7217-7264, 48 careers each, the last column with
the tuning seeds 6657-6704 as well. Timeline 1 falls in every career.

| Player | Fleet at timeline 2's and 3's arrival, before | After | First beats wave 1 | First beats wave 2 |
|---|---|---|---|---|
| Skilled | 608 | 215, 266 | timeline 2 | timeline 2 |
| Medium | 436 | 167, 197 | timeline 2 | timeline 2 |
| Casual | 206, 223 | 127, 145 | timeline 2 | timeline 3 |

(Medians; strengths are each side's own shown units, and one unit after is worth 2.96 before.)

## Which scale

| `swarm_scale` | Medium (aim 4) | Skilled (aim 2) |
|---|---|---|
| 13.5 | 3 | 2 (42 of 48 in timeline 2) |
| 14 | 3.5 | 2 (32) |
| **14.2** | **4** | **2 (26)** |
| 14.5 | 4.5 | 3 (23) |
| 15 | 6 | 3 (12) |

Wave 3 is won about half the time by a shown strength of 198, and the change from hardly ever to nearly always takes about
15% of strength. Medium's fleet stops growing at timeline 3 (about 197), so its later wins are the battle's own spread: each
timeline is close to an even chance. That is why 3% of scale moves its median by half a timeline or more.

At 14.2 against 4.8 the even points, the mix rule and the odds read the same within half a point (`hh-sim battle even`),
so nothing else in the battle was refitted.

## The players

Fresh seeds, each at the new swarm. The old players are 544's.

| Player | What changed | Timeline 2 | Timeline 3 | First win, old and new player |
|---|---|---|---|---|
| Casual | rank 3 early, a second ship beside the first, sells what pays best | 70, +57 (2) | 73, +72 (1) | never, never |
| Medium | rank 3 early | 147, +20 (2) | 171, +26 (3) | never by timeline 8 in 26 of 48, 3.5 |
| Skilled | rank 3 early | 206, +9 (2) | 259, +10 (10; 14 careers) | 3, 2 |

- **Rank 3 early** (`alert`): from timeline 2, each run funds its way to Nationalist rank 3 (about year 2) until the alert
  bar is full. Rank 5 was worse than 3 for casual, and +6 against +15 for skilled.
- **The Telescope** stays where its return puts it (about year 17 to 25). Paid first of all, it cost casual 4 to 10.
- **Selling several goods** is most of casual's gain: with Helium-3 alone it stayed near 90 and practically never beat wave 1.
- **Skilled Nationalist is the strongest play found.** Deep in Aerospace alone is level with it (+3, SE 2); economy
  first was level (-2, +2); a skilled Humanist read 51 less and a Rationalist 44 less.
- With casual's `steer` on, medium's other knowledge adds nothing to it: speculator counters -5 to 0, bought power -10 to -14,
  `up to` program lines -2 to +2, a second project 0. What separates the two is looks: casual looks every 45 days.

| Casual looks every | Fleet, timelines 2, 3 and 4 | First win |
|---|---|---|
| 45 days (as shipped) | 127, 145, 151 | none of 48 in 10 timelines |
| 30 days | +30, +26, +21 | 3 of 48 |
| 15 days (medium's) | +46, +54, +52 | timeline 4 |

(15 days on seeds 6657-6704, the others on the fresh ones.)

## Deep against broad

Skilled at the shipped heavy (3 times a light's price, 3.6 times its strength), fleet strength at timeline 2's arrival, the mix
included, against skilled's own Earth Tech ticks (215). Fresh seeds.

| Plan | Against 215 |
|---|---|
| Deep: Industry alone | -13 (2) |
| Deep: Aerospace alone | +3 (2) |
| Deep: Society alone | -6 (2) |
| Broad: Industry and Aerospace | -8 (2) |
| Broad: Industry and Society | -10 (2) |
| Broad: Aerospace and Society | -4 (2) |

Averaged over the tracks, deep reads 209 and broad 207: +1.7 for deep (SE 1.2). The best of each, +6.6 (SE 2.0).

**No heavy is in that result.** No player reaches row 9 before it wins: the furthest track stands at row 5 or 6 at timeline
2's arrival and row 7 at most after. Every track reaches row 3 by itself, so every plan has all three lights. What
decides between the plans is the track's own passives, and Aerospace's combat strength is the best of them.

To see the heavy itself, 24 skilled careers were given the Ranger's row on timeline 2's first day:

| A heavy's strength, in lights | Against the same career with no row |
|---|---|
| 3 (its price) | -10 (2) |
| **3.6 (shipped)** | **+3 (3)** |
| 4.2 | +16 (3) |
| 4.8 | +18 (4) |

At its price's worth it would be a trap, as heavies of one color tilt the mix. At 3.6 it is level, at 4.2 a prize.

## Casual's growth

| Timeline | 2 | 3 | 4 | 6 | 8 | 10 |
|---|---|---|---|---|---|---|
| Fleet | 127 | 145 | 151 | 151 | 150 | 153 |
| Waves won | 1.23 | 1.88 | 2.00 | 2.00 | 2.00 | 2.00 |
| Credits earned, thousands | 937 | 1,170 | 1,217 | 1,244 | 1,228 | 1,241 |
| Credit record's multiplier | 1.27 | 1.33 | 1.35 | 1.36 | 1.36 | 1.36 |

What passes from timeline to timeline is used up by timeline 4: each one is the same as the last.

| Arm (seeds 6657-6704) | Casual, timelines 2 to 4 | Casual's first win | Medium's |
|---|---|---|---|
| `launch_bonus_max` 3 (now 1.5) | +25, +33, +33 | 5 of 48 in 10 timelines | 3 (from 4) |
| `launch_bonus_half` 300 (now 600) | +9, +13, +13 | none in 6 | not read |

The launch bonus gives every player about the same share more, so it moves medium by a timeline and leaves casual where it was
against it. Neither value ships.

**A credits record that keeps paying** (a proposal, not shipped; 24 careers, seeds 6657-6680). The credits record gives
`bonus × C / (C + half)`, 1 and 3 million now: casual is at ×1.33 by timeline 3 and ×1.36 for good.

| Casual, `swarm_scale` 14.2 | 2 | 3 | 4 | 6 | 8 | 10 | First win | Medium | Skilled |
|---|---|---|---|---|---|---|---|---|---|
| As shipped (48 careers) | 129 | 145 | 150 | 153 | 152 | 152 | none in 10 | 4 | 2 |
| Bonus 12, half 24 million | 129 | 151 | 168 | 180 | 187 | 190 | 7 of 24, timelines 6 to 10 | 3 | 2, every career |

(From timeline 7 the second row is the careers still going, the winners gone, so it reads a little low.)

It is the one arm in which casual grows from timeline to timeline, with timeline 2 where it was. It speeds medium up by a timeline, and
a stronger swarm to win that back doesn't work: at bonus 18 and `swarm_scale` 17 casual earned 2.6 million credits a timeline, twice
today's, and its fleet still leveled off at 171, none of 24 winning in 12 timelines. Credits past a point buy little fleet for a
player who looks this seldom.

## Earth Tech rows

The median career's furthest row on each track at the arrival (fresh seeds, careers not yet won).

| Player | Timeline | Industry | Aerospace | Society | Fringe |
|---|---|---|---|---|---|
| Casual | 1 | 4 | 4 | 3 | 0 |
| | 2 | 5 | 5 | 4 | 0 |
| | 3 | 4 | 6 | 4 | 0 |
| | 4 to 10 | 5 | 7 | 4 | 0 |
| Medium | 1 | 4 | 4 | 3 | 0 |
| | 2 | 4 | 6 | 4 | 0 |
| | 3 to 8 | 5 | 7 | 4 | 0 |
| Skilled | 1 | 4 | 4 | 3 | 0 |
| | 2 | 4 | 5 | 3 | 0 |
| | 3 | 4.5 | 6 | 4 | 0 |

No career of any player passed row 5, 7, 4 and 0. Skilled wins before it goes further.

## Platform Vote

Its set (`configs/sim/achievements/platform_vote`), given a medium career at a timeline's start for that one timeline, seeds
6657-6668 at the shipped swarm: earned on **2 of 12** careers in timeline 2 and **9 of 12** in timeline 3, always in the first run,
between day 1,665 and 2,522. Timeline 3 fits, so the line in [rulings/achievements.md](../../../docs/rulings/achievements.md) stands.
