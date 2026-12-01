# The planner

The skilled sim player models the economy from content instead of running a searched build
order (Matt's rulings: [rulings/sim-players.md](rulings/sim-players.md)). It reads the
content tables, the config and the state; its numbers are player strategy (knobs), not
rules. The other players: [agents.md](agents.md).

## The planner under the author (`agents/planner/under.rs`, 189)

The skilled tier (Matt, 191). It is the program author ([author.md](author.md)) with the `econ`
knob: the planner decides **what to build and what to research**, in place of the builder's
weights, a plan's build order and labs, and the fixed research order. Programs, pads, Dream,
the projects funded, Fund's command and retirement stay the author's.

`hh-sim axes --skills skilled` plays it on the three-run arc (`agents::skilled`:
`author:econ=1,cond=0,commit=<axis>,fund_procs=3,plan=econ_arc`), as do `vs-human --skilled`
and the live autoplayer's skilled player. The plan (`configs/sim/plans/econ_arc.json`, built
in) is hand-written and holds only what stays the author's: the projects each run funds, the
credits they leave for fuel, run 2's retirement at rank 5, the Telescope's shares, the
market program. **Tools off** (191): `tool=0` plays with no boredom tool (no Dream or
Theorize, no Recreation Dome, none of their research), `promote=0` with no Promote (no
export line proposed, none of its research); `axes --knobs tool=0,promote=0` is the player
the Telescope is sized against.

**The goal** is read from content at every look (`Brain::needs`): the active quest's
condition, the plan phase's projects, the author's boredom tool. Each is walked back to what
is unmet: a building, the research that opens it, the science that buys the research, the
maker of the science; a pad and the good's maker for a launch quest; what opens Fund for a
rank; a maker of each thing the boredom tool spends. A project or a rank is a basket paid in
over days at the model's rates.

**One measure, days to the goal.** In the goal's order, the first need with a step worth
buying gets it:

- a step the goal can't move without (a part nothing makes) is bought at once, unless a
  growth chain bought first gets that step sooner on the model (then the growth chain);
- a chain that cuts a basket's days by more than it takes to afford is bought when the
  goal's days plus `margin` no longer fit the days boredom leaves the run, or when no growth
  chain pays back within `quick` days; only a chain the basket still fits the run after
  (its steps' boredom counted), or one that gets more of an unreachable basket paid;
- once a basket fits only just, purchases stop and its projects take the income.

**Growth** fills the rest. The model proposes chains: each buildable building alone, with
the makers of what it would run short of (inputs bought, made, or made faster where its
makers are slow), twice, and with a pad; each research that opens or scales a recipe.
Within a chain, makers come first and power just before the piece that needs it. A chain is
bought on the model piece by piece and scored by the days to afford it plus the days its
added income takes to pay it back, kept when that fits `fit` percent of the run's days
left. The added income is counted over the run's days left as they would then stand: a
chain whose steps add boredom (a Data Center's Sell Cloud Compute) shortens the run. No chain may take the energy the panels make below what the buildings and the
processors' steps use (or lower still, where it is below already): the engine starves whole
buildings in its own order, where the model slows them all alike.

**The model** (`Econ::flow`) is 188's steady-state solve plus the steps as the author's main
program spends them: loads for what the pads sell (at `demand`, no faster than launch
saturation fades), fuel bought when none is made, the rest on the best credit command the
energy runs, with the boredom those steps add. A good whose Promote command is open sells
at `promoted` demand (unset: the config's background with its whole lift) with one
processor on the author's market program; saturation caps it like any good. While a rank
is the goal Fund is seated on as many processors as gain the most score a day, each step
paid from the income, and the author seats no more. The run's days left are boredom's
growth plus what the steps add a day.

**The engine decides**, twice, by one rollout (`Author::rollout`): the author plays the rest
of the run on a fork, the model alone deciding from there, and the run is scored by the
main line's quests and the projects kept past a retirement done at its end; then a run its
plan retires ahead of one it doesn't; then by the least of its goal left unpaid (a rank's
score, a project's costs: a run that can't finish its goal still plays toward it); then by
the side quests done (each a permanent reward); then by the credits it earned (a run its
plan retires: by its days).

- *The run's strategy* (`Author::choose_policy`), at a run's first look and every
  `policy_days`: no export line, or the first pad's good sold promoted (its pad, its maker
  and the research that opens its Promote on the critical path, ahead of the goal's baskets
  or behind them); each with growth at its usual patience (`quick`) and at twice it; each
  with the spare steps on Sell Cloud Compute or idle (`quiet`: no boredom from them); and
  no export line without the boredom tool (`no_tool`: neither it nor its research).
- *The purchase* (`Author::fork_pick`): the model's top `forks` growth chains, and buying
  nothing for `horizon` days.

A Nationalist's Recreation Domes stay the author's (`Directives::rank_target`: bought from
half the boredom cap), not a chain of the planner's.

**What yields under the planner.** A project takes nothing the planner's pending purchase
asks for, and Fund seats only the processors the credits past its price pay for (with them
first no purchase was ever affordable); only the plan's projects and the act's capstone are
funded, one the run can't reach is dropped for the others, and all of them while the
quest's own basket (a rank's score) plus `margin` doesn't fit the run's days left; science
waits for the planner's research before a project takes it; Theorize waits while the goal
asks for science; labs pause when nothing asks for science; a run earning more a day (by
the model) than it has averaged is not retired as stale; a look ends at a retirement; the
author's later-act hand (`agents/arc.rs`) stays out. These are the places where "Fund,
projects, Dream and retirement stay the author's" gave way.

