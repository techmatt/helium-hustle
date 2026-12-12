# The generalist's ships

How the generalist ([generalist.md](generalist.md)) funds its own ships and keeps its pads
fueled late in a run. Numbers are strategy, not rules (docs/rulings/sim.md).

- **Ships** (299): once the Ships group is open and the table's project is not, an open
  repeatable class is funded (319, `view::ship_project`: of the classes within 4/5 of the best
  strength per whole price at buy prices, the one completed least, so the fleet mixes) the
  same way as the rank-5 project, from what the objective's project doesn't still need, its
  credits at no less than `fund_share` of the credits earned a day (`ship_share=N` sets that
  share apart; 326's 35 and 65 both read worse), every completion again (299). `fleet=N`
  (326, bits; 12 by default): 2 builds each class within a third of the best once a timeline
  first; 4 only until the career has Full Roster; 8 only once it has felled the mothership.
  12 read best: [326's write-up](../experiments/results/326_telescope_rate_and_player_pass/README.md).
  `ship_finish` (335, on): a class already paid into is funded until done before another,
  while what it still owes can be had.
- **`ship_day`** (340; 1200 by default, 0 off): in Act 2, from run day 1200 with a class
  open, the building pick skips a bottleneck's maker and stops after the boredom cap's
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
