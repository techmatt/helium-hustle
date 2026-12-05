# 245: the Humanist and Rationalist players, and rank thresholds 30% lower

## Part 1: why the Humanist and Rationalist played alike

The axis did reach the player. `generalist:commit=2` funded `fund_humanist` and `commit=3`
funded `fund_rationalist` (traces on seed 3939: Fund ran every look from run 3 day 462). But the
generalist's only boredom move was "boredom past half its cap: buy a building that raises the
cap". That building is the Recreation Dome, the Nationalist's tool. Funding the Humanist or the
Rationalist takes 0.5 from the Nationalist per Fund, so by rank 4 the Nationalist sat near
rank −2. The Dome then cost ×1.21 and lifted the cap only ×0.83. The runs hit boredom's cap
about 200 days earlier than the Nationalist's (1,012 days against 1,224 in run 3) and stopped
at 66% of rank 5. Neither player ever used its own tool (Dream, Theorize), so nothing told
the two axes apart. Their tagged buildings were bought on the same days, and the games matched
seed for seed.

**Fix (player strategy, `agents/generalist.rs`):** a committed generalist whose axis's tool is
a command:
- researches it after Fund's research (the rank's second focus);
- runs it in program slot 2 from `tool_at`% (33) of boredom's cap, on up to `tool_procs` (1)
  seats past main's and Fund's, and never on a step it can't pay for;
- builds a maker of each input it lacks (Dream's He-3: a refinery) ahead of the Dome step,
  and counts the tool's inputs as eaten (the starve-nothing step).

The Nationalist's play is unchanged: its tool is a building, and its pins and games didn't
move.

Tuning was on spent seeds 3927-3950 (24), old thresholds (`tuning/`). Rank 5 reached, skilled
/ medium:

| Variant | Humanist | Rationalist |
|---|---|---|
| main (242's `axes_after.txt`, 12 seeds 3939-3950) | 0 / 0 of 12 | 0 / 0 of 12 |
| the tool only, no input maker (`fix_without_input_maker.txt`, 12 seeds) | 0 / 0 of 12 | 12 / 12 of 12 |
| **the fix** (input maker ahead of the Dome; `fix_old_thresholds.txt`) | **20 / 24** | **24 / 24** |
| input maker after the Dome step (`variant_dome_first_humanist.txt`) | 0 / 0 | - |
| tool research before Fund's (`variant_tool_first_old.txt`) | 0 / 24 | 0 / 24 |

`tool_at` 20/33/50/90 and `tool_procs` 1/2 changed nothing on these seeds. The input maker
handing over to the Dome past 60/75/90% of the cap gave 0 of 24 skilled Humanists. Tool
research before Fund's helped the skilled Humanist under the new thresholds (24 of 24, 13 in
run 2) but lost all 24 under the old ones, and slowed medium by about 150 days; it was
dropped.

## Part 2: thresholds

`rank_base_score` 55 → 38.5, keeping growth 1.5 and Matt's two significant figures (131),
halves up: **39 / 96 / 180 / 310 / 510** (were 55 / 140 / 260 / 450 / 730; an exact 30% is
38.5 / 98 / 182 / 315 / 511; each is within 1.6%, rank 5 within 0.2%).

## The read: fresh seeds 3951-3974 (24), after part 1

`hh-sim axes --seeds 24 --first-seed 3951 --skills skilled,medium` (three runs at most; medium
from Blueprint Archive, Lunar Cartography and Foundation Grant done), old thresholds by `--set
ideology.rank_base_score=55` on the same build (config hash a84ccc92, main's).
Raw: `axes_old_thresholds.txt`, `axes_new_thresholds.txt`; tables by `summarize.py`.

**Old thresholds (55 / 140 / 260 / 450 / 730)**

| Skill | Axis | Rank 5 reached | In run | Mean day | Last run: mean best % | Last run: mean days |
|---|---|---|---|---|---|---|
| skilled | nationalist | 12 of 24 | run 3: 12 | 1214 | 94.7 | 1219 |
| skilled | humanist | 20 of 24 | run 3: 20 | 1250 | 89.8 | 1207 |
| skilled | rationalist | 23 of 24 | run 2: 16, run 3: 7 | 1264 | 95.8 | 1263 |
| medium | nationalist | 24 of 24 | run 2: 24 | 1105 | 100.0 | 1105 |
| medium | humanist | 24 of 24 | run 2: 24 | 1106 | 100.0 | 1106 |
| medium | rationalist | 24 of 24 | run 2: 24 | 1104 | 100.0 | 1104 |

**New thresholds (39 / 96 / 180 / 310 / 510)**

| Skill | Axis | Rank 5 reached | In run | Mean day | Last run: mean best % | Last run: mean days |
|---|---|---|---|---|---|---|
| skilled | nationalist | 23 of 24 | run 2: 20, run 3: 3 | 1057 | 95.8 | 1064 |
| skilled | humanist | 20 of 24 | run 3: 20 | 1030 | 92.7 | 1024 |
| skilled | rationalist | 23 of 24 | run 2: 20, run 3: 3 | 1058 | 95.8 | 1065 |
| medium | nationalist | 24 of 24 | run 2: 24 | 885 | 100.0 | 885 |
| medium | humanist | 24 of 24 | run 2: 24 | 886 | 100.0 | 886 |
| medium | rationalist | 24 of 24 | run 2: 24 | 884 | 100.0 | 884 |

"Mean day" is the run day rank 5 was first reached; "last run" is the last run played (the
reaching run, or run 3). Seed 3967's skilled career never trades in run 1 and reaches no rank
on any axis.

The Humanist's and Rationalist's run summaries match on 1 of 24 skilled seeds (3967) and 2
of 24 medium seeds (3959, 3972: the same run lengths and rank 5 on the same day of run 2; the
summary shows days and percents, not the funded axis). The rest differ (on main, 24 of 24
matched).

The skilled Humanist still lags: under the new thresholds it never makes rank 5 in run 2
(73-75% there, its run 2 ending near day 915 while it builds the refinery chain for Dream's
He-3), but carries enough to make it early in run 3.
