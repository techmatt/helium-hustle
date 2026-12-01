# 191: market and boredom rules, econ as the skilled tier, the Telescope re-sized

Rules 61 → 62 (docs/rules-history.md). Dev seeds 100-103; sizing seeds 3511-3518; fresh
seeds 3519-3526 (docs/simulator.md, *Seeds*).

## The reads

```sh
# the sizing read (size_off_3511.txt): what run 3 funds of a Telescope that never completes
hh-sim axes --skills skilled --axes nationalist,humanist,rationalist --seeds 8 --first-seed 3511 --window 100000 --follow --last-run 3 --bank --max-ticks 20000 --knobs tool=0,promote=0
# the final reads (fresh_off_3519.txt, fresh_on_3519.txt): the arc on the new costs, the reference opening beside it
hh-sim axes --skills skilled --axes nationalist,humanist,rationalist --seeds 8 --first-seed 3519 --window 100000 --follow --last-run 3 --reference --max-ticks 20000 --knobs tool=0,promote=0
hh-sim axes --skills skilled --axes nationalist,humanist,rationalist --seeds 8 --first-seed 3519 --window 100000 --follow --last-run 3 --reference --max-ticks 20000
```

Release build, 6 threads: a tools-off career takes about 25 s of wall time (the 24 in about
2 minutes), a tools-on one about 85 s (the 24 in about 6.5 minutes: more strategies to roll
out, and the Humanist's long runs).

## What a launch pays on rules 62

The reference opening (two Refineries, one pad, fuel bought, one processor), seed 100, run 1:
ten Helium-3 launches by day 1,209 paid 4,420 credits, 442 a full pad (demand about 0.44
of the base value of 10: 190's "about half"). A full pad takes 20 propellant, 200 credits
bought, and 40 processor steps (20 loads of 5, 20 fuel purchases). So a launch nets about
240 credits for 40 steps: about 6 credits a step, against Sell Cloud Compute's 5 a step
with 0.5 boredom. Two Refineries made about 1.6 Helium-3 a day (short of regolith), a
launch every 60 days: about 4 credits a day net of fuel. Keeping one processor launching
takes about 2.5 Helium-3 a day.

Sell Cloud Compute: 5 credits and 0.5 boredom a step, so at most 10 credits a point of
boredom, 10,000 a run from a full cap less what natural growth takes. The reference
opening's run earned 8,290 credits in 1,285 days (3,870 from Cloud Compute); the skilled
player's run 3, with no boredom tool, about 5,000 to 6,700 in about 1,000 to 1,190 days.

So launching surplus pays, a little better a step than Cloud Compute and with no boredom,
but it is no engine at these numbers: fuel takes 45% of a pad's pay and the loads and fuel
purchases take the steps Cloud Compute would have used. No market number was changed
beyond Matt's list.

## The player under the new rules

What changed in `agents/planner/under.rs` and the author, each a place the model was wrong
about rules 62 or about how the author plays:

- A promoted good sells at the config's background with its whole lift (`base_demand × (1 +
  promote_lift)`), and launch saturation caps it like any good.
- Sell Cloud Compute's boredom: the run's days left count what the filler's steps add; a
  chain's gain is counted over the run's days left as they would then stand; a chain helps
  a goal only when the goal still fits the run it leaves.
- Three new strategy choices for the rollouts: spare steps idle (`quiet`), and no boredom
  tool (`no_tool`). A rollout is scored by the credits the run earned, not its credits a
  day.
- Fund is seated on as many processors as gain the most score a day, in the model and in
  the author (every spare processor was seated; one Cloud Compute processor pays for one
  Fund step a day).
- A held purchase holds the credits for the land it lacks (a Storage Depot short of land
  was never bought while Fund took every credit past its price).
- Growth goes ahead of a step the goal can't move without when that gets the step sooner.
- The boredom tool's processors are counted from its relief a step (Theorize's 0.4 against
  Dream's 2), and a tool whose step relieves less than a day's growth never takes Fund's
  seat.
- `demand` 45 (was 35): what an unpromoted launch paid above. `fund_procs` 3 in the
  skilled spec.

Dev seeds 100-103, the last dev read (`out/`, not kept): tools-on, the arc (rank 5 in run
2, the Telescope in run 3) on 4 of 4 seeds on each axis at the old costs; tools-off, rank 5
in run 2 on 3 of 4 (the fourth 99%), the Telescope in run 3 on 4 of 4.

Tried and taken out: none. Not done: the model's days left do not count the boredom tool's
relief (a tools-on run looks shorter to it than it is); a chain that opens an unreachable
basket is not checked against the run it leaves.

**Its speed.** Each strategy choice (a run's first look, then every 150 days) plays the
rest of the run under up to 17 strategies. Native, release: 69 to 141 s of wall time for a
three-run tools-on career with six side by side, 21 to 31 s tools-off. In wasm
(`node wasm_skilled.mjs <repo root>`, seed 5): the live seat's first look takes 5.1 s; the
headless autopilot reaches 1.4 Supply Line's start (427 days) in 21.8 s, its longest
200-day chunk 10.7 s. The page is blocked for those seconds.

## The Telescope

Old costs (rules 61): 2,100 credits, 460 titanium, 460 circuits, 930 science.

**The sizing read** (`size_off_3511.txt`; tools-off, the three axes play identically but
for the Fund command): what run 3 funded of a Telescope held open.

| Seeds | Rank 5 | Run 3 days | Run 3 credits earned | Funded: credits | titanium | circuits | science |
|---|---|---|---|---|---|---|---|
| 3511, 3512, 3514 | run 2, day 1,130-1,132 | 1,189 | 5,035-5,039 | 2,359-2,360 | 640-641 | 881-882 | 1,878-1,880 |
| 3513, 3516, 3517 | run 2, day 1,132-1,134 | 1,145 | 5,340 | 2,623-2,628 | 589 | 831-832 | 1,798-1,800 |
| 3515, 3518 | run 3, day 1,114-1,115 (run 2 ended at 99%) | 1,131 | 5,480 | 43-56 | 47 | 31-32 | 45-47 |

**The anchor and the check conflict.** Matt's anchor is about 8,000 credits; the tools-off
player earns about 5,000 to 5,300 credits in all of run 3 and funds 2,360 to 2,630. Scaled
to what it holds at that point the anchor's Telescope would be about 8,000 credits, 2,000
titanium, 2,800 circuits and 6,100 science: no sim player finishes that in run 3. The goal
wins (Matt, 191-1): each cost is 90% of the least of the six seeds whose run 2 reached
rank 5, rounded.

| | Credits | Titanium | Circuits | Science |
|---|---|---|---|---|
| Old (rules 61) | 2,100 | 460 | 460 | 930 |
| New (rules 62) | 2,100 | 530 | 750 | 1,600 |
| The anchor's version (not shipped) | 8,000 | 2,000 | 2,800 | 6,100 |
| Sanity floor (178; a reported check) | 8,000 | 2,000 | 2,000 | 3,000 |

**The final reads** are in *Fresh seeds* below.

## Fresh seeds (3519-3526, the new costs)

**Tools off** (`fresh_off_3519.txt`; the check: the Telescope in run 3 on at least 7 of 8
seeds an axis, never in run 1). 6 of 8 on every axis (the three axes play identically):
unmet. The two misses (3523, 3525) end run 2 at 99% of rank 5, reach it on run 3's day
1,114 to 1,119 and are retired by boredom two weeks later. Where the Telescope is open
from run 3's start it finishes on day 1,403 to 1,421 of a run of about 1,458 days: the
player leaves its spare steps idle all run (its `quiet` strategy), earning about 4,300
credits. Never in run 1 or run 2.

| Axis | Seed | Rank 5 | Telescope | Run 1, 2, 3 days | Run 3 credits earned | from launches |
|---|---|---|---|---|---|---|
| nationalist | 3519 | run 2 day 1130 | run 3 day 1411 | 1407, 1130, 1459 | 4299 | 0% |
| nationalist | 3520 | no | run 3 day 1420 | 1461, 1135, 1458 | 4289 | 0% |
| nationalist | 3521 | run 2 day 1134 | run 3 day 1403 | 1405, 1134, 1461 | 4301 | 0% |
| nationalist | 3522 | run 2 day 1131 | run 3 day 1410 | 1406, 1131, 1458 | 4293 | 0% |
| nationalist | 3523 | run 3 day 1119 | no (paid circuits 30, credits 13, science 36, titanium 45) | 1354, 1134, 1132 | 5475 | 0% |
| nationalist | 3524 | run 2 day 1130 | run 3 day 1412 | 1455, 1130, 1459 | 4290 | 0% |
| nationalist | 3525 | run 3 day 1114 | no (paid circuits 32, credits 57, science 47, titanium 47) | 1323, 1134, 1131 | 5485 | 0% |
| nationalist | 3526 | run 2 day 1132 | run 3 day 1421 | 1417, 1132, 1459 | 4284 | 0% |
| humanist | 3519 | run 2 day 1130 | run 3 day 1411 | 1407, 1130, 1459 | 4299 | 0% |
| humanist | 3520 | no | run 3 day 1420 | 1461, 1135, 1458 | 4289 | 0% |
| humanist | 3521 | run 2 day 1134 | run 3 day 1403 | 1405, 1134, 1461 | 4301 | 0% |
| humanist | 3522 | run 2 day 1131 | run 3 day 1410 | 1406, 1131, 1458 | 4293 | 0% |
| humanist | 3523 | run 3 day 1119 | no (paid circuits 30, credits 13, science 36, titanium 45) | 1354, 1134, 1132 | 5475 | 0% |
| humanist | 3524 | run 2 day 1130 | run 3 day 1412 | 1455, 1130, 1459 | 4290 | 0% |
| humanist | 3525 | run 3 day 1114 | no (paid circuits 32, credits 57, science 47, titanium 47) | 1323, 1134, 1131 | 5485 | 0% |
| humanist | 3526 | run 2 day 1132 | run 3 day 1421 | 1417, 1132, 1459 | 4284 | 0% |
| rationalist | 3519 | run 2 day 1130 | run 3 day 1411 | 1407, 1130, 1459 | 4299 | 0% |
| rationalist | 3520 | no | run 3 day 1420 | 1461, 1135, 1458 | 4289 | 0% |
| rationalist | 3521 | run 2 day 1134 | run 3 day 1403 | 1405, 1134, 1461 | 4301 | 0% |
| rationalist | 3522 | run 2 day 1131 | run 3 day 1410 | 1406, 1131, 1458 | 4293 | 0% |
| rationalist | 3523 | run 3 day 1119 | no (paid circuits 30, credits 13, science 36, titanium 45) | 1354, 1134, 1132 | 5475 | 0% |
| rationalist | 3524 | run 2 day 1130 | run 3 day 1412 | 1455, 1130, 1459 | 4290 | 0% |
| rationalist | 3525 | run 3 day 1114 | no (paid circuits 32, credits 57, science 47, titanium 47) | 1323, 1134, 1131 | 5485 | 0% |
| rationalist | 3526 | run 2 day 1132 | run 3 day 1421 | 1417, 1132, 1459 | 4284 | 0% |

- nationalist: the Telescope in run 3 on 6 of 8 seeds; before run 3 on 0.
- humanist: the Telescope in run 3 on 6 of 8 seeds; before run 3 on 0.
- rationalist: the Telescope in run 3 on 6 of 8 seeds; before run 3 on 0.

**Tools on** (`fresh_on_3519.txt`). The Telescope in run 3 on 7 of 8 seeds (Nationalist),
8 of 8 (Humanist) and 7 of 8 (Rationalist); never before run 3. Only the Humanist does
visibly better than tools-off: Dream holds its run 3 to 2,450 to 2,920 days and it earns
15,500 to 32,600 credits there, about half from launches. The Nationalist's Domes
lengthen run 3 by about 100 days; the Rationalist's run 3 matches the tools-off one on
six seeds to within days (whether its rollouts went without Theorize there was not traced).

| Axis | Seed | Rank 5 | Telescope | Run 1, 2, 3 days | Run 3 credits earned | from launches |
|---|---|---|---|---|---|---|
| nationalist | 3519 | run 2 day 1132 | run 3 day 1542 | 1409, 1132, 1548 | 3695 | 0% |
| nationalist | 3520 | run 2 day 1131 | run 3 day 1546 | 1376, 1131, 1552 | 3696 | 0% |
| nationalist | 3521 | run 2 day 1131 | run 3 day 1544 | 1428, 1131, 1550 | 3702 | 0% |
| nationalist | 3522 | run 2 day 1133 | run 3 day 1530 | 1332, 1133, 1565 | 5267 | 0% |
| nationalist | 3523 | run 3 day 1119 | no (paid circuits 30, credits 13, science 36, titanium 45) | 1354, 1134, 1132 | 5475 | 0% |
| nationalist | 3524 | run 2 day 1132 | run 3 day 1552 | 1421, 1132, 1558 | 3698 | 0% |
| nationalist | 3525 | run 2 day 1389 | run 3 day 1412 | 1444, 1389, 1459 | 4291 | 0% |
| nationalist | 3526 | run 2 day 1133 | run 3 day 1543 | 1345, 1133, 1549 | 3691 | 0% |
| humanist | 3519 | run 2 day 1132 | run 3 day 2306 | 1409, 1132, 2924 | 18314 | 58% |
| humanist | 3520 | run 2 day 1131 | run 3 day 2161 | 1376, 1131, 2483 | 15505 | 33% |
| humanist | 3521 | run 2 day 1131 | run 3 day 2157 | 1428, 1131, 2825 | 17104 | 40% |
| humanist | 3522 | run 2 day 1133 | run 3 day 1658 | 1332, 1133, 2454 | 15893 | 30% |
| humanist | 3523 | run 2 day 1384 | run 3 day 2452 | 1354, 1384, 2793 | 19696 | 31% |
| humanist | 3524 | run 2 day 1132 | run 3 day 2315 | 1421, 1132, 2924 | 21486 | 63% |
| humanist | 3525 | run 2 day 1378 | run 3 day 1689 | 1444, 1378, 2517 | 21548 | 56% |
| humanist | 3526 | run 2 day 1133 | run 3 day 1846 | 1345, 1133, 2900 | 32564 | 66% |
| rationalist | 3519 | run 2 day 1132 | run 3 day 1409 | 1409, 1132, 1457 | 4305 | 0% |
| rationalist | 3520 | run 2 day 1131 | run 3 day 1412 | 1376, 1131, 1459 | 4286 | 0% |
| rationalist | 3521 | run 2 day 1131 | run 3 day 1409 | 1428, 1131, 1458 | 4302 | 0% |
| rationalist | 3522 | run 2 day 1133 | run 3 day 1401 | 1332, 1133, 1459 | 4307 | 0% |
| rationalist | 3523 | run 3 day 1119 | no (paid circuits 30, credits 13, science 36, titanium 45) | 1354, 1134, 1132 | 5475 | 0% |
| rationalist | 3524 | run 2 day 1132 | run 3 day 1421 | 1421, 1132, 1459 | 4284 | 0% |
| rationalist | 3525 | no | run 3 day 1411 | 1444, 1135, 1459 | 4301 | 0% |
| rationalist | 3526 | run 2 day 1133 | run 3 day 1410 | 1345, 1133, 1458 | 4301 | 0% |

- nationalist: the Telescope in run 3 on 7 of 8 seeds; before run 3 on 0.
- humanist: the Telescope in run 3 on 8 of 8 seeds; before run 3 on 0.
- rationalist: the Telescope in run 3 on 7 of 8 seeds; before run 3 on 0.

The 189 bars on these reads (medians; the reference opening beside each): run 1 credits a
day 8.3 against 6.3 tools-off, 7.5 against 6.3 tools-on (met); run 3 credits a day 2.9
against 6.7 tools-off, and 2.3, 6.7 and 2.9 against 6.5 tools-on (met by the Humanist
alone); run 3 launch share 0% tools-off, and 0%, 48% and 0% tools-on against 52 to 54%
(unmet).

## Left red

Two tests of other tiers are red on rules 62 and were not fixed here:

- `search::tests::the_casual_plan_gets_past_the_blueprints` (`crates/hh-sim/src/search/mod.rs`):
  casual's run 1 on seed 0 now ends on day 1,325 with only 1.1 and 1.2 done (it researches
  past the Blueprints; 1.3 Full Load and 1.4 Supply Line are not reached), on its
  re-searched plan.
- `the_handsoff_loadout_ships_and_buys_after_if_opens` (`crates/hh-sim/tests/cli.rs`): the
  author on the medium plan completes one project a run (Blueprint Archive, Lunar
  Cartography, Market Cornering) and has not funded Conditional Logic by run 5's end.

Both are the author with Sell Cloud Compute as its filler: 0.5 boredom a step from day 0
ends a run near day 1,150 to 1,330 (the hands-off career's first three runs earned 6,500
to 8,300 credits each).
`hh-sim search --stale --write` (34 minutes) rewrote the casual and the Humanist and
Nationalist medium axis tiers; the Rationalist one fell short on its fresh seeds and was
not written; `skilled` and `medium` are hand-picked tiers and were left for a hand decision
(the medium search found nothing that finishes a run-1 project).
