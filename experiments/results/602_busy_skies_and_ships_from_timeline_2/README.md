# 602: Busy Skies and the player's own ships start in timeline 2

(618: every "Insight made" and "Insight kept" here reads low from timeline 2 on, by the Insight the timeline began with; `scripts/farm_pair.py` is fixed.)

48 fresh seeds (7911-7958), each tier, timelines 1 and 2, Nationalist. Base: main at 8385e6d1 (revision 265). Each cell is
base → 602, the paired difference with its SE; **bold** is past 3 SE. These replace 601's timeline 1 numbers for the
final wave sizing. No price, wave or yard number was tuned.

## Fleet strength as wave 1 comes

| Tier | Timeline | All | Player's own ships | Earth's yards | Launches and Drydocks |
|---|---|---|---|---|---|
| skilled | 1 | **134 → 103** (-31.3, 1.0) | **27.7 → 0** | **65.4 → 61.3** (-4.2, 0.3) | 41.0 → 41.6 (+0.6, 0.4) |
| skilled | 2 | **201 → 214** (+13.1, 1.5) | 70.1 → 73.6 (+3.5, 1.3) | **66.7 → 71.9** (+5.2, 0.3) | **64.1 → 68.4** (+4.3, 0.4) |
| medium | 1 | **131 → 101** (-29.7, 0.9) | **26.0 → 0** | **64.2 → 60.7** (-3.6, 0.4) | 41.2 → 41.1 (-0.2, 0.4) |
| medium | 2 | **187 → 196** (+8.6, 1.6) | 57.9 → 59.5 (+1.6, 1.1) | **67.4 → 71.3** (+3.9, 0.5) | **61.2 → 64.3** (+3.1, 0.7) |
| casual | 1 | **107 → 92** (-15.0, 1.3) | **7.5 → 0** | **66.7 → 60.5** (-6.2, 0.6) | **33.0 → 31.7** (-1.3, 0.4) |
| casual | 2 | **134 → 142** (+8.3, 1.5) | 20.3 → 20.7 (+0.4, 1.1) | **68.9 → 74.1** (+5.2, 0.6) | **44.6 → 47.2** (+2.6, 0.5) |

Timeline 2 gains about one of Earth's ships (skilled +1.0, medium +0.8, casual +0.4). A Ship of Your Own's second ship is
a likely source: it is given once a career, joins without being a completion, and used to land in timeline 1. No arm changed only that.

## The rest

| Tier | Timeline | Credits, k | Insight made | Earth Tech | Waves won |
|---|---|---|---|---|---|
| skilled | 1 | **648 → 723** (+75, 8) | **30,712 → 35,348** (+4,636, 275) | 8,624 → 8,927 (+303, 176) | 0 |
| skilled | 2 | **1,168 → 1,208** (+40, 13) | 47,244 → 47,177 (-67, 577) | 5,390 → 5,244 (-146, 265) | **2.29 → 2.64** (+0.35, 0.09) |
| medium | 1 | 697 → 719 (+22, 10) | **20,081 → 23,622** (+3,541, 284) | **8,835 → 13,051** (+4,216, 258) | 0 |
| medium | 2 | 1,179 → 1,203 (+24, 11) | **25,649 → 24,790** (-859, 195) | 4,235 → 4,127 (-108, 204) | 2.02 → 2.17 (+0.15, 0.07) |
| casual | 1 | **425 → 457** (+32, 7) | 12,045 → 12,364 (+319, 150) | **22,323 → 33,064** (+10,741, 632) | 0 |
| casual | 2 | 610 → 617 (+7, 5) | 14,031 → 14,085 (+54, 77) | 22,430 → 21,716 (-714, 445) | 0.83 → 0.91 (+0.08, 0.07) |

| Tier | Credits left at timeline 1's end, k | Timeline 1's fleet at or past wave 1's strength |
|---|---|---|
| skilled | 47.8 → 59.8 (+12.0, 11.4) | 45 → 11 of 48 |
| medium | 48.9 → 63.9 (+15.1, 10.1) | 42 → 9 of 48 |
| casual | **19.6 → 39.9** (+20.3, 5.1) | 8 → 0 of 48 |

Careers that finished each quest in timeline 1 / timeline 2, with the median year:

| Tier | Busy Skies, base | Busy Skies, 602 | A Ship of Your Own, base | A Ship of Your Own, 602 |
|---|---|---|---|---|
| skilled | 44 (2195) / 4 (2185) | 0 / 48 (2183) | 48 (2178) / 0 | 0 / 48 (2161) |
| medium | 43 (2193) / 5 (2186) | 0 / 48 (2185) | 48 (2172) / 0 | 0 / 48 (2148) |
| casual | 4 (2198) / 33 (2193) | 0 / 47 (2190) | 38 (2190) / 10 (2161) | 0 / 48 (2161) |

Also past 3 SE: skilled won timeline 2 in 64% of careers, from 29% (+0.35, 0.09), and its net credits there rose 35k (SE 10k).
In timeline 1 skilled ran 1,364 more Promotes (SE 148), 41 more launches and 0.17 fewer runs; medium's net credits fell 61k
(SE 9k) and it peaked at 7.5 talent points, from 7.0; casual made 35 more launches. Credits from commands fell a little at
every tier, Introspect and what ATLAS took rose for skilled and medium, and no credits sat in unfinished ships (28k to 68k before).

## Timeline 1's last credits

They are lost now (ruling 526 kept). Their share of Earth's fleet in the base, read by playing the base with
`scouts.last_credits_points=0`: skilled -0.2 of 134 (SE 0.4), medium +0.2 of 131 (0.2), casual +0.1 of 107 (0.1). Nothing measurable.

## The sim players' change alone

602's rules with 601's players, then with 602's: paired on the same seeds, no measure moved past 3 SE at any tier. In
timeline 1 the fleet reads 103 with either skilled player, 101 to 102 with medium's, 92 to 93 with casual's. The old player
priced a Drydock or Earth Tech points by ships that weren't on sale; the new one counts them at nothing while no ship is open.

## Run it again

`read.py DIR` prints the tables above that `python scripts/farm_pair.py base=... new=...` doesn't; DIR holds
`SIDE.TIER.jsonl` for `base`, `nocredits`, `rule` and `new` (no longer kept: farm them again with `docs/farming.md`,
*A before/after read*). `check.mjs` is the browser check.
