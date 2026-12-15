# The generalist (`agents/generalist.rs`)

The default sim player (Matt, 2026-12-03; 221; [rulings/sim-players.md](rulings/sim-players.md)),
split from [agents.md](agents.md) in 272: casual, medium and skilled are it at other looks, strong is skilled with
`agents::STRONG_KNOBS` (354), and the live autoplayer plays it (strong by default) in wasm (`live::spec`; its `acts=9` changes nothing for it).
Heuristic: nothing searched or stored. Its **objective** is the main quest's next step read
from the quest's condition (a building, a cargo, trade credits, a rank, a project). In Act 2,
while the quest asks for nothing it can work on (2.4 Earth's Armada's fleet share, 2.5's wave),
a run plays for rank `ACT2_RANK` (3 since 327) on its committed axis instead (below). At each look:

- **Builds**, the first that applies (the full order: the module doc of
  `generalist.rs`): the quest's building, or a science maker while that building waits on
  research (272: 2.1's Proving Grounds behind its Charter, which becomes the focus research);
  energy storage while the Mass Driver's pulse is past the energy cap (272: Batteries); the
  bottleneck's cheapest maker (a resource consumed faster than made, the worst first: starve
  nothing; not one cheaper bought, below; of its makers, the cheapest per unit made, its
  upkeep over `UPKEEP_DAYS` counted, 277); once its boredom tool command is open, a maker of
  each input it lacks (Dream's He-3); a building that raises boredom's cap once boredom is
  at `cap_at`% of it (20, 365); the objective's line (a pad and its good's maker for a cargo; for a rank,
  processors and labs while its Fund research is locked; for a project, a second processor);
  the export line (Act 1: not under a rank or a project aim; Act 2: under every aim since
  310, commands' credits fading with a run's sales, so runs that sold compute and never
  shipped starved; `shipper`, on since 335: in Act 2 right after the bottleneck's maker, once
  the pad's materials are made); in Act 2 the table's `Build` counts up to `pg_run` (332; 335: 8 Proving
  Grounds every run, a project too); pads and makers that keep goods moving; the table's `Build`
  counts (297: up to 12; none under a project); then *a bit of everything* (a Meditation Garden is useful while it dreams,
  its day its relief on each Dream a day at the boredom price, 277), the useful building of fastest payback (under a
  rank, only within `payback` days; none under a project, nor the boredom-cap building). Each
  target is resolved to what it needs first (energy; storage that can itself be bought, so a
  Storage Depot priced past the regolith cap gives way to the Lava-Tube Vault, 272; a maker
  over buying an input not made past what is eaten).
- **Processors:** the granting building cheapest per processor granted, valued at the credit
  command's credits a step a processor (272: the Superconductive Data Center's 3).
- **The Mass Driver** (272): a segment's day is its cargo a day of the good it would carry at
  the pads' price, so segments compete on payback once a good is made. It carries the good the
  owned buildings make most of in credits (re-pointed when its good stops being made); its
  draw and its pulse spread over a load count as use (starve nothing buys the good's makers
  and energy).
- **Prices** (317): a pad good's price is what the engine pays for a unit launched now
  (`shipments::pay`), read at every look. A credit command's step stays at its content
  credits (pricing or ranking it at the engine's faded figure read worse: 317's write-up).
- **Buy or make** (272): an input whose cheapest maker's next copy is worth more than
  `BUY_DAYS` of buying what it makes (the buy's credits plus a step of the credit command) is
  bought, not made: the main program buys its shortfall over the next days (the Ice
  Extractor's ×1.6).
- **Research:** cheap research first, then the objective's (a rank's Fund research, then
  its axis's tool's; the quest building's), then the table's, then the cheapest; in Act 2 the
  Proving Grounds Charter first once a lab is owned (`charter`, on by default since 272).
  Only research whose prerequisite is done this run counts (272: a row an earlier run
  revealed waited for good and held the funnel shut). Never Programming or Grid Recalibration (`NEVER_BUY`,
  289: it buys power plants by price and would pay the surcharge on each). While a rank is funded, no science is bought for research (idle credits still buy science
  for Earth Tech while the funnel is open; with `idle_ships`, on since 332, not while a
  ship class is open).
- **Earth Tech** (272): each "Pick one" takes the table's part (289: Credits +5% at
  Electrochemistry, so no Fuel Cells; the Meditation Garden at its row), at the look it waits
  (365's live read: seed 5, 3 timelines, each Ideology); the tracks ticked are the
  first of the table's rows not yet reached (else the open passive track whose next row is
  nearest), but from timeline `industry` on Industry alone, the table's rows aside (330:
  shipyard output's track; 2 by default; past its capstone the first rule again, `fallback`,
  on since 332: Aerospace; points a ticked track gets past its capstone buy nothing), or from timeline
  `ships` on Industry and Aerospace (278; 0 by default); plus Fringe until its first row, Fringe
  Dividends (only what is sent grows it; 297: ticked always, it lost a timeline or two to
  the win). The funnel sends all science income to
  Earth while no research waits (the labs reach it in `RESEARCH_REACH_DAYS`, the program would
  buy its science, or it is the objective's; and it fits the science cap; from timeline 2 not
  past run day `funnel_day`, 600 since 332) and no project objective owes science, and from
  timeline 2 none while the run's Proving Grounds Charter shows undone (`charter_wait`, 335); then
  credits past twice the target's and a reserve buy science, which goes to Earth too.
  `telescope` (326; `telescope=6`; off since 366, its credits worth more as ships): Act 2 weighs the
  Telescope's rebuild as a ship (`view::rebuild_strength`: the warships its Alert adds by the
  arrival, plus its science as credits) and funds it in the ship's place while that worth a
  credit is at least the best class's (325's other timings each lost fleet:
  [325's write-up](../experiments/results/325_telescope_alert/README.md)).
- **Plays the speculators' counters** (310; Act 2, Promote lines in Act 1 too once Trade
  Promotion is had; knobs `engines` and `promote`, each 1
  by default, 0 for 310's arms): once a market's pool has shown and a good ships, their
  research first (the `focus`: Market Awareness, Trade Promotion, Speculator Analysis, bought
  again each run); an Arbitrage Engine, under any aim, while it pays back within `payback`
  days: the run's launch credits a day per good shipped × the demand `engine_days` (300) of
  its drain would give back on that good's pool, over the good's demand, less its upkeep's
  energy; a Promote line per good shipped in the main program, after the launch.
- **Appeases ATLAS** (307): once his rate can be set, it pays `appease`% of his ask (a knob,
  0 to 400; by default enough for the most calm, `atlas_calm_max / atlas_calm_per_ask` of the
  ask at the shipped numbers): at each look it sets his rate to that share of his ask then
  (100: the engine's follow-the-ask setting), and between looks the rate stays put. With no ask (a run's land below his wake share) it leaves the rate following the ask:
  a rate fixed at 0 between its looks would pay nothing as land grew.
- **Idles a glutted maker** (249): one eating a material into goods all at their cap, with
  no pad or Mass Driver room and no building eating them; it eats nothing in the
  starve-nothing count.
- **Programs** (plain lines rewritten at each look: it never writes an `if` line nor loads a
  loadout; those are the hands-off player's): loads for the goods on hand, a launch; buys of what the target is short
  (a waiting pad's fuel first, 249; with `shipper` in Act 2 a launch's fuel whenever a pad
  holds cargo; science last); the best credit command, then the table's
  Introspect. **`energy_hold`** (335, on): in Act 2, while the target costs more energy than
  is on hand (within the cap), the lines that eat energy pause (loads, Promote, Introspect,
  Fund, buys but the fuel's and the target's own, an energy-eating credit command; the
  boredom tool's seat runs on), so its energy gathers. For a rank, Fund takes `fund_share` percent of the processors, paused while it
  saves for a processor. The axis's tool command (Dream, Theorize; 245) runs from `tool_at`%
  of boredom's cap on a seat past main's and Fund's.
- **Boredom has a price in Act 2** (277): a point is worth the run's credits a day so far
  over the day's boredom (growth plus what commands added a day this run), since it brings
  the forced retirement and its years-long gap nearer. The credit command is the one whose
  step is worth most after its boredom at that price, and none whose step is worth nothing
  (Sell Cloud Compute gives way to Run Simulations, or to no sale). An axis whose tool is
  not a command (the Nationalist's Dome) runs Dream as its tool while a Dream's relief at that
  price, less its costs, is worth more than an earner's step, on enough seats to meet the
  day's growth. Act 1 is a tutorial and not a balance target: no price there.
- **Act 2's rank** (272): with a free objective in Act 2, a run plays as for a rank until its
  committed axis reaches `ACT2_RANK` (5 from 272, 3 since 327). A Nationalist rank adds to
  the alert level a day ([rules/scouts.md](rules/scouts.md)); any axis's rank adds Earth
  Tech control. `act2_rank=N` (326) sets it (at 327's prices and Alert, 3 beat 5 by 1.3-1.8
  timelines and 0 by about 2: 327's and 330's write-ups).
- **Projects:** the table's project while open (Fund waits) takes the excess, its credits
  ahead of every building's (`table_hold=1`, 354, strong's: past the target's price, as any
  project; without it Act 2's first run, one processor, builds next to nothing while it funds); else the objective's, past
  what its target needs. A look holds
  the target building's price and sets project rates from what is past it; in the day the
  programs' buys and commands spend first and the projects drain from what they leave
  ([rules/README.md](rules/README.md), *The day*). A later timeline's first run is a fresh
  base that earns little early on, so a project funded from it takes runs (325). **Its axis's
  rank-5 project** (291: the Lunar Power Exchange, the AI Consciousness Act, the Universal
  Research Archive), in Act 2 once open and while the table's project is not, is funded the
  same way beside the objective's, from
  what that one doesn't still need, when it pays: the rest of its cost at buy prices (a
  quarter of that for a resource it makes) over its rewards' worth a day (`reward_gain`:
  energy the cap throws away × the sale price; Insight a day × 0.25 at 20 credits, less
  Introspect's circuits, plus its boredom relief at the boredom price; the science of the
  run's research over the run's days, at least 600) within 15 `payback`s (a timeline
  project outlasts a building about 15 times), and on once paid into, whatever it pays that day.
  Its credits come at no less than `fund_share` of the credits earned a day: from leftovers
  alone growth took them all (seed 4133's Exchange: never past 440 of 2,000 in a timeline).
  **Ships** (299): a ship class is funded the same way, and late in an Act 2 run the
  building pick gives way to it (`ship_day`), later still it takes its most a day (`rush_day`,
  366), and a pad's fuel is always bought (`fuel_line`): [generalist-ships.md](generalist-ships.md).
  Excess funding stays on (the default): what its caps would cut funds open projects.
  Off by default, from 358's re-tune: `proj_payback=N` (Act 2: under a project, buildings paying
  back within N days) and `scope_first=1` (with `telescope=6`: the rebuild after the table's project); arms 365 read
  and dropped: [its write-up](../experiments/results/365_sim_player_pass/README.md).
- **Cortex:** points along the table's path; a Theorem when Axioms allow.
- **Retires** when nothing has moved (buildings, research, projects, scores, science, Earth
  Tech sent) for `stale_days`; labs and Fund move those most looks, so boredom ends most runs.

**Special cases** (`generalist/cases.rs`; it names no building, command or research
elsewhere, the Mass Driver's id aside, which is hh-core's `shipments::MASS_DRIVER`; `roles.rs`'s
`the_sim_players_name_no_content` holds it to that; `hh-sim
agents` prints the table, each row with its why; a `Never` row is not bought even as a maker
(none left: 277 made 248's Fuel Cells a `Skip`, bought only as energy's maker); `Pick` and `TrackFirst` rows steer Earth Tech, 272). Rows copied from
the expert (222) are behaviors, never its counts or days, and frozen: nothing regenerated per
rules revision (the players as a pair, [rulings/sim-players.md](rulings/sim-players.md)).

**What it buys of Earth Tech's buildings** (277's read): Meditation Gardens while it dreams,
Mass Driver segments, Regolith Electrolysis, Vaults; the Fusion Plant and Superconductive Data
Center when granted at a timeline's start (`hh-sim late-row`); Proving Grounds (above). AEGIS is funded once open (a `Project` row); Earth Tech's other projects
are not; Artificial Cognition is, as quest 2.2's objective. 297's rows (Cortex's first three
points, Industry then Aerospace ticked (timeline 1 only since 330), Fringe to its first row) each won on seeds 1-6
(`experiments/results/297_paged_fixes/`). Introspect takes a third of the earning steps (326).

**Its Act 2 runs** (307's reads, before 358's 8-year gap). Late in a run its stocks sit at their
caps while it waits on boredom, so an adversary acting only late in a run hits little; one
whose effects carry into the next run bites. `hh-sim timelines --json` gives each run's land
owned (`runs_land`; 307's write-up reads it).

**Readouts, not bars** (`hh-sim generalist`): per seed, the run and day of each Act 1 main
quest; per tier, the Telescope by run 5 (the bar, Matt) on how many seeds. Act 2:
`hh-sim timelines --timelines 3` (each timeline's arrival waves, credits and Earth Tech).
