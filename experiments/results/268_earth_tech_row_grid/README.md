# 268: Earth Tech's 12-row grid: reads

Main is 10329da (revision 91); new is this branch (revision 92). Each read is `hh-sim timelines
--timelines 2`, one line per seed and side, in the `*.txt` tables. Seeds 1-6 are paired (not fresh).
Seeds 4051-4058 are fresh and recorded in docs/seeds.md.

| read | side | T1 credits | T1 strength | T1 Proving Grounds | T2 credits (median) | T2 strength | T2 Artificial Cognition | armada |
|---|---|---|---|---|---|---|---|---|
| plain, seeds 1-6 | main | 100k | 642 | 1/6 | 148k | 770 | 1/6 | 0/6 |
| | new | 105k | 634 | 0/6 | 156k | 758 | 2/6 | 0/6 |
| plain, 4051-4058 | main | 96k | 647 | 3/8 | 144k | 828 | 2/8 | 0/8 |
| | new | 104k | 605 | 0/8 | 159k | 833 | 4/8 | 0/8 |
| `--earth-tech 20,2`, seeds 1-6 | main | 150k | 642 | 6/6 | 572k | 1082 | 0/6 | 0/6 |
| | new | 160k | 701 | 6/6 | 662k | 1139 | 0/6 | 2/6 |
| `--earth-tech 20,2`, 4051-4058 | main | 161k | 671 | 8/8 | 602k | 1204 | 0/8 | 3/8 |
| | new | 176k | 696 | 8/8 | 691k | 1251 | 0/8 | 4/8 |

The Earth-Tech-buying player plays close to main, with 5-15% more credits. The grid moves most
shipped rows earlier, and the Placeholders add +1% gain each.

## The plain player's T1 Proving Grounds

The plain skilled player builds the Proving Grounds in T1 on 4 of 14 seeds on main and on 0 of 14
on new. This player buys no Earth Tech, so passive points alone reach row 6 of Industry, Space and
Society by T1's end (about 27k points; row 6 is 25k). In T2 it does as well as or better than main: the Proving Grounds
on 4/8 on both sides, Artificial Cognition on 4/8 against 2/8.

Two diagnostics ran on 4051-4058. Each is a copy of new with some rows changed. Neither was
committed.

- **Electrochemistry's flag moved to the capstone** (`diag_noelectro.txt`): identical to new, T1
  PG 0/8. Early Fuel Cells is not the cause.
- **Five economy rows blanked** (`diag_econ_blank.txt`): Assembly Lines, Prefab Habitats,
  Automated Mining, Mass Driver and Reusable Stages, each moved earlier by the grid. T1 PG 1/8.

This points to the earlier economy rows changing the agent's T1 choices. It is not a lack of
means: credits are up. With so few seeds, it is a nudge, not a wall. No sim retune was made.

## Arrival read

`arrival_main.txt` and `arrival_new.txt` are calendar-only, seeds 1-6. Both sides have the same
fleet sizes and open types, and all lose wave 1. Ticks differ by a few. The read has no code or bar
tied to thresholds, so it is unchanged.

`check.mjs` is the browser check against `vite preview`: 4 tracks × 12 slots aligned, blank slots
at Society 3 and Fringe 5 and 7, an Axiom card with its add-on line, and Industry's card opening
downward.
