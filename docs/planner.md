# The planner

The expert sim player models the economy from content instead of running a searched build
order (Matt's rulings: [rulings/sim-expert.md](rulings/sim-expert.md)). It reads the
content tables, the config and the state; its numbers are player strategy (knobs), not
rules. It runs **no rollouts**: what the engine used to decide on forks is a strategy
found offline ([strategies.md](strategies.md)). The other players: [agents.md](agents.md).

## The planner under the author (`agents/planner/under.rs`, `under/`, `econ.rs`; 189)

The expert's (221; casual, medium and skilled are the generalist, [agents.md](agents.md)).
It is the program author ([author.md](author.md)), always: the planner decides **what to build and what to
research**, in place of a plan's build order, labs and research. Programs, pads, Dream,
the projects funded, Fund's command and retirement stay the author's.

The expert plays it on Act 1's one run (288; `agents::expert`:
`author:econ=1,cond=0,commit=<axis>,fund_procs=3,plan=econ_arc,strat=<the axis's stored
start, else career>`), run only when Matt asks (`hh-sim strategy`, the toolbar's expert,
`--agents expert`); the hands-off player plays it at medium's looks until `if` opens
(`agents::expert_medium`). The plan
(`configs/sim/plans/econ_arc.json`, built in) is hand-written and holds only what stays the
author's: the projects it funds (Lunar Cartography from Full Load, the Telescope from every
surplus from Friends in High Places on), the credits they leave for fuel, the Telescope's
shares, the market program; one Act 1 run, with no retire phase and no `run:` phases. `strat=<start>` names the stored
strategies it plays (`career` with none stored: `Strategy::default()`; another start must be stored). **Tools off** (191): `tool=0`
plays with no boredom tool, `promote=0` with no Promote (the author's knobs, so an
`--agents` spec, e.g. `expert=author:...,tool=0,promote=0`).

**The goal** is read from content at every look (`Brain::needs`): the active quest's
condition, the plan phase's projects, the author's boredom tool. Each is walked back to what is
unmet: a building, the research that opens it, the science that buys the research, the
maker of the science; a pad and the good's maker for a launch quest; what opens Fund for a
rank; a maker of each thing the boredom tool spends. A project or a rank is a basket paid in
over days at the model's rates.

**A goal that fits the run** is played for the fewest days, in the goal's order:

- a step the goal can't move without (a part nothing makes) is bought at once, unless a
  growth chain bought first gets that step sooner on the model (then the growth chain);
- a chain that only cuts a basket's days is bought (the strategy's `shortcuts`) when the
  goal's days plus `margin` no longer fit the days boredom leaves the run, or when no
  growth chain pays back within `quick` days;
- once a basket fits only just, purchases stop and its projects take the income.

**A goal out of the run's reach** (197: what it asks of the things already coming in takes
over twice the run's days left, or the strategy's `pay_from` day has not come) is played for
what is paid in by the run's end: it presses nothing, credit growth decides, and the projects
take what growth leaves. From the strategy's `goal_from` day (199; a quest's project only)
growth instead buys the chain after which the project's **least-paid cost** stands highest
at the run's end by the model (`Brain::least_growth`: each cost's share is what is paid, what
the model's stock holds once the chain stands and what still comes in over the days left
from then; a chain that could not stand before the run ends is not weighed); a credit growth chain goes first when buying it first gets that chain sooner, and
credit growth goes on when no chain raises the least share. Before `pay_from` nothing is paid into a
project but what a full store would spill (a capped resource within a tenth of its cap,
at the rate the buildings make it) and Fund is not seated; paying starts sooner on the day a project's most a day
would otherwise leave something unpaid at the run's end.

