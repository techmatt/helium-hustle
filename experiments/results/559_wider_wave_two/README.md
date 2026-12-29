# 559: a bigger step from wave 1 to wave 2

Revision 245, against 9a90bad1 (244). The rules: [rules/arrival.md](../../../docs/rules/arrival.md), *Patterns*; the ruling:
[rulings/battle.md](../../../docs/rulings/battle.md), *Wave strength for strong play*.

## The waves

Rank 0. Fleet needed is what beats that wave and every one before it. *Played*: the strength at which half the arrivals do, the mean of six
even fleets of 6 to 24 ships (in brackets, 90% of them); `fights.py chain`, 20 seeds a point before and 30 after.

| Wave | | Monoliths, Lancers, Drones | Units in all | Shown | `threat` | Even fight at | Needed, formula | Needed, played |
|---|---|---|---|---|---|---|---|---|
| 1 | unchanged | 3, 6, 26 | 36 | 100 | 0.3232 | 1.07 of shown | 100 | 107 (113) |
| 2 | before | 3, 7, 29 | 40 | 112 | 0.331 | 1.03 | 138 | 136 (142) |
| | after | 5, 9, 40 | 55 | 155 | 0.320 | 0.97 | 170 | 157 (165) |
| 3 | before | 6, 12, 52 | 72 | 216 | 0.300 | 0.99 | 228 | 217 (229) |
| | after | 5, 8, 45 | 60 | 180 | 0.305 | 1.01 | 222 | 213 (223) |

Units in all count the Scout of waves 1 and 2, and wave 3's Surveyor and Resonator.

**Why wave 3 shows 180, not 190.** At 190 (5, 10, 48) medium's Resonator fell later on the tuning seeds: 20 careers later, 5 earlier, and 9
never in 8 timelines against 1. At 5, 9, 45 it was 14 later, 6 earlier, 4 never. Main's own fleets, replayed through trial waves
(`fights.py replay`), put 5, 8, 45 level with the old wave 3 for medium.

## Careers

`timelines --ideology nationalist --json --stop-won`, new games, 48 fresh paired seeds (7399-7446), medium and casual 8 timelines, skilled 4;
tabled by [read.py](read.py). "Never" is within those timelines.

| Tier | | First win over wave 1 | Over wave 2 | Waves 1 and 2 first beaten in one arrival | Resonator, median | Resonator, by timeline |
|---|---|---|---|---|---|---|
| Skilled | before | 2: 48 | 2: 48 | 48 of 48 | 2 | 2: 29, 3: 19 |
| | after | 2: 48 | 2: 48 | 48 of 48 | 2 | 2: 32, 3: 15, 4: 1 |
| Medium | before | 2: 48 | 2: 48 | 48 of 48 | 3 | 2: 2, 3: 23, 4: 9, 5: 2, 6: 7, 7: 2, 8: 2, never: 1 |
| | after | 2: 48 | 2: 48 | 48 of 48 | 3 | 2: 1, 3: 30, 4: 4, 5: 3, 6: 3, 7: 6, never: 1 |
| Casual | before | 2: 47, 3: 1 | 2: 22, 3: 17, 4: 5, 5: 3, 6: 1 | 22 of 48 | never | never: 48 |
| | after | 2: 47, 3: 1 | 2: 4, 3: 3, 4: 4, 5: 6, 6: 3, 7: 7, 8: 4, never: 17 | 4 of 48 | never | never: 48 |

The Resonator, career by career: skilled 8 earlier, 35 the same, 5 later; medium 12, 27 and 9.

**Medium's share didn't move**, because its fleet more than doubles between timelines: 91 in timeline 1, which always falls, then 188 in
timeline 2, the weakest of the 48 at 175. That is past the 165 that beats waves 1 and 2 nine times in ten. To beat wave 1 and usually lose to
wave 2 it would have to arrive at about 113 to 150: ×1.2 to ×1.65 from timeline 1, not ×2.1. On the 48 tuning seeds, wave 2 the same, one
medium career of 48 lost to it in timeline 2.

**Casual** meets the goal: 141 in timeline 2 beats wave 1 and loses to wave 2 in 43 of 47. It still beats wave 2 in 12 to 15 careers of 48 a
timeline from timeline 5. Its fleet at timeline 8 is 149 (was 155), with fewer waves won: 1.20 a timeline (was 1.79).

## What got harder to earn

Careers of 48 that earned it, before and after. Nothing was retuned.

| | Skilled | Medium | Casual |
|---|---|---|---|
| Iron Wall (win wave 2 losing no ship) | 46 → 3 | 48 → 2 | 11 → 0 |
| Second Wave Broken (beat wave 2: Earth Tech ×1.1) | 48 → 48 | 48 → 48 | 48 → 31 |
| The Resonator (beat wave 3) | 48 → 48 | 47 → 47 | 0 → 0 |
| Overwhelming Force (win a wave at 2.35 times its strength) | 0 → 0 | 0 → 0 | 0 → 0 |

Overwhelming Force is about as hard as before: wave 1, the easiest to win at that ratio, is unchanged. The timeline records' wave bonus (10% a
wave won) is worth less only to casual. No career here is hands-free, so Unmanned Defense (any wave won) wasn't read; it can still be earned on wave 1.

## Scripts

[fights.py](fights.py): even points, fleets needed, and main's fleets replayed through a trial wave. [read.py](read.py): the career tables.
Space's battle ahead and the battle summary at the new sizes: 555's `check.mjs`, all ok.
