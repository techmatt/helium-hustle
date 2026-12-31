# The generalist's projects

How the generalist ([generalist.md](generalist.md)) decides which of a timeline's own projects to pay for
in Act 2 (537; `generalist/projects.rs`). Ships: [generalist-ships.md](generalist-ships.md). Numbers are
strategy, not rules (docs/rulings/sim.md); each knob in one line:
[rulings/sim-knobs-act2.md](rulings/sim-knobs-act2.md), *Projects*.

**Judged by return.** At every look each open project it can come by the goods for is priced and valued
(`judge`):

- **Its price:** what it still owes: credits as they are, a good its pads sell at its launch price, one it only
  makes at a quarter of the buy price, energy at 2 credits, any other at the buy price; nothing for a good
  standing at its cap.
- **Its return:** each reward over the days the timeline still plays once the project could be paid for (at most
  its cap a day), or over the runs still to start. One that lasts past the timeline counts for this one only.
  Launch pay, speculators' takes and research are read off the run under way, so a run just begun shows a small
  return and pays later.

The Foundation Grant is paid for first by every tier once it is open, whatever it returns (`ALWAYS`; Matt, 538: every
player is meant to take it), until all of its costs are paid, goods included (540), and outside the count below. After it, it pays for the best returns first, at most `projects` of them (skilled 9, medium 2, casual and the simple
player 1). One that returns less than 150% of its price (`PAYS_AT`) gets no credits, only goods standing
at their caps. Nothing else is bought in a
fixed order, and any other project dear, late or poor in reward is skipped.

**What each reward is taken to return** (`reward_worth`):

| Reward | Counted as |
|---|---|
| Free starting buildings, starting research (a run's free science at its price) (Foundation Grant, Blueprint Archive) | 2 × √(their price × a run's credits) a run: they put a run whose income climbs evenly that many days ahead, at its last days' pace |
| Cheaper research | the cut on 80% of what the run has researched, a run |
| Cheaper or more land | the cut on what this run has spent on land, a run, and once more for this one (in the last run, on what it still should) |
| More Regolith from Excavators (Lunar Cartography, 538) | the share more of what they dig now, a day, at the price a cost in Regolith is counted at; nothing with Regolith at its cap |
| A good's demand, or every good's | the share of launch pay it lifts, a day (a nudge: beside the good's own Promotes) |
| More shipyard output (the Orbital Drydock, 550) | its share of the ship points Earth's yards still make by the arrival (at today's output and a full alert level, or what the last timeline made less this one's so far, the larger; 551), as fleet strength at what the best open ship class's strength costs (nothing in timeline 1, where no ship opens; 602); paid for at `yards` percent of its price |
| Rarer speculator waves | the same share of what speculators take, a day |
| Stronger Promotes | what the launches sell for with them, less without, a day, at one Promote a day in all |
| Cheaper Buy Energy | what it saves on the energy programs buy, at most 1/40 of the credits earned |
| Cheaper Fund, better credit commands | by the steps programs give those commands (`programmed`) |
| Science or Insight, sold spare energy | the amount a day at its price, an Insight at its worth ([generalist-insight.md](generalist-insight.md)) |
| Earth's research, Earth Tech points, Focus | rows of Earth Tech, as fleet strength, priced the same way |
| The Telescope's alert, the Jammer | a fixed strength over the years left (`FLAG_STRENGTH`) |

**How it is paid.**

- One that returns 400% of its price (`LEAD_AT`) comes ahead of the run's growth, the objective and the ships,
  like the table's own project (AEGIS), until its credits are paid; its goods then come in beside the ships. So does the Foundation Grant,
  whatever it returns, but until its goods are paid too (540): AEGIS aside, no other project or ship gets credits before then, nor does the rank's Fund program run (but the alert plan's, from timeline 2: `alert`, 545), while the Grant can still be paid in time. With the Grant dropped once its
  credits were in, casual turned to the Blueprint Archive and three careers of twelve finished the Grant decades late
  ([540](../experiments/results/540_casual_grant_first_until_paid/README.md)). The next building, launch fuel and research still keep their own credits first, and nothing is paid before a
  run's first launch.
- The others are paid beside the objective, from what its needs, the next purchase and the launches leave, ahead
  of the ships.
- The goods of one already paid into keep up with its credits and come before the pads' loads, as a ship's do (`owed`, 551).
- With the Earth Tech funnel open, a project asks for the science made a day too: it is paid before Earth (606).

**What set the numbers** (537, seeds 6657-6680, timelines 2-3, skilled Nationalist unless said;
[the write-up](../experiments/results/537_project_costs_and_sim_players/README.md)): never paying for the
Foundation Grant cost 230 fleet (SE 15), the Telescope 94 (SE 16), the Blueprint Archive 54 (SE 13), the
Dossier 32 (SE 9), and
never buying the Microwave Receiver gained 53 (SE 20) while its saving was read off all energy made. Paying from 100%
of the price read 30 less (SE 16); leading from 200% read level, from 800% 16 to 24 less (SE 10).

**A read's arms:** `no_project=N` never pays for content's Nth project (the main quest's own aside);
`want_project=N` pays for it first whatever it returns (once, where it repeats), from `want_year=Y` years into each timeline, and with
`want_row=1` ticks its Earth Tech row's track until it is reached. In Act 1 only an arm
pays for Lunar Cartography. 537's `worth.py` plays the arms from careers saved at a timeline's start, 12 seeds an arm
in 20-30 s on 6 threads (`worth.py given`: the project's Earth Tech row given on day 0, `timelines --row`). Arms from timelines 2 and 3 say nothing
about timeline 1, where a run earns 10-25k until late: a cost change is also played from a new game (`timelines --timelines 2`), as
[538](../experiments/results/538_project_costs_round_2/README.md) did, where a milder form of 537's proposal cost skilled 187k of 311k.

**Big Launch** (the side quest: a full launch at 110% demand, then each run's first full launch at 125%) is not aimed for: it
raises one launch a run, a few hundred credits of a run's 25,000 to 300,000, and takes Promotes and engines enough to hold a good
past 110%, more than that returns. A career that reaches 110% on its way completes it (601: 1 of 24 skilled in 3 timelines).
