# The generalist (`agents/generalist.rs`)

The default sim player ([rulings/sim-players.md](rulings/sim-players.md)); the other players:
[agents.md](agents.md). Casual, medium and skilled are it at other looks, strong is skilled,
and the live autoplayer plays it (strong by default) in wasm (`live::spec`). **Every knob named
here is defined in one line in [rulings/sim-knobs.md](rulings/sim-knobs.md)**; this page is
how the player behaves. Its ships and pad fuel: [generalist-ships.md](generalist-ships.md).
Heuristic: nothing searched or stored. Its **objective** is the main quest's next step read
from the quest's condition (a building, a cargo, trade credits, a rank, a project). In Act 2,
while the quest asks for nothing it can work on (2.4 Earth's Armada's fleet share, 2.5's wave),
a run plays for rank `ACT2_RANK` on its committed axis instead (below). A look reads one view
of the game, built again only after a purchase, launch, pick, Cortex point or retirement
(`one_view`), so its other choices read the game as the look found it (the check a change
to the player's speed or view takes: [rulings/sim.md](rulings/sim.md), *View*). At each look:

- **Builds**, the first that applies (the full order: the module doc of
  `generalist.rs`): the quest's building, or a science maker while that building waits on
  research (2.1's Proving Grounds behind its Charter, which becomes the focus research);
  energy storage while the Mass Driver's pulse is past the energy cap (Batteries); the
  bottleneck's cheapest maker (a resource consumed faster than made, the worst first: starve
  nothing; not one cheaper bought, below; of its makers, the cheapest per unit made, its
  upkeep over `UPKEEP_DAYS` counted); once its boredom tool command is open, a maker of
  each input it lacks (Dream's He-3); a building that raises boredom's cap once boredom is
  at `cap_at`% of it; the objective's line (a pad and its good's maker for a cargo; for a rank,
  processors and labs while its Fund research is locked; for a project, a second processor);
  the export line (Act 1: not under a rank or a project aim; Act 2: under every aim, as
  commands' credits fade with a run's sales; with `shipper`, in Act 2 right after the
  bottleneck's maker, once the pad's materials are made); in Act 2 the table's `Build` counts
  up to `pg_run` Proving Grounds every run, a project too; pads and makers that keep goods
  moving (another pad for a good at its cap with no pad loading it, not while a full pad on
  it waits on a launch's energy or fuel, 406); the table's `Build` counts (none under a project); then *a bit of everything* (a
  Meditation Garden is useful while it dreams, its day its relief on each Dream a day at the
  boredom price), the useful building of fastest payback (under a rank, only within `payback`
  days; none under a project, nor the boredom-cap building). Each target is resolved to what
  it needs first (energy; storage that can itself be bought, so a Storage Depot priced past
  the regolith cap gives way to the Lava-Tube Vault, and a building priced past a cap no
  buyable store lifts is no target; a maker over buying an input not made past what is
  eaten; for a material whose owned makers starve, the missing input's maker).
- **Processors:** the granting building cheapest per processor granted, valued at the credit
  command's credits a step a processor.
- **The Mass Driver:** a segment's day is its cargo a day of the good it would carry at
  the pads' price, so segments compete on payback once a good is made. It carries the good the
  owned buildings make most of in credits (re-pointed when its good stops being made); its
  draw and its pulse spread over a load count as use (starve nothing buys the good's makers
  and energy).
- **Prices:** a pad good's price is what the engine pays for a unit launched now
  (`shipments::pay`), read at every look. A credit command's step stays at its content
  credits (the engine's faded figure read worse: 317's write-up).
- **Buy or make:** an input whose cheapest maker's next copy is worth more than
  `BUY_DAYS` of buying what it makes (the buy's credits plus a step of the credit command) is
  bought, not made: the main program buys its shortfall over the next days (the Ice
  Extractor's ×1.6).
- **Research:** cheap research first, then the objective's (a rank's Fund research, then
  its axis's tool's; the quest building's), then the table's, then the cheapest; in Act 2 the
  Proving Grounds Charter first once a lab is owned (`charter`). Only research whose
  prerequisite is done this run counts. Never Programming or Grid Recalibration (`NEVER_BUY`: it buys power
  plants by price and would pay the surcharge on each). While a rank is funded, no science is
  bought for research (idle credits still buy science for Earth Tech while the funnel is
  open; with `idle_ships`, not while a ship class is open).
- **Earth Tech:** each "Pick one" takes the table's part (Credits +5% at Electrochemistry,
  so no Fuel Cells; the Meditation Garden at its row), at the look it waits; the tracks
  ticked are the first of the table's rows not yet reached (else the open passive track whose
  next row is nearest), but from timeline `industry` on Industry alone (shipyard output's
  track), the table's rows aside; past its capstone the first rule again with `fallback`
  (Aerospace; points a ticked track gets past its capstone buy nothing); or from timeline
  `ships` on Industry and Aerospace; plus Fringe until its first row, Fringe Dividends (only
  what is sent grows it). The funnel sends all science income to Earth while no research
  waits (the labs reach it in `RESEARCH_REACH_DAYS`, the program would buy its science, or it
  is the objective's; and it fits the science cap; from timeline 2 not past run day
  `funnel_day`) and no project objective owes science, and from timeline 2 none while the
  run's Proving Grounds Charter shows undone (`charter_wait`); then credits past twice the
  target's and a reserve buy science, which goes to Earth too. With `telescope=6` (off by
  default, its credits worth more as ships), Act 2 weighs the Telescope's rebuild as a ship
  (`view::rebuild_strength`: the warships its Alert adds by the arrival, plus its science as
  credits) and funds it in the ship's place while that worth a credit is at least the best
  class's.
- **Plays the speculators' counters** (Act 2, Promote lines in Act 1 too once Trade
  Promotion is had; `engines`, `promote`): once a market's pool has shown and a good ships,
  their research first (the `focus`: Market Awareness, Trade Promotion, Speculator Analysis,
  bought again each run); an Arbitrage Engine, under any aim, while it pays back within
  `payback` days: the run's launch credits a day per good shipped × the demand `engine_days`
  of its drain would give back on that good's pool, over the good's demand, less its upkeep's
  energy; a Promote line per good shipped in the main program, after the launch.
- **Appeases ATLAS:** once his rate can be set, it pays `appease`% of his ask (0 to 400; by
  default enough for the most calm, `atlas_calm_max / atlas_calm_per_ask` of the ask at the
  shipped numbers): at each look it sets his rate to that share of his ask then (100: the
  engine's match-the-ask setting), and between looks the rate stays put. With no ask (a
  run's land below his wake share) it leaves the rate matching the ask: a rate fixed at 0
  between its looks would pay nothing as land grew.
- **Idles a glutted maker:** one eating a material into goods all at their cap, with
  no pad or Mass Driver room (406: a pad returning within `max_gap` days counts as room)
  and no building eating them; it eats nothing in the
  starve-nothing count. (405) Before Launch Pads opens, while a pad holding its launch (full,
  or the quest's ask) waits on a launch's energy, every maker with energy upkeep idles too.
- **Programs** (plain lines: it never writes an `if` line nor loads a loadout; those are the
  hands-off player's): loads for the goods on hand (the most any pad takes) with a launch on
  each side (406, `launch_first`: the first on the day's energy, before the loads spend it;
  with no loads, one launch); buys of what the target is short
  (a waiting pad's fuel first; with `shipper` in Act 2 a launch's fuel whenever a pad
  holds cargo; science last); the best credit command, then Introspect at the table's
  `Introspect` row's share of the steps (a third). A line runs once per processor on its tab
  a day and its count is days (430), so a count in units (loads, a buy's units) and the
  earner's 10 runs are divided by main's processors, rounded up (science down). While looks come sooner
  than a pass ends, each look edits the lines in place (the pointer stays on its line);
  else it rewrites them when their commands change or the pointer is on the last line. With **`energy_hold`**, in Act 2, while the target costs more energy than
  is on hand (within the cap), the lines that eat energy pause (loads, Promote, Introspect,
  Fund, buys but the fuel's and the target's own, an energy-eating credit command; the
  boredom tool's seat runs on), so its energy gathers; (405) the same pause, any act, before
  Launch Pads opens while a pad's launch waits on its energy. For a rank, Fund takes `fund_share` percent of the processors, paused while it
  saves for a processor. The boredom tool runs from `tool_at`% of boredom's
  cap on seats past main's and Fund's: Theorize for the Rationalist, Dream for the
  Humanist (`dream_tool`: seats for the day's growth, a buyable Meditation Garden instead of
  a Dome). With `theorems` the Abstract Theorems to Class A are Act 2's first focus research.
- **Boredom has a price in Act 2:** a point is worth the run's credits a day so far
  over the day's boredom at the run's end (growth in the phase boredom reaches its cap in, at
  today's modifiers, from the config's phases, 430; plus what commands added a day this run),
  since it brings the forced retirement and its years-long gap nearer. The credit command is
  the one whose step is worth most after its boredom at that price (Idle's 1 credit, no
  boredom, when no sale beats it); `boredom_value` scales that price. With `dream_tool=0` a
  Nationalist runs Dream while a Dream's relief at that price, less its costs, beats an
  earner's step. With `dream_procs`, while the tool runs, it buys processors up to that
  many (ahead of the boredom cap's building), so the tool's seats come on top of main's and
  Fund's. Act 1 is a tutorial and not a balance target: no price there.
- **Act 2's rank:** with a free objective in Act 2, a run plays as for a rank until its
  committed axis reaches `ACT2_RANK` (`act2_rank` overrides it; the reads: 327's and 330's
  write-ups). A Nationalist rank adds to the alert level a day
  ([rules/scouts.md](rules/scouts.md)); any axis's rank adds Earth Tech control. At the
  default rank (3) its axis's rank-5 project never opens; with `act2_rank=5` its payback rule
  funds it every timeline (385); `rank_force=1` (whatever the payback) needs `act2_rank=5` too.
- **Projects:** the table's project while open (Fund waits) takes the excess, its credits
  ahead of every building's (past the target's price, as any project, with `table_hold`;
  with `table_hold=0` Act 2's first run, one processor, builds next to nothing while it
  funds); else the objective's, past what its target needs. In Act 1, while the credits on
  hand cover what it owes, a maker of its material slowest to finish at what is spared of it (past
  100 days: the Telescope's circuits from one Fabricator). A look holds
  the target building's price and sets project rates from what is past it; in the day the
  programs' buys and commands spend first and the projects drain from what they leave
  ([rules/day.md](rules/day.md)). A later timeline's first run is a fresh
  base that earns little early on, so a project funded from it takes runs. In Act 2 **its
  axis's rank-5 project** is funded beside the objective's when it pays, and **a ship class**
  the same way; late in a run the building pick gives way to the ship (`ship_day`), later
  still it takes its most a day (`rush_day`), and a pad's fuel is always bought
  (`fuel_line`): [generalist-ships.md](generalist-ships.md). Excess funding stays on (the
  default): what its caps would cut funds open projects. `proj_payback` and `scope_first`
  are off by default.
- **Cortex:** points along the table's path; a Theorem when Axioms allow.
- **Retires** when nothing has moved (buildings, research, projects, scores, science, Earth
  Tech sent) for `stale_days`; labs and Fund move those most looks, so boredom ends most runs.

**Special cases** (`generalist/cases.rs`; it names no building, command or research
elsewhere, the Mass Driver's id aside (hh-core's `shipments::MASS_DRIVER`), held so by
`roles.rs`'s `the_sim_players_name_no_content`; `hh-sim
agents` prints the table, each row with its why; a `Never` row is not bought even as a maker
(none left); `Pick` and `TrackFirst` rows steer Earth Tech). Rows copied from the expert
are behaviors, never its counts or days, and frozen: nothing regenerated per rules revision
(the players as a pair, [rulings/sim-players.md](rulings/sim-players.md)).

**What it buys of Earth Tech's buildings:** Meditation Gardens while it dreams (Society's
second row: the `TrackFirst` rows take Society only to its first), Mass Driver segments, Regolith Electrolysis, Vaults; the Fusion Plant and Superconductive Data Center
when granted at a timeline's start (`hh-sim late-row`); Proving Grounds (above). AEGIS is
funded once open (a `Project` row); Earth Tech's other projects are not; Artificial
Cognition is, as quest 2.2's objective. The table's rows each won a read
(`experiments/results/297_paged_fixes/` for the first ones).

**Its Act 2 runs.** Late in a run its stocks sit at their caps while it waits on boredom: an
adversary acting only then hits little. `hh-sim timelines --json` gives each run's land
owned (`runs_land`).

**Readouts, not bars** (`hh-sim generalist`): per seed, the run and day of each Act 1 main
quest; per tier, the Telescope by run 5 (the bar, Matt) on how many seeds. Act 2:
`hh-sim timelines --timelines 3` (each timeline's arrival waves, credits and Earth Tech).
