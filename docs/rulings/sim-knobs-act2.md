# Sim knobs: Act 2's groups and the expert's

The other half of [sim-knobs.md](sim-knobs.md) (split in 517), which says how a knob is set, where its
default lives and holds the generalist's other groups.

## The generalist

**Earth Tech**

- `fringe` (447, 1): Fringe is ticked until this many of its rows are reached; 0 only when no other track is worth ticking.
- `fringe_years` (447, 20): Fringe is ticked for its rows only while the next one is within this many years at half of what is directed now (Focus's pool and what is sent); 0 always. At 444's numbers it never is, so Fringe stays unticked; shorter tracks or more Focus bring it back.
- `deep` (545, 0): the Nth track (1 Industry, 2 Aerospace, 3 Society, 4 Fringe) alone is ticked, all timeline, in place of the table's rows; Fringe's own rule stands.
- `broad` (545, 0): the two tracks its digits name are (`broad=12`: Industry and Aerospace).
- `charter` (248; on since 272; since 498 with `by_return=0` alone, as the Charter is otherwise the quest's): saves science for the Proving Grounds Charter first in Act 2, once the run has launched and the `Grow` research is done (484).
- `charter_wait` (335, on; with `by_return=0` alone): from timeline 2 the funnel stays shut while the run's Charter shows undone.
- `et` (272, on): sets the funnel and ticks itself; `et=0` only takes the picks (`timelines --earth-tech` sets the rest).
- `funnel_day` (331): from timeline 2, the run day past which waiting research no longer shuts the funnel, but for research that returns its price (498).

**Pads**

- `launch_first` (406, on): a launch line before the loads as well as after, on the day's energy.
- `outlet_hold` (406, on): no outlet pad while a full pad on its good waits on a launch's energy or fuel.
- `return_room` (406, on): a pad back within `max_gap` days counts as room for its good, so its makers keep running.

**Ships**

- `lead` (519, on; not with `simple_ships`): the goods the leading class still owes are put by before the pads' loads take them, while their paid share is under its credits' (and ten points).
- `owed` (551, on): the goods of every ship and project being funded and already paid into keep up with its credits: put by before the loads, and bought.
- `ship_finish` (335, on): a ship class already paid into is funded to completion before another (skilled's shortest color comes first all the same, 484, 542).
- `ship_day` (340, on): late in an Act 2 run, with a ship class open, the building pick gives way so credits gather for the ship. Late is boredom at 85% of its cap under `grow` (484; the number then only turns the rule on), this run day with `grow=0`.
- `idle_ships` (330; on since 332): idle credits wait for a ship rather than buying science for Earth Tech while a class is open.
- `fuel_line` (340, on): in Act 2 the first active pad's fuel is always wanted and its buy line always written.
- `ship_reach` (378, 50): a ship class is funded (and a part-paid one finished first) only while the credits it still owes are within this percent of what the timeline's earning pace (credits earned over its days so far) brings by the arrival, plus the credits on hand; 0 off.
- `ship_only` (385, off): only the Ships group's Nth class (content order, 1-based; 1 the Tender) is funded, AEGIS aside.
- `ship_pref` (385, off): `ship_only` holds only once its class is open; before, the usual pick.
- `idle_reserve` (378): credits kept on hand before idle credits buy science for Earth Tech.

**Projects** ([../generalist-projects.md](../generalist-projects.md))

- `projects` (537, 9; medium 2, casual and the simple player 1): the timeline's own projects paid for at once, of those that return enough for their price, best first; 0 none. The Foundation Grant is paid for first, not counted among them, until all of its costs are paid (538, 540).
- `yards` (551, 150): the percent of its price a project raising shipyard output (the Orbital Drydock) must return to be paid for; 0 never. Earth first 75, own ships first 0.
- `no_project` (537, off; a read's arm): content's Nth project (1-based) is never paid for, unless the main quest asks for it.
- `want_project` (537, off; a read's arm): content's Nth project is paid for first (ahead of the Foundation Grant), whatever it returns; once, where it repeats.
- `want_year` (537, 0): the years into each timeline from which `want_project` holds.
- `want_row` (537, off): the track of `want_project`'s Earth Tech row is ticked until the row is reached, and its part picked.

**Adversaries**

- `appease` (100): the percent of new Insight that goes to ATLAS, 0 to 100, set at each look.
- `engines` (310, on): buys Arbitrage Engines when they pay back, the waves still to come counted (574).
- `style`, `style_at` (551, off; a read's arm): in timeline T's Rth run (`style_at=TR`) the processors go mostly on the credit commands (`style=1`) or on Loads (`style=2`).
- `promote` (310, on): in Act 2 one processor on its own tab promotes each good shipped in turn (484); off, it also never buys Trade Promotion or Speculator Analysis (433).
- `trade` (576, 1; a read's arm): 0, never buys Trade Promotion (so skilled's `quay` seats, open only while something is promoted, stay shut); 2, buys it every Act 2 run as soon as it is on sale and a good ships.
- `promote_costs` (576, off): Trade Promotion's estimate also charges a Promote's credits and counts what the demand cap takes off high swings.
- `command_energy` (576, off): Promote's, Dream's and the credit commands' research count the energy a credit command's step eats.

## The expert (author and planner)

Named in [sim-expert.md](sim-expert.md); the full list is the author's and the planner's
`KNOBS` (`agents/author.rs`, `agents/planner/under.rs`) and the strategy fields
([../strategies.md](../strategies.md)).

- `tool`, `promote`: its boredom tool and Promote; `=0` switches each off (197).
- `econ`: the planner under the author (191); always 1 (`econ=0`, the plain author, was removed in 200 and is refused).
- `plan`, `strat`: the arc plan (`econ_arc` or a plan file) and the start whose stored strategies it plays.
- `goal_from`, `learn`: strategy fields, not knobs (199, 200): [../strategies.md](../strategies.md).
