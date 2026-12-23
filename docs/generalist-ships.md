# The generalist's ships

How the generalist ([generalist.md](generalist.md), *Projects*) funds its axis's rank-5
project and its own ships and keeps its pads fueled late in a run. Numbers are strategy, not
rules (docs/rulings/sim.md); each knob in one line: [rulings/sim-knobs.md](rulings/sim-knobs.md).

- **Its axis's rank-5 project** (291: the Power Export Treaty, the AI Consciousness Act, the
  Universal Research Archive), in Act 2 once open and while the table's project is not, is
  funded as any project beside the objective's, from what that one doesn't still need, when
  it pays: the rest of its cost at buy prices (a quarter of that for a resource it makes) over
  its rewards' worth a day (`reward_gain`: energy the cap throws away × the sale price;
  Insight a day × 0.25 at 20 credits, less Introspect's circuits, plus its boredom relief at
  the boredom price; the science of the run's research over the run's days, at least 600)
  within 15 `payback`s (a timeline project outlasts a building about 15 times), and on once
  paid into, whatever it pays that day. Its credits come at no less than `fund_share` of the
  credits earned a day: from leftovers alone growth took them all (seed 4133's Power Export Treaty:
  never past 440 of 2,000 in a timeline).
- **Ships** (299): once the Ships group is open and the table's project is not, an open
  repeatable class is funded (319, `view::ship_project`: of the classes within `ship_band`
  of the best strength per whole price at buy prices, the one completed least, so the fleet
  mixes) the same way as the rank-5 project, from what the objective's project doesn't still
  need, its credits at no less than `ship_share` of the credits earned a day, every completion again
  (299). Once the career has felled the mothership and until it has Full Roster, each class
  within a third (`roster_band`) of the best is built once a timeline first (326, the best of its read:
  [326's write-up](../experiments/results/326_telescope_rate_and_player_pass/README.md)).
  `ship_finish` (335, on): a class already paid into is funded until done before another,
  while what it still owes can be had. `ship_reach` (378; 50 by default, 0 off): a class counts as open (for
  the pick and for `ship_finish`) only while the credits it still owes are within that
  percent of what the timeline's earning pace brings by the arrival (its credits earned so
  far over its calendar days, gaps counted) plus the credits on hand. Before it, the pick
  moved on to the class least built (a Dreadnought) late in a timeline, and it sat part paid
  at the arrival: 28% of the ship credits in 378's baseline. With every open class out of
  reach, no ship is funded, but `idle_ships`, `ship_day` and `rush_day` still hold credits
  as for one; those credits count toward the reach, so the cheapest class comes back in.
- **`grant`** (448; 100 by default, 0 off): a Science Institute Grant takes the ship's place when its worth
  to the fleet beats the best class's strength at its price. Its worth is the points a day it adds
  (its own and what its Focus moves, unticked tracks at half) × the days left, in rows, at
  `ROW_STRENGTH` a row × the share of the calendar left. At today's numbers the first grant is worth
  a quarter to a half of what its price buys in ships at best, so none is bought.
- **`ship_day`** (340; 1200 by default, 0 off): in Act 2, from run day 1200 with a class
  open, the building pick skips a bottleneck's maker and stops after the boredom cap's
  building, `pg_run`'s Proving Grounds excepted (they are Earth Tech's, not the run's), and
  the idle credits go to Earth Tech again past the reserve (`idle_ships` holds them before).
  The credits then gather and the ship takes its funding cap from them. Before, each look
  saved for the next building and the ship got what was left: on 339's fresh-read seeds about
  a sixth of the cap.
- **`rush_day`** (366; 1400 by default, 0 off): in Act 2, from run day 1400 with a class
  open, the ship is funded at its most a day of each cost on hand that the objective's
  project doesn't still need (as the hands-free set's
  earner funds its Cutters `all` once its economy is built), holding nothing back for the
  look's target (a Dome waits on what the drain leaves) or the next research, and the idle
  credits stop buying science for Earth Tech: they wait for the ship. It sits after
  `ship_day`, so the building pick has already stopped growing the run (a `rush_day` below
  `ship_day` drains beside the full pick: unread). Before, past `ship_day` those credits went
  back to Earth Tech and the ship got only the excess over a gap: about 35% of a timeline's
  credits reached ships, against the set's ~65%, so it built about one Cutter a timeline to
  the set's three. Earlier is worse: from day 600 the drain starved the run (launches a
  timeline 97 to 34). The tuning arms: [366's write-up](../experiments/results/366_winning_generalist/README.md).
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
