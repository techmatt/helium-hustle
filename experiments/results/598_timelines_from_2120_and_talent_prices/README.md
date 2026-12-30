# 598: every timeline from 2120, talent points ×1.5

Revision 263. Rules: [timeline.md](../../../docs/rules/timeline.md), [cortex.md](../../../docs/rules/cortex.md).
Screen check: `check.mjs`, here.

## The read

48 fresh seeds (7743-7790), the same on every side, Nationalist; medium and skilled over 3 timelines, casual over 6
(`hh-sim timelines --json`, farmed). Nothing was tuned on it.

- **base:** main at a90f1637 (revision 262).
- **calendar:** every timeline from 2120, tracks at 50,000, the Telescope's new rate, nothing else.
- **both:** the calendar, points at ×1.5, Logic's Introspect half at +50%, the two deadlines at 2190.

**First win (the Resonator beaten), and waves.** Careers of 48; "waves 1 / 2 / 3" are the careers that beat at least
that many in the timeline.

| Tier | Side | Ever won a timeline | Timeline 2, waves 1 / 2 / 3 | Timeline 3, waves 1 / 2 / 3 |
|---|---|---|---|---|
| skilled | base | 48 (median timeline 2) | 48 / 48 / 33 | 48 / 48 / 48 |
| | calendar | 0 | 47 / 6 / 0 | 44 / 5 / 0 |
| | both | 0 | 37 / 0 / 0 | 36 / 0 / 0 |
| medium | base | 15 | 48 / 48 / 2 | 48 / 48 / 14 |
| | calendar | 0 | 43 / 1 / 0 | 47 / 0 / 0 |
| | both | 0 | 42 / 0 / 0 | 44 / 0 / 0 |
| casual | base | 0 | 47 / 5 / 0 | 48 / 8 / 0 |
| | calendar | 0 | 8 / 0 / 0 | 10 / 0 / 0 |
| | both | 0 | 0 / 0 / 0 | 2 / 0 / 0 |

Casual to timeline 6: base beats wave 1 in all 48 and wave 2 in about 16 each timeline; both, wave 1 in 1 or 2.
Three timelines can't show a median first win of 4, so medium's place against that target is known only as "later than 3".

**The tiers' means.** Timeline 1 barely moves (it already ran from 2120), so timelines 2 and 3 (casual's 6 is like its 3):

| Tier | Side | Credits k, t1 / t2 / t3 | Fleet strength | Of it, player-made | Insight made | Peak points spent (median) |
|---|---|---|---|---|---|---|
| skilled | base | 751 / 1,610 / 1,969 | 87 / 209 / 243 | 40 / 141 / 173 | 4,912 / 9,579 / 6,770 | 6 / 9 / 10 |
| | calendar | 759 / 1,146 / 1,274 | 88 / 147 / 146 | 40 / 68 / 74 | 4,766 / 6,808 / 6,023 | 6 / 8 / 8 |
| | both | 731 / 1,019 / 1,045 | 85 / 132 / 124 | 38 / 52 / 41 | 5,558 / 6,797 / 6,679 | 5 / 6 / 6 |
| medium | base | 726 / 1,464 / 1,521 | 99 / 187 / 200 | 48 / 120 / 129 | 5,791 / 11,192 / 7,736 | 7 / 10 / 10 |
| | calendar | 722 / 1,182 / 1,197 | 100 / 139 / 144 | 48 / 58 / 60 | 5,518 / 7,406 / 7,798 | 7 / 8.5 / 9 |
| | both | 696 / 1,070 / 1,132 | 99 / 135 / 137 | 47 / 54 / 56 | 6,373 / 7,240 / 7,247 | 5 / 6 / 6 |
| casual | base | 394 / 812 / 952 | 67 / 145 / 149 | 20 / 58 / 69 | 19,338 / 31,801 / 23,547 | 12 / 16 / 16.5 |
| | calendar | 393 / 669 / 704 | 69 / 108 / 107 | 21 / 43 / 42 | 19,054 / 22,876 / 17,741 | 12 / 15 / 14 |
| | both | 371 / 618 / 636 | 65 / 95 / 100 | 19 / 39 / 40 | 18,674 / 22,625 / 18,518 | 8 / 9 / 9 |

