# The generalist's research and science in Act 2

What the generalist ([generalist.md](generalist.md)) researches in an Act 2 run and where the
science comes from (498; every tier). The code: `agents/generalist/research.rs`. Numbers are
strategy, not rules; the knobs: [rulings/sim-knobs.md](rulings/sim-knobs.md). In Act 1, or with
`by_return=0`, it follows the table's order as before.

**What an item is worth** (`choices`): the credits it returns over the days the run has left, read
off its content row at each look, never a list of names:

- a sale price, a launch's propellant, the Load's size: this run's launches and pay a day so far;
- a building's output: what the extra copies' worth would cost to build and power, for a good the
  pads ship at most what the extra sells for;
- slower boredom, a stronger or cheaper Dream: the points saved at the boredom price
  ([generalist-programs.md](generalist-programs.md));
- blueprints of a building that raises boredom's cap: the first four copies' added days, less their
  price; the engines': the most part of what the speculators take;
- Dream, Promote, a better credit command: what its steps earn past the usual command's;
  Trade Promotion seldom passes, and bought every run it left the fleets of timelines 2 and 3 weaker and Earth Tech less than
  half. The estimate errs both ways, but one with its costs and days put right bought it most runs and played no better
  ([574](../experiments/results/574_sim_players_promote_again/README.md)). It follows Promote's numbers when they change
  ([576](../experiments/results/576_promote_balance_read/README.md));
- Thought Experiments: the science Theorize makes, and the Theorems behind it that pay.

The days left are the boredom left over the mean of its growth now and at the run's end, less the
Dreams' relief, at most the timeline's own and 2,000. The yearly escalation is left out, and so is a
Theorem's cut of it: with both priced in, runs lasted 2,000 days longer on Class A Theorems, earned
less and held 266 less fleet (SE 14, seeds 6657-6680). A longer run is not worth all it costs.

**What it buys**, best return for its science first:

- anything at 30 science or less (`cheap`) at once: the first two blueprints, on which most of the rest waits;
- before a run's first launch nothing dearer than 20 (`opening`);
- then an item that returns at least half its science's price (`return_at`).
  Under its whole price, since the estimate leaves out what a longer run does for Insight and the
  fleet: at 100 the fleet read 119 less than at 50 (seeds 6657-6680);
- it holds credits for an item, ahead of ships, only when that returns one and a half times its price;
- nothing else: science past that goes to Earth.

**Where the science comes from.** Labs first: one more while the labs owned would take over half the
run's days left to make what is wanted. The main program buys the rest: what the next item
lacks, a day of it at least (537: short of 2 science with 4 processors, they bought none, and whole timelines
ran without Advanced Blueprints). Labs make over four fifths of a skilled career's science, Theorize a tenth, and Buy Science
the rest (499). Earth Tech gets what the labs
make once nothing is worth researching.

**The rest of the run's prices moved with it.** A slower purchase may take a quarter of the run's days
left to pay back (`returns`), not a fixed 100 days: runs now last thousands. A ship whose credits are
all paid has its goods bought (`ship_goods`): Cutters used to wait years on propellant with 100,000
credits in hand. And once the objective project's credits are paid, a maker of its slowest good comes
before growth (`goal_goods`): half of casual's careers waited two or three timelines for Artificial
Cognition's circuits on one Fabricator, their runs at 1,600 days without the Cortex (casual +163
fleet, SE 20).

**Tried and dropped** (seeds 6657-6680, timelines 2-4; arms:
[498's write-up](../experiments/results/498_sim_players_adapt_to_science/README.md)): pricing by what
the last run earned, holding credits for every item worth it, a fixed order
for casual, a higher bar for casual, no more labs than processors, everything at 100 science or less
at once, buying the
goods of every funded project or from idle steps, surplus credits to the weaker ship classes or to
science for Earth Tech, projects that raise Earth's research ahead of ships.
