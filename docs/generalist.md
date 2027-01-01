# The generalist (`agents/generalist.rs`)

The default sim player ([rulings/sim-players.md](rulings/sim-players.md)); the other players:
[agents.md](agents.md). Casual and medium are it knowing less (433: the tiers,
[rulings/sim-players.md](rulings/sim-players.md)), strong is skilled, and the live autoplayer
plays it (strong by default) in wasm (`live::spec`). It looks every 15 days (casual: 45). **Every knob named
here is defined in one line in [rulings/sim-knobs.md](rulings/sim-knobs.md) or
[rulings/sim-knobs-act2.md](rulings/sim-knobs-act2.md)**; this page is
how the player behaves. Its programs and prices:
[generalist-programs.md](generalist-programs.md); its ships and pad fuel: [generalist-ships.md](generalist-ships.md);
how it makes and values Insight: [generalist-insight.md](generalist-insight.md); what it plays each timeline for, and when it warns
Earth: [generalist-plans.md](generalist-plans.md);
how it grows an Act 2 run, which comes ahead of all of *Builds* below but the quest's building
and a bottleneck's maker it can pay for: [generalist-growth.md](generalist-growth.md).
Heuristic: nothing searched or stored. Its **objective** is the main quest's next step read
from the quest's condition (a building, a cargo, trade credits, a rank, a project). In Act 2,
while the quest asks for nothing it can work on (Busy Skies' fleet share, First Encounter's wave),
a run is free: it grows, ships and funds, and plays for its axis's rank (`act2_rank`, below). A timeline played for a record has no ships ([generalist-plans.md](generalist-plans.md)). From timeline 2 a Nationalist
also funds its way to rank 3 early in every run until the alert bar is full, beside whatever else it does (`alert`, 545). A look reads one view
of the game, built again only after a purchase, launch, pick, Cortex point or retirement
(`one_view`), so its other choices read the game as the look found it (the check a change
to the player's speed or view takes: [rulings/sim.md](rulings/sim.md), *View*). At each look:

- **Builds**, the first that applies (the full order: `Generalist::pick`,
  `generalist/pick.rs`): the quest's building, or a science maker while that building waits on
  research (The Lunar Frontier's Proving Grounds behind its Charter, which becomes the focus research);
  a maker that needs no research for what waits on it (544, `ahead_of_research`: an Excavator while
  the quest's building, or before a run's first launch every maker of a good the pads sell, waits
  on its research; only once its price and its energy are there);
  energy storage while the Mass Driver's pulse is past the energy cap (Batteries); the
  bottleneck's cheapest maker (a resource consumed faster than made, the worst first: starve
  nothing; not one cheaper bought, [*Buy or make*](generalist-programs.md); of its makers, the cheapest per unit made, its
  upkeep over `UPKEEP_DAYS` counted); once its boredom tool command is open, a maker of
  each input it lacks (Dream's He-3); a building that raises boredom's cap once boredom is
  at `cap_at`% of it; the objective's line (a pad and its good's maker for a cargo; for a rank,
  processors and labs while its Fund research is locked; for a project, a second processor);
  the export line (Act 1's, and not under a rank or a project aim: in Act 2 the pads and their
  goods' makers come from [growth](generalist-growth.md)); in Act 2 the table's `Build` counts
  up to `pg_run` Proving Grounds in a run that has their Charter (only once the quest
  asks for one), a project too (0 by default since 484: at 2 Earth Tech
  a day each they cost the fleet more than they gave it); pads and makers that keep goods
  moving (another pad for a good at its cap with no pad loading it, not while a full pad on
  it waits on a launch's energy or fuel, 406); then *a bit of everything* (a
  Meditation Garden is useful while it dreams, its day its relief (at the Gardens' effectiveness) on each Dream a day at the
  boredom price), the useful building of fastest payback (under a rank, only within `payback`
  days; none under a project, nor the boredom-cap building). Each target is resolved to what
  it needs first (energy; storage that can itself be bought, so a Storage Depot priced past
  the regolith cap gives way to the Lava-Tube Vault, and a building priced past a cap no
  buyable store lifts is no target; a maker over buying an input not made past what is
  eaten; for a material whose owned makers starve, the missing input's maker).
- **Processors:** the granting building cheapest per processor granted, valued at the credit
  command's credits a step a processor.
- **The Mass Driver** (opened by timeline 3 in about a third of skilled careers since 574, whose engines leave less science for Earth Tech, and seldom built by then): a segment is worth its one free Load a day of the goods the pads leave
  lying, at their price (513). It carries the good the
  owned buildings make most of in credits (re-pointed when its good stops being made); its
  launch energy spread over a load counts as use.
- **Research:** in Act 2 what returns most for its science
  ([generalist-research.md](generalist-research.md)). In Act 1 cheap research first, then the objective's (a rank's Fund research, then
  its boredom tool's; the quest building's), then the table's, then the cheapest. Only research whose
  prerequisite is done this run counts. Never one that only sets a career flag (the program
  language, the fast speeds) nor Grid Recalibration (it buys power plants by price and would pay the surcharge on
  each): `agents::buys_research`. While a rank is funded, no science is
  bought for research (idle credits still buy science for Earth Tech while the funnel is
  open; with `idle_ships`, not while a ship class is open).
- **Earth Tech:** each "Pick one" takes the table's part (buildings' 20% less energy at Electrochemistry,
  so no Fuel Cells; the Meditation Garden at its row), at the look it waits; the tracks ticked are the first of the table's rows not yet reached (else the open passive track whose
  next row is nearest): Society to its first row (Artificial Cognition), Aerospace up to the Mass Driver, then Industry (519; from timeline 2 Industry alone before);
  plus Fringe until its first row, Fringe Dividends (it
  grows only while ticked), while half of what is directed a day would bring it within
  `fringe_years` calendar years (never, at 444's numbers).
  The funnel sends Earth all the science nothing else spends while no research waits (the labs reach it in `RESEARCH_REACH_DAYS`, the program would buy its science, or it
  is the objective's; and it fits the science cap; from timeline 2 only the research
  worth buying counts past run day `funnel_day`); then credits past twice the
  target's and a reserve buy science, which goes to Earth too.
- **Plays the speculators' counters** (Act 2, Promote lines in Act 1 too once Trade
  Promotion is had; `engines`, `promote`; not casual): once a wave has landed this run and a good ships,
  their research (Market Awareness, Trade Promotion, Speculator Analysis, bought again each run)
  when it returns its price, as any other in Act 2 (498); an Arbitrage Engine, under any aim, while it pays back within
  `payback` days: the run's launch credits a day per good shipped × how much more of its demand
  the good would keep with the smaller crowd the engine holds it to, less its
  upkeep's energy. The waves keep coming, so a crowd settles where what leaves makes up what lands: an engine keeps it
  lower by what it removes a day over the share that leaves by itself (574; priced as if no further wave came, almost none was
  built; 484's try at the same read level or worse on the rules of its day); in Act 2 one processor on a tab of its own (once main,
  Fund and the boredom tool have theirs) promotes the goods shipped, turn by turn, once the run has bought Trade Promotion
  ([generalist-research.md](generalist-research.md)).
- **Insight and ATLAS** ([generalist-insight.md](generalist-insight.md)): keeps processors on Introspect, and pays
  ATLAS only for an action that would cost more than its price (not casual).
- **Idles a glutted maker:** one eating a material into goods all at their cap, with
  no pad or Mass Driver room (406: a pad returning within `max_gap` days counts as room)
  and no building eating them; it eats nothing in the
  starve-nothing count. (405) Before Launch Pads opens, while a pad holding its launch (full,
  or the quest's ask) waits on a launch's energy, every maker with energy upkeep idles too.
  (498) Where energy isn't planned (Act 1, `starved`), with none left and the objective project's credits paid, only the
  makers of what it still lacks run, the steps that eat energy rest, and science goes to it before research:
  else its last science could wait for good on unpowered labs.
- **Programs, prices, buy or make, and boredom's price in Act 2:**
  [generalist-programs.md](generalist-programs.md).
- **Act 2's rank** (`act2_rank`, 519; not casual): a free objective in Act 2 is played as for rank 3 for the
  Humanist (cheaper land and two goods' output: about +50 fleet over none, SE 13, two sets of seeds) and rank 5 for the
  Rationalist (Earth's research, and its project: about +120, SE 11); the Nationalist plays for none past `alert`'s early one (3 all timeline read 140 less, SE 12). A Nationalist rank adds to the alert level a day
  ([rules/scouts.md](rules/scouts.md)). Its
  axis's rank-5 project never opens under rank 5.
- **Projects:** the table's project while open (Fund waits, but `alert`'s) takes the excess, its credits
  ahead of every building's (past the target's price, as any project, with `table_hold`;
  with `table_hold=0` Act 2's first run, one processor, builds next to nothing while it
  funds); else the objective's, past what its target needs. While the credits on
  hand cover what it owes (Act 2: once they are paid, `goal_goods`), a maker of its material slowest to
  finish at what is spared of it (past 100 days: the Telescope's circuits from one Fabricator). A look holds
  the target building's price and sets project rates from what is past it; in the day the
  programs' buys and commands spend first and the projects drain from what they leave
  ([rules/day.md](rules/day.md)). A later timeline's first run is a fresh
  base that earns little early on, so a project funded from it takes runs. In Act 2 **the
  timeline's own projects** are weighed by what they return against what they cost, and those that pay are funded,
  one that returns many times its price ahead of everything ([generalist-projects.md](generalist-projects.md)); then **a ship class**; late in a run the building pick gives way to the ship (`ship_day`), and a pad's
  fuel is always bought (`fuel_line`): [generalist-ships.md](generalist-ships.md). Excess funding stays on (the
  default): what its caps would cut funds open projects.
- **Cortex:** points along the table's path (skilled's, or the simple one: `simple_talents`;
  an A/B names its own, no table row needed: `--knobs "talents=logic-root+logistics-head+..."`,
  `<id>#1` a split's part 1), then whatever opens in the tree's order; a Theorem when Axioms allow.
- **Retires** when nothing has moved (buildings, research, projects, scores, science, Earth
  Tech sent) for `stale_days`; labs and Fund move those most looks, so boredom ends most runs
  (`retire_at` retires sooner, for a read: it lost fleet, 657).

**Special cases** (`generalist/cases.rs`; it names no building, command or research
elsewhere, the Mass Driver's id aside (hh-core's `shipments::MASS_DRIVER`), held so by
`roles.rs`'s `the_sim_players_name_no_content`; `hh-sim
agents` prints the table, each row with its why; `Pick` and `TrackFirst` rows steer Earth Tech). Rows copied from the expert
are behaviors, never its counts or days, and frozen: nothing regenerated per rules revision
(the players as a pair, [rulings/sim-players.md](rulings/sim-players.md)).

**What it buys of Earth Tech's buildings:** Meditation Gardens while it dreams (Society's
second row: the `TrackFirst` rows take Society only to its first), Mass Driver segments, Regolith Electrolysis, Vaults; the Fusion Plant and Cryo Data Center
when granted at a timeline's start (`hh-sim late-row`); Proving Grounds (above). AEGIS is
funded once open (a `Project` row), Artificial Cognition as its quest's objective, and the other projects by
their return ([generalist-projects.md](generalist-projects.md)). The table's rows each won a read
(`experiments/results/297_paged_fixes/` for the first ones).

**Its Act 2 runs.** Late in a run its stocks sit at their caps while it waits on boredom: an
adversary acting only then hits little. `hh-sim timelines --json` gives each run's land
owned (`runs_land`).

**Readouts, not bars** (`hh-sim generalist`): per seed, the run and day of each Act 1 main
quest; per tier, the Telescope by run 5 (the bar, Matt) on how many seeds. Act 2:
`hh-sim timelines --timelines 3` (each timeline's arrival waves, credits and Earth Tech).
