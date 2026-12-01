# 188: the `planner` player (a model of the economy)

The player: `crates/hh-sim/src/agents/planner/` (docs/agents.md, *The planner*). Rules 61, no
rules or content change. Fresh seeds 3276-3283 (taken in the ledger).

## The reads

```sh
hh-sim axes --skills planner,skilled --seeds 8 --first-seed 3276 --window 100000 --follow --last-run 3   # fresh_3276_3283.txt
hh-sim trace --economy --run 3 --every 50 --agents planner:axis=1 --first-seed 3276 --seeds 1 --retirements 3 --max-ticks 9000   # trace_run3_nationalist_3276.txt
hh-sim trace --economy --every 100 --agents planner:axis=2 --first-seed 3277 --seeds 1 --retirements 3 --max-ticks 9000         # trace_career_humanist_3277.txt
hh-sim vs-human LOG --skilled --agent planner:axis=2                                                                         # vs_human_*.txt
```

## Run 3 (8 fresh seeds an axis, medians; launch pay's range in brackets)

| Player | Axis | Run-3 days | Credits earned | Launch pay | Launch share | Credits a day | Seeds where launches pay most |
|---|---|---|---|---|---|---|---|
| planner | nationalist | 1164 | 9816 | 1624 (642-2174) | 17% | 8.4 | 0 of 8 |
| planner | humanist | 1164 | 9816 | 1624 (642-2174) | 17% | 8.4 | 0 of 8 |
| planner | rationalist | 1164 | 9816 | 1624 (642-2174) | 17% | 8.4 | 0 of 8 |
| skilled | nationalist | 2232 | 10878 | 0 (0-4158) | 0% | 4.8 | 0 of 8 |
| skilled | humanist | 1228 | 5942 | 0 (0-0) | 0% | 4.8 | 0 of 8 |
| skilled | rationalist | 1133 | 5320 | 0 (0-0) | 0% | 4.6 | 0 of 8 |

- **The bar (launches pay most of run 3's credits) is not met:** 17% at the median, no seed
  over half. Every planner run 3 does launch (8 of 8 seeds), which no skilled humanist or
  rationalist run 3 does.
- **The three planner axes are the same games.** The `axis` knob only chooses which Fund
  command counts as score, and the planner never runs Fund: it opens Geopolitical
  Intelligence late in run 1 on 7 of 8 seeds (day 1387-1535, the run ending by 1556) and in
  run 3 on one.
- **Credits a day are about 1.8 times the skilled players'** (8.4 against 4.6-4.8), from
  three or four Data Centers on Sell Cloud Compute plus the launches.

## The Telescope and rank 5 (not a bar)

| Player | Axis | Rank 5 | Telescope done |
|---|---|---|---|
| planner | each | never (0% of the score in every run) | never: 1.6 never opens |
| skilled | nationalist | run 2, day 1168-1179 (7 of 8; seed 3283 run 3) | run 3, day 1189-1199 (7 of 8) |
| skilled | humanist | run 2, day 1541-1641 | run 3, day 1220-1230 (8 of 8) |
| skilled | rationalist | run 2, day 1098-1115 | run 3, day 1122-1130 (8 of 8) |

The planner gives no Telescope number to size from. Why it reaches no rank: its runs last
1136-1556 days (boredom ends them; it has no boredom tool), each starts from one processor,
and the first 440-900 days go to Data Centers and their circuits chain. Rank 5 asks 730
Fund steps and 3,650 credits after 400 science, and the planner buys that research last
(the days above); the skilled players buy it by day 397-443 of run 2 (`fund@` in the
table). Its model weighs each chain by the days to the whole basket, which more processors
always cut most while the basket is beyond the run, so the science is never the next buy.
Not tested: buying it, and labs for it, first.

## Run 1 against Matt

| Source | Rules | 1.3 Full Load (Matt / planner) | 1.4 Supply Line | Blueprint Archive | Lunar Cartography |
|---|---|---|---|---|---|
| log `2026-11-28_21-42-42_30114f` (its play record, seed 0) | 54 / 61 | 675 / 664 | 845 / 793 | not in the record / never | not in the record / never |
| log `2026-11-28_10-58-29_c2bb4f` (146's replay, seed 0) | 51 / 61 | 630 / 664 | 958 / 793 | 1184 / never | 1403 / never |

- **1.3 and 1.4: at or ahead of the one log whose record holds them** (and of the skilled
  players on the fresh seeds for 1.4: day 785-811 against 748-875). Against 146's career
  1.3 is 34 days behind, but that career is on rules 51.
- **Blueprint Archive and Lunar Cartography: not met.** The planner finishes no project in
  run 1 (nor, on the fresh seeds, in any run).
- Of the 56 logs, 43 no longer load (their configs name a variant this engine dropped), 5
  have no play record, 7 load; one of the 7 has a 1.3 or 1.4 day, none a project. So "every
  log whose record holds all four landmarks" is no log: the table is the two that hold any.
- 1.2 First Shipment is the planner's weak opening: day 275 against Matt's 228 on that log.

## The run-3 trace (`trace_run3_nationalist_3276.txt`)

Run 3 of seed 3276: panels, Excavators and a Smelter by day 263, a Fabricator at 383, Data
Centers at 443, 547 and 873, a Launch Pad at 628, two launches by the run's end (1,584 of
10,313 credits). The chain it exports is circuits and titanium (Excavator, Smelter,
Fabricator, pad), not He-3: no Refinery in that run. `trace_career_humanist_3277.txt` is a
whole career; its run 1 builds the He-3 chain (two Refineries, a pad) for quests 1.3 and
1.4, and there launches do pay most: 13 shipments, 5,409 of run 1's 8,359 credits.

## Where the model and the engine disagreed (each found with the trace, fixed in the model)

- Stock on hand counted as a rate, so "wait" looked as good as Buy Titanium: runs 2 and 3
  bought nothing for 800 days.
- A launch's pay counted as steady income: a broke player bought no propellant, never
  launched, and the model still read 41 days to 1.4 for 700 days.
- Open projects took credits the steps were turning into a price's titanium.
- A program rewritten every look restarted before its last line (Buy Propellant).
- A part of a step rounded down to no line at all.

## Tried and taken out

Dropping a rank the run can't reach for the cheapest project beside it (one project at a
time, flag-only projects skipped): Blueprint Archive then completed in run 2 (day 1070-1101,
dev seeds 100-101) but run 3 launched nothing, so it is not in. It changed three things at
once (`out/` only).
