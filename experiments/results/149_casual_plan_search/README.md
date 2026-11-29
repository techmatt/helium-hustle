# 149: casual's own plan, searched at casual's looks

Rules 52. Matt's ruling (2026-11-28): casual gets its own coarse plan, searched at
`min_gap=120`, no longer the medium plan; below medium, still real run-1 progress. The
knobs below were confirmed by Matt the same day (rulings/sim.md).

## What stalled casual

On the medium plan at `min_gap=120`, casual earned about 3.8k credits in run 1 and bought
only the two Blueprints. 1.3 never happened. Medium, skilled, `opening` and `matt146`
scored the same, to the credit, and `hand` within a few days (`checks_old_looks.txt`,
seeds 100-103).

At day 1000 its credit income was zero, with no Smelter, no Refinery and regolith at its
cap. The builder's energy `reserve` (3 a day) turned every Smelter into a Solar Panel short
of titanium. At sparse looks nothing else bought the titanium, so the plan's build orders
and research never came into play. This is an agent weakness, for a later item.

The coarse search at those looks (`search1.log`) moved only a little: 25584 to 24648
summed days. It did so by banking from the start, which buys no research at all. The
score can reward a plan that buys nothing, because it doesn't count research.

## The casual spec

Knob sweeps (`sweep1-4.txt`, run 1 on seeds 100-103; `checks.txt`). These are player
strategy:

- `reserve=0` frees the Smelter. On its own it gets 1.3 on 3 of 4 seeds, still with only
  the Blueprints (`checks_old_looks.txt`).
- `loads=40` (standing cycles of 40 loads) gets 1.3 and 1.4 by day 1440 on every seed, and
  Regolith Processing and Propellant Synthesis past the Blueprints. It held on seed 0 and
  seeds 200-205 (`checks.txt`; seed 202: 1.3 at 1560, three research).
- Knife edges (`sweep2-4.txt`, `checks.txt`):
  - `loads=50` brings 1.3 to day 1200 but buys only the Blueprints, which fails the first
    bar.
  - `loads` of 30, 35, 45, 55 or 60, `buys` of 4 or 6, and `max_gap` of 150 or 180 lose
    1.3 again.
- Chosen: `casual=author:min_gap=120,reserve=0,loads=40,plan=casual`
  (`search::CASUAL_KNOBS`, recorded with the plan's search entry).

## The search

At casual's knobs, `hh-sim search --tier casual` found no improving coarse move from any
start (`search3.log`). The plans tried all score the same: the medium plan cut down,
`hand`, skilled, and the empty plan and a bare `start` phase (`checks.txt`).

The empty and bare plans buy one research fewer (three: no Regolith Processing). The
simplify pass (the smallest coarse plan scoring as well, with no less research) therefore
stops at one phase: `start`, research Regolith Processing first. That one entry is what
keeps casual at four research.

Plan ceiling at casual's knobs: a full-field search (`--tier skilled --knobs
min_gap=120,reserve=0,loads=40`, budget 1500, not written; `search_full_at_casual.log`)
reaches 1.3 at day 1080 and 1.4 at 1120. It buys only the Blueprints and finishes no
project. At these looks, earlier quests trade against research, through the plan or
through `loads`. Nothing found does both, and nothing found reaches 1.3 near the plain
author's day 660-694.

## Run 1 against the plain author and medium

Dev seeds 0 and 100-103: [milestones.md](milestones.md). Fresh seeds 3168-3171 with seed 0:
[fresh_read.md](fresh_read.md). Both are from `hh-sim trace --retirements 1` and agree.
Ranges below are over the fresh read.

| Player | M1 | M2 (1.2) | 1.3 | 1.4 | Research | Projects | Credits |
|---|---|---|---|---|---|---|---|
| plain author (`author`) | 60 | 243 | 682-694 | 4 of 5 (1087-1262) | 2-3 | none | 12.3-14.5k |
| medium (`author:plan=medium`) | 60 | 243 | 682-694 | 5 of 5 (898-1245) | 4-5 | both on 3170 | 7.5-10.3k |
| casual before (medium plan) | 240 | 720 | none | none | 2 | none | 3.8k |
| casual now | 120 | 720 | 1440 | 5 of 5 (1440, one 1561) | 4 | none | 6.8-7.2k |

Casual is past the Blueprints on every seed, and on research it sits between the plain
author and medium (on the dev seeds medium bought 3 on two seeds, under casual's 4). It
reaches 1.4 on every seed, which the plain author doesn't.

It is behind both on every timing (M1, M2, 1.3, the 1.4 day) and on credits. The "between"
bar holds on research and on 1.4 reached, not on timing.
