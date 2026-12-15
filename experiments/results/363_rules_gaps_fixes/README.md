# 363: five rules gaps

Rules revision 135 → 136. Each fix and what shows it:

| # | Gap | On main | What shows it |
|---|---|---|---|
| 1 | Selling the last Mass Driver segment strands its cargo (285) | Already fixed (290: `shipments::driver_sold`); selling is the only way a building is lost | test `grid::selling_the_last_mass_driver_segment_returns_its_cargo` |
| 2 | Running on Fumes unseen when it and the cap come on one tick (309) | Still open: `events::check` fired it, then the same tick's retirement replaced the run before its popup | scenario `fumes_jump` (sell the four Domes, play a day), played by `boredom::the_fumes_jump_scenario_retires_with_running_on_fumes_in_its_summary` and in the browser (`check.mjs` A) |
| 3 | A forced retirement within 5 years of the arrival skips its run summary (227) | Already fixed (234: the record survives the fall, the web shows the summary first) | test `timeline::a_forced_retirement_into_the_fall_keeps_its_run_record`, now 100 days and 3 years before; browser (`check.mjs` B): run summary → arrival → the fall's slides → timeline summary |
| 4 | Feed the Yards counts launches made before it opens (299) | Still open | test `ships::feed_the_yards_turns_launches_into_shipyard_output_for_good`; the sim trace below |
| 5 | The fall's text says the fleet is gone when timeline 1 ends at the battle's time limit (299) | Still open (the First Fall scene: "Earth's fleets are gone") | browser (`check.mjs` B) reads the new slides |

## 2: Running on Fumes in the run summary

A forced retirement records the near-cap warnings (`boredom_near_cap` one-off events) that
fired on its last tick (`LastRun::unseen`). The run summary shows each one above the forced
retirement's line, which already names the cause ("The boredom finally overwhelms you…").
A warning that fired on an earlier day was already shown as a popup, so it doesn't repeat.
Firing it a tick early was not chosen: that would mean playing the next day inside the tick,
and it could still miss a jump.

## 4: Feed the Yards' target

The condition is now `quest_launches`. It counts the launches made while the active quest has
that condition (`Timeline::quest_launches`, weighted by how full each pad was, Mass Driver
included). It is kept through retirements and wiped by a fall. The target was picked on
seeds 5455-5470 (`timelines --timelines 2 --json --player strong`, paired against main
ba3f0ec4e5); the table is `ftY_compare.py`'s output. "Carried past a retirement" means the
quest finished in a later run, so 8 calendar years (a retirement's gap) sit between the two
completions.

| Target | Timeline 1: years from Artificial Cognition to Feed the Yards, median (min-max) | Finished in the same run: median years | Carried past a retirement | Timeline 2: Earth's Armada done | Timeline 2: waves won |
|---|---|---|---|---|---|
| main (50, the whole timeline's launches) | 2.18 (1.21-12.04) | 1.98 | 6 / 16 | 14 / 16 | 24 |
| 8 | 1.60 (1.03-10.32) | 1.45 | 2 / 16 | 16 / 16 | 24 |
| 10 | 1.81 (1.13-11.41) | 1.63 | 5 / 16 | 14 / 16 | 23 |
| **12** | 2.11 (1.35-11.83) | 1.92 | 6 / 16 | 13 / 16 | 23 |

12 keeps the strong player's pace from main: it ships about 6 launches a year while the
quest is open. A player who shipped steadily before the quest no longer finishes it on the
day it opens. The sim players needed no retune, and their pinned games didn't move.
The 16 seeds were used to tune the target, so they can't confirm it.

## 5: the fall's wording

Timeline 1's wave 1 comes again each time it is beaten, so timeline 1 ends either with the
fleet gone or at the battle's time limit. The First Fall scene's first two slides now read:
"The drones keep coming, faster than Earth's yards can replace what they destroy. Somewhere
the line thins, and the swarm pours through. Earth's defenses go dark one city at a time." /
"Whatever is left of Earth's fleets can no longer hold them back, and the invaders descend
swiftly on both Earth and its Moon." Earth Falls Again's slide now opens "Once again you
watch the incoming Swarm break through Earth's defenses." Two UI lines that said Earth falls
only when its fleet is wiped out also name the time limit: the Space view's battle note
and the `space.between_waves` panel. The battle screen's ending line, the timeline summary
and the Activity line already fit both endings.

## Files

- `check.mjs`: the browser check (A: fix 2; B: fixes 3 and 5), against `vite preview`.
- `ftY_compare.py`: the trace's table, before against after.
