# 354: the live autoplay, checked, and a stronger default player

Dated write-up (2026-12-13, rules revision 131).

## Does the live autoplay act?

Yes. In a `vite preview` build of main (37dbd46), a new game with Autoplay On (Click
through on, 200x) played Act 1 through the Telescope in about 20 s of wall time (28 buildings,
12 research and six main quests by career day ~1,800) and went on through Act 2's quests,
retirements and timeline 1's arrival. Its quests matched the native generalist's on the same
rules (`hh-sim generalist`, `timelines`), so the page and the sim agree. Click through
resumes the speed set after each screen. Neither the browser driver nor the sim player issues
a stale command id: the generalist writes grouped commands (`buy` on `titanium`, 351) and
nothing it plays uses the Add row (348) or Overclock Protocols (350).

What looks broken is the player. Two kinds of weak play, read with `hh-sim trace --economy`:

- **Act 2's first runs build next to nothing.** The special-case table's project (the
  Blueprint Archive, 2,000 credits and 300 science) took every credit while open: no credits
  were held for the target building. On one processor at a few credits a day the run bought
  no titanium and no building for its whole length (seed 1: run 2 of timeline 1, ~1,100 days,
  still one Solar Panel and one Data Center), and the next run again until day ~600. In the
  page this reads as an autoplayer that has stopped working. So Experiments Service (own a
  Proving Grounds) took until 2138.
- **Act 1 is slow but bounded by land and credits, not by a rule the player skips.** The
  first Solar Panel comes on day 51 (its second copy costs 30 credits and 9 titanium at 1.5x
  scaling); the Telescope stretch (~1,500 to ~3,500) waits on bottleneck makers priced past the
  land on hand. Two trial knobs changed nothing in Act 1 on 8 seeds and were dropped: growth
  under the Telescope project at any payback, and another maker of the project's slowest cost.
  Shorter looks (`max_gap` 3 or 1) brought the first quests a few days sooner but the
  Telescope later (median career day 3,620 and 5,236 against 3,486).

## The player chosen: `strong`

The generalist as skilled plus `table_hold=1` (`agents::STRONG_KNOBS`): the table's project
holds back the target building's price and the next research's science like any other
project, and is funded from the excess. A new tier, the page's default Player
(`web/src/autoplay.ts` `DEFAULT_PLAYER`). Skilled itself is unchanged, so the checkpoints
(restamped only) and every read sized on skilled keep their player.

The expert was the other candidate. On the same 16 paired seeds (5291-5306, two timelines) it
reached Experiments Service sooner than skilled (2122 against 2138 on all 16) but everything
after later (Artificial Cognition and Feed the Yards later on 15 and 14 seeds of 16; Earth's Armada and First Encounter in timeline 2 on
none of 16 against all 16), and its Telescope median 3,588 against 3,520. Not the default.

strong's Act 2 first run still idles early (seed 1: its first Solar Panel on run day 252): with
no building target the Archive takes the credits the run's cheap research needs as science.
A trial `table_hold=2` that held those too bought that panel on day 140, but on the pick seeds
it read worse than `table_hold=1` (Experiments Service later on 10 of 16; 15 earlier, 24 later,
57 tied in all) and was reverted.

## Before and after (fresh seeds 5307-5322, two timelines)

`timelines --timelines 2 --json`, skilled at 37dbd46 (the shipped default) against strong at
d5a16b0. Act 1 by career day; Act 2 by the timeline's calendar year (a retirement skips
years, so the year is the game's day there). Per quest, the seeds where strong got there
earlier, later, or tied (same year or neither): `measure.py` below.

| quest | timeline | skilled median | strong median | strong earlier | later | tied |
|---|---|---|---|---|---|---|
| Telescope (Act 1 end, day) | - | 3516 | 3516 | 0 | 0 | 16 |
| Experiments Service | 1 | 2138 | 2122 | 16 | 0 | 0 |
| Artificial Cognition | 1 | 2173 | 2166 | 16 | 0 | 0 |
| Feed the Yards | 1 | 2175 | 2166 | 16 | 0 | 0 |
| Earth's Armada | 2 | 2178 | 2174 | 11 | 5 | 0 |
| First Encounter | 2 | 2200 | 2200 | 0 | 0 | 16 |

All quests: earlier on 59 seed-quests, later on 5, tied on 32. The pick's own read (5291-5306,
skilled with `table_hold=1` at da65764) was 61 / 3 / 32.

Files: `measure.py` (the table), `autoplay_check.mjs` (the browser check). The JSON lines are
in `out/keep/354_autoplay_fix_and_better_player/`.
