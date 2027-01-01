# The generalist's ships

How the generalist ([generalist.md](generalist.md), *Projects*) funds its own ships and keeps its pads fueled
late in a run; the timeline's own projects: [generalist-projects.md](generalist-projects.md). Numbers are strategy, not
rules (docs/rulings/sim.md); each knob in one line:
[rulings/sim-knobs-act2.md](rulings/sim-knobs-act2.md) (its pads and ships) and [rulings/sim-knobs.md](rulings/sim-knobs.md) (the rest).

- **Skilled's order in Act 2** (484; not with `simple_ships`): behind the projects that pay, the shortest color's ship
  within `ship_reach` leads, and while credits pile up the next (the same color's light, then the next color's) are funded beside
  it, as each takes at most its funding cap a day ([generalist-growth.md](generalist-growth.md)). The rules below
  choose those next classes, and are the whole rule for medium and casual, which pay a second class beside the
  first once credits pile up (`beside`, 519; casual since 545).
- **Ships** (299): once the Ships group is open and the table's project is not, an open
  repeatable class is funded (542, `ships::ship_project`: of the color the fleet strip shows
  least of, its heavy if that is open and can be finished, else its light) from what the objective's project, the projects that pay and the next purchase leave, every
  completion again (299).
  `ship_finish` (335, on): a class already paid into is funded until done before another,
  while what it still owes can be had. `ship_reach` (378; 50 by default, 0 off; every tier's, on every class, since 550): a class counts as open (for
  the pick and for `ship_finish`) only while the credits it still owes are within that
  percent of what the timeline's earning pace brings by the arrival (its credits earned so
  far over the days it has run, gaps counted) plus the credits on hand. Before it, the pick
  moved on to the class least built (a Dreadnought) late in a timeline, and it sat part paid
  at the arrival: 28% of the ship credits in 378's baseline. With every open class out of
  reach, no ship is funded, but `idle_ships` and `ship_day` still hold credits
  as for one; those credits count toward the reach, so the cheapest class comes back in.
  A class not yet begun asks the same of its goods (657): what the base makes of each past its use, and one a day bought, brings what it
  costs in that percent of the days left. Before, casual ended 19 to 21 timelines in 24 with a Cutter fully paid in credits and its
  propellant owed, a third of its ship money: a processor buys one propellant a day, and a Cutter asks thousands. Casual's fleet gained 4 and 6
  in timelines 2 and 3 (SE 1.5); medium's and skilled's read level.
  Read and left out (657): more makers of the good a paid ship waits on, and a higher daily rate for it. Both strand fewer ships, but the fleet
  read level and skilled earned less.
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

- **`owed`** (551, on): the goods of every ship and project under way that a look is funding keep up with its credits, and come before the
  pads' loads, where 519's `lead` covered the leading class alone. Programs buy a good whose paid share is
  behind. Before, players paid a ship's credits and left its goods owed: medium held 181,000 credits
  in unfinished ships at the end of timeline 2, and 30,000 with it
  ([551's write-up](../experiments/results/551_fleet_balance_two_ways/README.md)).

**The two specialists** (551; `agents::EARTH_FIRST_KNOBS`, `OWN_SHIPS_KNOBS`; `timelines --player earth-first` or
`own-ships`): skilled leaning one way, to read whether Act 2 can be won either way. They lean, and no more: Earth first still pays
more for ships of its own than for Drydocks, and own ships first still flies beside a fleet Earth mostly built. Measuring players, not tiers.
**Earth first** ticks Industry alone all timeline, Fringe's own rule aside (`deep=1`) and buys the Orbital Drydock while it returns three quarters
of its price (`yards=75`); its own ships get what is left. **Own ships first** never buys the Drydock
(`yards=0`), so its credits go to ships. Both launch, as launches are the income, and both keep
the alert level up, as it costs a few thousand credits a timeline.

**The ship-funding read.** `hh-sim timelines` prints a `ship funding:` line per timeline
(`--json`: `ship_funding`), and `handsfree` prints a `ships tN:` line. Each shows ships built,
credits paid in, the days a class was open, funded, with one ship at its cap, or begun with
fewer credits on hand than the cap, the
credits left in unfinished ships at the fall, what the agent's looks chose while a class was
open, and those days' credits earned and spent by source (`timelines/ship_funding.rs`): the days before the first
class is on sale (625: until Earth Tech opens one) aren't in it. What commands cost over the whole timeline:
`market.command_costs`.