**What the reads found (191, rules 62).** Each Sell Cloud Compute step pays credits and
adds boredom, so a run's boredom cap bounds what it can earn that way. A launch pays more a
processor step than Cloud Compute once its bought fuel and its load and fuel steps are
counted, with no boredom, but only a little more, and it takes several Refineries to keep
one processor at it. The player therefore earns from Sell Cloud Compute and launches
little, and a rank-5 run 2 without a boredom tool is paid by one Cloud Compute processor
almost to the day. Promote adds at most `promote_lift` of the background, so no export
line is chosen for it; before rules 62 it was the credit engine (189). The figures:
[191's write-up](../experiments/results/191_market_boredom_rules_econ_tier_telescope/README.md).

A held purchase holds the credits for the land it lacks too (191: Fund took every credit
past a Storage Depot's price and it was never bought). Fund's seats and the boredom tool's
processors: [author.md](author.md).

Knobs: `under::KNOBS`. `PLANNER_DEBUG=<career tick, or run × 100000 + day>` prints every
chain weighed at that look; `PLANNER_POLICY=1` prints every strategy rollout's score.

## The reference opening (189)

The yardstick for a sim player's credits a day (Matt, 2026-11-30): the author on a fixed
script, `configs/sim/reference_opening.json` (a plan with `only`): two Solar Panels,
Excavators, a Smelter, a Launch Pad, two Refineries, the two Blueprints; nothing bought past
it, no project, Fund, market or construction program. `hh-sim axes --reference` plays it on
a fork from the start of run 1 and of `--last-run`'s run, before the planner's first look
there (a player without the planner has already acted in a run it chose to start), and
prints both beside each other with 189's bars (the launch share and the arc need `--window
DAYS --follow --last-run N`):

```sh
hh-sim axes --skills skilled --axes nationalist --seeds 8 --first-seed S --window 100000 --follow --last-run 3 --reference
```

`--knobs k=v,...` passes planner knobs. About 90 s for 8 seeds on 6 threads.

## Beyond Act 1

Not built. What the player would need for Act 2 and later:

- **Adversaries.** Rival crews arrive with land bought and triple its price; the model
  prices land at today's price and knows no pressure. It would need each adversary's
  pressure as a state it forecasts, and Contest Claims and Disrupt as recipes.
- **Timing.** Demand is one expected number. The calendar, the swarm's clock and a hard
  reset's date need the run's days left to come from the timeline, not from boredom alone.
- **Cross-run value.** A strategy is scored on one run. Earth techs, the vault and anything
  kept across a reset need a rollout that plays into the next run, or a value for what a
  run leaves behind.
- **Later-act goals.** The goal walk stops at Act 1's quests (`acts`); Experiment Labs,
  Earth tech points and the Dyson Sphere are conditions it doesn't read yet.