**Growth** fills the rest. The model proposes chains: each buildable building alone, with
the makers of what it would run short of (inputs bought, made, or made faster where its
makers are slow), twice, and with a pad; each research that opens or scales a recipe; and
(197) **each credit command that needs setting up as a line** (a research to open it,
or inputs to make): that research, makers of what its steps spend for every processor
that would run it, a lab (or two) when its research has no science coming, and up to the
strategy's `procs` more processors. Within a chain, makers
come first and power just before the piece that needs it; a research not shown yet (its
group revealed by a building's first copy: `research::revealed_by`) comes after that
building. A chain is bought on the model piece by piece. It is kept when the days to
afford it plus the days to pay it back fit `fit` percent of the run's days left and it
nets `margin` percent over its cost by the run's end; the chain that nets the most is
followed. The added income is counted over the run's days left as they would then stand:
steps that add boredom shorten the run, a building that raises boredom's cap lengthens it.
No chain may take the energy the panels make below what the buildings and the steps use.

A chain whose head is a research is still the chain followed: its research is saved for,
and its next building that is open already is bought ahead.

**The model** (`Econ::flow`, `agents/planner/econ.rs`) is 188's steady-state solve plus the steps as the author's main
program spends them. A step is one run of a line: a tab of P processors runs its lit line P
times a day (430), and the author sizes its counts in days to match, so the main program's
runs a day are its processors and each load, fuel unit or earner run is one of them; a
launch holds the whole tab for its day, all P runs. Spent so: loads for what the pads sell (at `demand`, no faster than
the rate at which launches lower a demand level as hard as its drift lifts it), fuel bought when none is made, then **the credit commands the strategy
allows** (`earn`), most credits a step first, each as far as the energy and what the
buildings make of its inputs go (a bought input costs a step and most of the pay, so
inputs are made). A good whose Promote command is open sells at `promoted` demand with one
processor on the author's market program. Each good's price is then scaled by what its launches
leave of its demand level. While a rank is the goal and the run is paying
(from run `rank_run`), Fund is seated on as many processors as gain the most score a day. The run's days left are
boredom's growth plus what the steps add a day.

**Prices are the engine's (317).** A launch pays its base value × the act's factor
(`shipments::act_pay_mult`: Act 2's launch pay, 310) × `shipment_credit_mult` × the
model's demand; a credit command pays its content credits × `programs::sales_factor` at the
look (310's fade of a run's command credits in Act 2; 1 in Act 1; 317's read:
`experiments/results/317_sim_player_update/`). A run's days left grow boredom as the engine
does, past the last phase by `boredom::escalation` too.
The author also pays ATLAS as the generalist does (`appease`, `agents::appease_atlas`).
Priced so, Act 2's first timeline built a launch-only economy, and quest 2.1's chain began
with a Research Lab whose circuits nothing made and no command buys (the model, not seeing
circuits, never chained a Fabricator): the author now buys such a part's maker when the
pick waits on it, the maker the look's target until bought so its bought inputs are
bridged (`Author::build`).

**The spare steps** run the allowed credit command worth the most a step now, counting
the share of the steps its inputs cover (`Brain::filler`). With the strategy's `rest`,
while nothing is being bought and no goal owes credits, they run the best that adds no
boredom.

A Nationalist's Recreation Domes are bought by the author from half the boredom cap
(`Directives::rank_target`), and by growth where a Dome's days pay for it.

**What yields under the planner.** A project takes nothing the planner's pending purchase
asks for, and Fund seats only the processors the credits past its price pay for; only the
plan's projects and the act's capstone are funded, one the run can't reach is dropped for
the others, and all of them while the quest's own basket (a rank's score) plus `margin`
doesn't fit the run's days left; science waits for the planner's research before a project
takes it; a boredom tool that spends science (none at present) waits while the goal asks for it; labs pause when nothing asks for
science; a run earning more a day (by the model) than it has averaged is not retired as
stale; a look ends at a retirement; the author's later-act hand (`agents/arc.rs`) stays out
unless the `acts` knob names a later act (the autopilot's drivers: `acts=9`).

**Names** (197; binds the expert, 221). No source file the expert runs names a building, a
command or a research: each is asked of content by the part it plays (`agents/roles.rs`:
the command that loads pads, the one that buys a resource, an axis's boredom tool, what
makes science), and a test holds the files to it (`the_sim_players_name_no_content`). The
plain author and its research lists are gone (200); the Blueprints list the author's
Theorize check reads (`BLUEPRINTS`) and the `greedy` fixture's weights live in
`builder.rs`. Still named, in the hand-written arc
plan and the author: Act 1's projects and quests (`PROJECTS`, `CAPSTONES`, `econ_arc.json`).

**What the reads found.** Rules 62 (191): each Sell Cloud Compute step pays credits and
adds boredom, so the boredom cap bounds what a run earns that way; a rank-5 run 2 without
a boredom tool is paid by one Cloud Compute processor almost to the day. Rules 63 (197):
the lines the search finds, written as play advice, are in
[197's write-up](../experiments/results/197_skilled_player_search_then_fast_policy/README.md).

A held purchase holds the credits for the land it lacks too. Fund's seats and the boredom
tool's processors: [author.md](author.md).

Knobs: `under::KNOBS`. The `fit` knob is ignored while a stored strategy plays: the
strategy's own `fit` replaces it at each run's start. `PLANNER_DEBUG=<career tick, or run × 100000 + day>` prints every
chain weighed at that look, the credit commands it counts and why a chain was left out; a
trailing `+` prints the first look at or after that day. A `cand` line's columns: `wait`
days to afford the chain, `cost` credits, `gain` the credits a day it adds as a share of
what the run earns over its days left, `score` the ideology score a day with Fund seated
(hundredths); `cand out (why)` is a chain that could not be bought on the model.

## The reference opening (189)

The yardstick for a sim player's credits a day (Matt, 2026-11-30): the author on a fixed
script, `configs/sim/reference_opening.json` (a plan with `only`): two Solar Panels,
Excavators, a Smelter, a Launch Pad, two Refineries, the two Blueprints; nothing bought past
it, no project, Fund, market or construction program. `hh-sim axes --reference` plays it on
a fork from the start of run 1 and of `--last-run`'s run, and prints both beside each other
with 189's bars (the launch share and the arc need `--window DAYS --follow --last-run N`;
the bars' run 3 is from the three-run arc, and since 288 runs 2 on are Act 2's):

```sh
hh-sim axes --skills skilled --axes nationalist --seeds 8 --first-seed S --window 100000 --follow --last-run 3 --reference
```

There the skilled player is the generalist; `--knobs k=v,...` passes its knobs
(`generalist::KNOBS`). `hh-sim strategy read START --reference` plays it from any start
beside the expert.

## Beyond Act 1

Not built. What the player would need for Act 2 and later:

- **Adversaries.** Land owned past his mark in Act 2 draws ATLAS, whose Land rush raises its price; the
  model prices land at today's price and knows no adversary. It would need ATLAS's Strength and
  the speculators' waves as states it forecasts, and ATLAS's Insight price as a recipe.
- **Timing.** Demand is one expected number. The calendar, the swarm's clock and a hard
  reset's date need the run's days left to come from the timeline, not from boredom alone.
- **Cross-run value.** The search's career stage (200) scores a run by the career it leaves
  over Act 1's runs (strategies.md); Earth Tech, the vault and anything kept across a reset
  are not in that score yet.
- **Later-act goals.** The goal walk stops at Act 1's quests (`acts`); Proving Grounds,
  Earth Tech points and the Dyson Sphere are conditions it doesn't read yet.
