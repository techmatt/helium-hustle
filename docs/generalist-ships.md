# The generalist's ships

How the generalist ([generalist.md](generalist.md), *Projects*) funds its own ships and keeps its pads fueled
late in a run; the timeline's own projects: [generalist-projects.md](generalist-projects.md). Numbers are strategy, not
rules (docs/rulings/sim.md); each knob in one line:
[rulings/sim-knobs-act2.md](rulings/sim-knobs-act2.md) (its pads and ships) and [rulings/sim-knobs.md](rulings/sim-knobs.md) (the rest).

- **Skilled's order in Act 2** (484; not with `simple_ships`): behind the projects that pay, the class of most
  strength for its price within `ship_reach` leads, and while credits pile up the next classes are funded beside
  it, as each takes at most its funding cap a day ([generalist-growth.md](generalist-growth.md)). The rules below
  choose those next classes, and are the whole rule for casual; medium pays a second class beside the
  first once credits pile up (`beside`, 519).
- **Ships** (299): once the Ships group is open and the table's project is not, an open
  repeatable class is funded (319, `ships::ship_project`: of the classes within `ship_band`
  of the best strength per whole price at buy prices, the one completed least, so the fleet
  mixes) from what the objective's project, the projects that pay and the next purchase leave, every
  completion again (299). Once the career has felled the mothership and until it has Full Roster, each class
  within a third (`roster_band`) of the best is built once a timeline first (326, the best of its read:
  [326's write-up](../experiments/results/326_telescope_rate_and_player_pass/README.md)).
  `ship_finish` (335, on): a class already paid into is funded until done before another,
  while what it still owes can be had. `ship_reach` (378; 50 by default, 0 off): a class counts as open (for
  the pick and for `ship_finish`) only while the credits it still owes are within that
  percent of what the timeline's earning pace brings by the arrival (its credits earned so
  far over its calendar days, gaps counted) plus the credits on hand. Before it, the pick
  moved on to the class least built (a Dreadnought) late in a timeline, and it sat part paid
  at the arrival: 28% of the ship credits in 378's baseline. With every open class out of
  reach, no ship is funded, but `idle_ships` and `ship_day` still hold credits
  as for one; those credits count toward the reach, so the cheapest class comes back in.
- **`ship_day`** (340; on, 0 off): in Act 2, once boredom is at 85% of its cap (`LATE_AT`, 484)
  with a class open, the building pick skips a bottleneck's maker and stops after the boredom cap's
  building, `pg_run`'s Proving Grounds excepted (they are Earth Tech's, not the run's), and
  the idle credits go to Earth Tech again past the reserve (`idle_ships` holds them before).
  The credits then gather and the ship takes its funding cap from them. Before, each look
  saved for the next building and the ship got what was left: on 339's fresh-read seeds about
  a sixth of the cap.
- **`fuel_line`** (340, on): in Act 2 the first active pad's fuel (one launch's) is wanted
  even before it holds cargo, and its buy line is written whatever the look's credits, as
  the hands-free set's shipper keeps fuel on a built pad. Skilled was short of credits at
  about a quarter of its looks, and a loaded pad then waited for fuel.
- 340's tuning read (seeds 5171-5194, 8 timelines) found the two together best: 15 of 24
  careers felled the mothership, against 3 without either. On 48 fresh seeds skilled felled
  it in 16 careers against 12 without (within noise) and medium in 18 against 3. The arms:
  [340's write-up](../experiments/results/340_skilled_spending_and_launches/README.md).

**The ship-funding read.** `hh-sim timelines` prints a `ship funding:` line per timeline
(`--json`: `ship_funding`), and `handsfree` prints a `ships tN:` line. Each shows ships built,
credits paid in, the days a class was open, funded, with one ship at its cap, or begun with
fewer credits on hand than the cap, the
credits left in unfinished ships at the fall, what the agent's looks chose while a class was
open, and the timeline's credits spent by source (`timelines/ship_funding.rs`).