(Item 600: "player-made" isn't the player's own ships alone. It counts what launches and Drydocks add to Earth's yards, and for a
career that beat wave 1 and then fell it is read after that wave. The split by builder: [600](../600_fleets_for_eighty_years/README.md).)

An even fleet needs about 213 strength to beat all three waves and about 157 for the first two (played, 559).

**Everything else past 3 SE in timelines 2 and 3, both against base** (the calendar alone moves nearly all of it):

- all tiers: runs −0.4 to −1.4 (about one fewer); launches −128 to −444; Earth's ships −1 to −11; the player's own ships −1.0
  (casual), −2 (medium), −4 to −5.5 (skilled); the launch bonus −0.13 to −0.47; the fleet mix −2 to −9 points; the alert
  level's share of full output 90-96% → 84-91%; the scouts' intel rank +0.7 to +1.2; one Orbital Drydock fewer from timeline 3
- casual: Earth Tech made −28% and −45%; command credits −34% and −37%; its first launch comes about 30 days sooner from timeline 3
- medium and skilled: Promotes −17% to −36%; command credits −18% to −30%; skilled's Earth Tech made −25% in timeline 3
- timeline 1: the alert share +2 points (the Telescope's new rate); medium and skilled make about 1,400 more Earth Tech and 600 more
  Insight; medium's credits −4%, casual's −6%

## How much the players' own pace explains

The generalist judges which ship it can finish, and what its Earth Tech ticks are worth, by a pace over days since 2100, so in every
timeline it now counts 20 years it never played. A fourth arm, never committed, is *both* with those two paces counted from
2120 and nothing else changed (same seeds):

| Tier | Strength, both → corrected, t2 / t3 | Careers that won a timeline | Beat wave 1, t2 / t3 |
|---|---|---|---|
| skilled | 132 → 126 / 124 → 124 | 0 → 0 | 37 → 30 / 36 → 31 |
| medium | 135 → 131 / 137 → 136 | 0 → 0 | 42 → 38 / 44 → 37 |
| casual | 95 → 99 / 100 → 96 | 0 → 0 | 0 → 1 / 2 → 1 |

So the miscount explains none of the drop: corrected, the fleets are as weak or a little weaker.

## Credits lost, and the four achievements

Share of a timeline's credits lost, *both* against base (the calendar's part in brackets):

| Tier | t1 | t2 | t3 | t4 | t5 | t6 |
|---|---|---|---|---|---|---|
| casual | 6% (0) | 24% (18) | 33% (26) | 34% (27) | 35% (30) | 35% (29) |
| medium | 4% (0) | 27% (19) | 26% (21) | | | |
| skilled | 3% (−1) | 37% (29) | 47% (35) | | | |

Careers of 48 that earned it, base / calendar / both:

| Achievement | casual | medium | skilled |
|---|---|---|---|
| Timeline Tycoon (850,000 credits) | 48 / 0 / 0 | 48 / 48 / 48 | 48 / 48 / 48 |
| Perpetual Motion (650,000, hands-free) | 0 / 0 / 0 | 0 / 0 / 0 | 0 / 0 / 0 |
| Conscience Vote | 0 / 0 / 0 | 0 / 0 / 0 | 0 / 0 / 0 |
| Broad Front | 0 / 0 / 0 | 0 / 0 / 0 | 0 / 0 / 0 |

Casual's best timeline makes 752,000 credits in *both* (1,204,000 before). These players never play hands-free and don't aim at the
ideology projects or at breadth, so their zeros say nothing about the last three.
