# Sim knobs: Act 2's groups and the expert's

The other half of [sim-knobs.md](sim-knobs.md) (split in 517), which says how a knob is set, where its
default lives and holds the generalist's other groups.

## The generalist

**Earth Tech**

- `fringe` (447, 1): Fringe is ticked until this many of its rows are reached; 0 only when no other track is worth ticking.
- `fringe_years` (447, 20): Fringe is ticked for its rows only while the next one is within this many years at half of what is directed now (Focus's pool and what is sent); 0 always. At 444's numbers it never is, so Fringe stays unticked; shorter tracks or more Focus bring it back.
- `charter` (248; on since 272; since 498 with `by_return=0` alone, as the Charter is otherwise the quest's): saves science for the Proving Grounds Charter first in Act 2, once the run has launched and the `Grow` research is done (484).
- `charter_wait` (335, on; with `by_return=0` alone): from timeline 2 the funnel stays shut while the run's Charter shows undone.
- `et` (272, on): sets the funnel and ticks itself; `et=0` only takes the picks (`timelines --earth-tech` sets the rest).
- `funnel_day` (331): from timeline 2, the run day past which waiting research no longer shuts the funnel, but for research that returns its price (498).
- `industry` (330): the first timeline whose ticks go to Industry alone (0: none).
- `fallback` (331; on since 332): past Industry's capstone, the ticks go to the table's next row (Aerospace).
- `cells` (433, off): Electrochemistry's pick takes the Fuel Cell Array, not the energy cut.
- `ships` (278, off): the first timeline whose ticks go to Industry and Aerospace (0: none).

**Pads**

- `launch_first` (406, on): a launch line before the loads as well as after, on the day's energy.
- `outlet_hold` (406, on): no outlet pad while a full pad on its good waits on a launch's energy or fuel.
- `return_room` (406, on): a pad back within `max_gap` days counts as room for its good, so its makers keep running.

**Ships**

- `ship_finish` (335, on): a ship class already paid into is funded to completion before another (skilled's best class comes first all the same, 484).
- `ship_day` (340, on): late in an Act 2 run, with a ship class open, the building pick gives way so credits gather for the ship. Late is boredom at 85% of its cap under `grow` (484; the number then only turns the rule on), this run day with `grow=0`.
- `idle_ships` (330; on since 332): idle credits wait for a ship rather than buying science for Earth Tech while a class is open.
- `fuel_line` (340, on): in Act 2 the first active pad's fuel is always wanted and its buy line always written.
- `ship_reach` (378, 50): a ship class is funded (and a part-paid one finished first) only while the credits it still owes are within this percent of what the timeline's earning pace (credits earned over its days so far) brings by the arrival, plus the credits on hand; 0 off.
- `ship_share` (378): the least share of a day's credits a ship class gets (`fund_share` before 378; defaults to it).
- `ship_only` (385, off): only the Ships group's Nth class (content order, 1-based; 8 the Dreadnought) is funded, AEGIS aside.
- `ship_pref` (385, off): `ship_only` holds only once its class is open; before, the usual pick.
- `roster_band` (378; 326's third): once the career has felled the mothership and until Full Roster, a class not built this timeline within this percent of the best comes first.
- `ship_band` (378; 319's 4/5): a ship class within this percent of the best strength per price is as good a buy; of those, the one built least is funded.
- `idle_reserve` (378): credits kept on hand before idle credits buy science for Earth Tech.
- `telescope` (326; off since 366): `telescope=1` funds the Telescope's rebuild in a ship's place while it is worth as much a credit. Off, piled-up credits still pay it as one of the timeline's own projects (484).
- `research_projects` (447): the projects that raise Earth's own research (444) take a ship's place in Act 2 while at least this many calendar years are left; 0 off.
- `grant` (448, 100): a Science Institute Grant takes a ship's place while this percent of its worth to the fleet (the points it and its Focus add over the years left, as rows) is at least the best class's strength at its price; 0 off. At 100 it never does; with credits piled up (484) the grant is funded beside the ships anyway, in a timeline's first half (0 stops that too).

**Adversaries**

- `appease` (100): the percent of new Insight that goes to ATLAS, 0 to 100, set at each look.
- `engines` (310, on): buys Arbitrage Engines when they pay back.
- `engine_days` (310): days of an engine's work an engine is valued over.
- `promote` (310, on): in Act 2 one processor on its own tab promotes each good shipped in turn (484); off, it also never buys Trade Promotion or Speculator Analysis (433).

## The expert (author and planner)

Named in [sim-expert.md](sim-expert.md); the full list is the author's and the planner's
`KNOBS` (`agents/author.rs`, `agents/planner/under.rs`) and the strategy fields
([../strategies.md](../strategies.md)).

- `tool`, `promote`: its boredom tool and Promote; `=0` switches each off (197).
- `econ`: the planner under the author (191); always 1 (`econ=0`, the plain author, was removed in 200 and is refused).
- `plan`, `strat`: the arc plan (`econ_arc` or a plan file) and the start whose stored strategies it plays.
- `goal_from`, `learn`: strategy fields, not knobs (199, 200): [../strategies.md](../strategies.md).
