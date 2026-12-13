# Research (module `research`, variant `arc1`)

Research items are one-time upgrades bought with science between days. Each is hidden
until a visibility condition holds, is lost at retirement (bought again each run), and
either unlocks commands or buildings (through their own `requires`) or changes a number
elsewhere. Buying is a player action; research has no step of its own in
[the day](README.md#the-day), and its effects are read where they apply.

## Rules

**Visibility.** An item with a `career_flag` effect is never shown once its flag is set.
Otherwise an item is shown, and so buyable, if its `reveal_when` holds now (its group's trigger
this run, binding even for an item bought before, so every run's research unfolds in run 1's
order) and it was bought in any run of the timeline (`career.researched`; a timeline's end
empties it, [timeline.md](timeline.md)) and each `research_purchased` or `earth_tech` in its
`visible_when` holds now (350), or its `visible_when` holds now. Both take the same conditions:

| Condition | Holds when |
|---|---|
| `always` | always |
| `never` | never: a row kept in the engine, not placed in the game yet |
| `event_completed` | that event fired this run ([events.md](events.md)) |
| `boredom_above` | boredom is strictly above `threshold` (no content row uses it yet) |
| `research_purchased` | that item was bought this run |
| `building_count` | at least `count` of the building owned this run (bonus buildings included) |
| `panel_open` | the panel `panel` is open this run (an event's `enable_nav_panel`, [events.md](events.md)) |
| `shipments_completed` | career shipments in finished runs plus this run's reach `count` |
| `quest_completed` | the quest is completed (in any run) |
| `quest_active` | the quest is active or completed |
| `flag` | the flag holds (`career::flag_set`: a career flag, a live project or held Earth Tech `flag`) |
| `earth_tech` | this timeline holds the Earth Tech row or picked part `tech` (271) |
| `all_of` | every condition in `all` holds |
| `any_of` | some condition in `any` holds |

Visibility is checked only at purchase: an item that was shown and stops being so (boredom
falls back) can't be bought until it holds again.

**Price** in science: `cost` (ideology ranks don't touch it; science is research's only cost). It is × the Cortex's `research_cost_mult`, and × `research_repeat_cost_mult` for an
item bought in an ended timeline ([cortex.md](cortex.md), *Effects*). Only the science price is discounted. If the item was bought
in an earlier run, each live `research_discount` project reward whose
`category` is null or the item's multiplies the price by its `mult`, in content order
([projects.md](projects.md)): the Blueprint Archive's 0.8 (Blueprints only; the only one
since 283, when the Universal Research Archive's 0.75 became `keep_research`: every run
starts owning the timeline's research). Each product is floored once (the [rounding rule](numbers.md#rounding)).

**Buying** checks, in order: the `research` panel is enabled this run (quest 1.1 First Light's completion opens
it, [events.md](events.md); the nav's Research tile shows with it); not already bought this
run; visible; its `requires` item
bought this run (if it names one); science at least the price. Then science falls by the
price, the item is added to the run's research and the career's `researched`, the run's
research count rises by one (folded into the career's lifetime total at retirement), and
the career log records it. A new run starts with no research, but for items a live
`starting_research` project reward names (the Blueprint Archive: both Blueprints), which
count as bought from day 0 of every run while the project counts as completed ([projects.md](projects.md)).

**Effects** (`effect` on the row), each live while the item is bought this run:

- `boredom_rate_multiplier`: multiplies boredom growth ([boredom.md](boredom.md)).
- `command_cost_override`: replaces one resource cost of one command, before the
  command's scale modifier ([commands.md](commands.md)).
- `overclock_cap`: the overclock cap becomes the larger of the base cap and `value`
  ([commands.md](commands.md)).
- `load_per_execution`: replaces the config's units per Load, before
  `cargo_capacity_mult` ([shipments.md](shipments.md)).
- `reveal_demand` (Market Awareness): the view shows each good's exact demand instead of
  a tier (display only, [demand.md](demand.md)).
- `reveal_forecast` (Threat Forecasting, *Market Analysis*, a run's research like the
  group's others; 306): each met adversary's next action and its target show beside its
  countdown (ATLAS's rolled action and Lunar fracking's building; for speculators, the good
  leading the burst draw so far), and programs' forecast readings answer
  ([attention.md](attention.md), [programs-readings.md](programs-readings.md)).
- `modifier` (`key`, `value`): multiplies the modifier `key` by `value`, one more source in
  the shared modifier framework ([README.md](README.md), *Modifiers*). Regolith Processing
  (100 science, category *Extraction*, visible once this run's Research Lab is built): `excavator_output_mult`
  1.5, so Regolith Excavators make 50% more ([economy.md](economy.md)). Precision Lithography
  (250 science, *Extraction*, visible once `swarm_revealed` is set, so from Act 2, once this
  run's Research Lab is built; 289): `fabricator_output_mult` 1.5, so Fabricators make 50% more
  (0.75 circuits a day each; one buff a building: [../rulings/buildings.md](../rulings/buildings.md)).
- `building_cost_add` (`buildings`, `resource`, `value`): each new copy of each named building
  costs `value` more of the resource, flat ([buildings.md](buildings.md), *Price*).
- `building_growth_cut` (`amount`, `except`): Modular Construction (1000 science, *Blueprints*,
  visible once `swarm_revealed` is set, so never in Act 1; 350, Earth Tech's Industry row 2 before):
  `amount` off every reached building's price step, never below the floor
  ([buildings.md](buildings.md), *Price growth*).
- `all` (`effects`): several effects at once, each as on its own; never nested, never a
  `career_flag` (a flag is read only as a row's whole effect). Grid
  Recalibration (800 science, *Extraction*, shown while Earth Tech's Industry row 5 is held;
  289): `power_plant_output_mult` 1.15, so every Solar Panel, Fuel Cell Array and Fusion
  Plant makes 15% more energy, and a `building_cost_add` of 2,000 credits on each new one.
- `building_output_add` (`building`, `resource`, `value`): each copy of the building makes
  `value` more of the resource, added to its `produces` before the output factor
  ([economy.md](economy.md)). Panel Efficiency (placeholder, *Extraction*, shown as Regolith
  Processing is): each Solar Panel makes 1 more energy.
- `career_flag` (`flag`): buying it sets the career flag `flag`, which retirements and a
  timeline's end keep (research lasts a run or forever, never a timeline: Matt, Dec 4;
  message 8082); while the flag holds the item never shows. Programming (200 science, visible once quest 1.6
  Friends in High Places starts, from then on, category *Programs*) sets
  `programming`. The `programming` flag shows
  the Programs nav tile (`nav.json`, a `flag` condition) and with it the Programs view (the
  text and block editors, the all-instructions panel); no rule reads it, and the right
  column's program, Add to Program and loadouts are open without it (an older save's migration:
  [architecture.md](../architecture.md#records-and-saves)).
  Accelerated Scheduling (2,000 science, Matt: about 2,000; category *Self-Maintenance*,
  visible once `swarm_revealed` is set, so from Act 2) sets `fast_speeds`, a career flag a
  timeline's end keeps: the view's `fast_speeds` opens the 50x and 200x game speeds in the UI
  (display only; no rule reads it; the web Cheats menu's toggle, on by default, offers them too).
  Process Telemetry (300 science, visible once quest 2.2 Artificial Cognition is completed,
  289; category *Program Analysis*; "Programs can read additional gauges.", none listed, as
  gauges get added over time) sets `program_readings`: programs' researched readings and `research cheapest` open for
  good ([programs-readings.md](programs-readings.md); 278, Matt: program unlocks last a
  lifetime). Electrochemistry is
  an Industry Earth Tech row since 248 ([earth_tech.md](earth_tech.md)). The UI marks every
  career-flag item with the gold ∞ Kept chip.

A purchase of research (as of a building or land) sets the run's `last_purchase`.

Items with no effect unlock things: a command or building whose `requires` is
`{"type": "research", ...}` is available only while that item is bought this run, and a
project or quest can name it ([projects.md](projects.md), [events.md](events.md)).
Speculator Analysis (310) multiplies `promote_weakening_mult` by 0.5: the speculators here
weaken Promote half as much ([demand.md](demand.md)); it also opens Speculator Dossier
([projects.md](projects.md)).

## Actions

- **`research`** `{"type": "research", "research": <id>}`: buys an item. Refused for an
  unknown id, before the `research` panel is enabled, for an item already bought this run, one not visible, one whose `requires` isn't
  bought this run, a cost over its resource's cap (even if the stock covers it, 267; economy.md,
  *Over-cap stock*), or too little science.
- **`set_auto_research`** `{"type": "set_auto_research", "research": <id>, "on": <bool>}`
  (282): flags an item to be bought on its own each day it can be, every run, once
  achievements row 3 pays auto-research ([achievements.md](achievements.md), *Rewards*).

## Params

<!-- params:research -->
The `arc1` variant has no params (`"params": {}`).
<!-- /params -->

Every number is on the content rows: costs, visibility thresholds and effect values are in
`content/research.json`.

## Content

`content/research.json`: 30 rows (five opened by Earth Tech rows, 271: a `visible_when`
`earth_tech {tech}`, shown while the row is held; one with a `modifiers` effect, several
keys at once: [earth_tech_rows.md](earth_tech_rows.md)), each with `cost`, optional `requires`, optional `effect`,
`visible_when`, `reveal_when`, a `category` and a placeholder `description`. A group (a
category) is revealed by its rows' `reveal_when`, a trigger of this run (the same on each row,
but for Recreation Dome Blueprints and Grid Recalibration, revealed always, so shown with its Earth Tech row before a Lab):

| Group | Revealed |
|---|---|
| Blueprints, Political Influence, Programs, Overclock Algorithms, Program Analysis | always (their `visible_when` gates them) |
| Self-Maintenance, Extraction, and Recreation Dome Blueprints | once a Research Lab is built this run (the silent one-off `research_lab_built` fired) |
| Market Analysis | once speculators are present this run (the one-off `speculators_arrive` fired); Threat Forecasting alone also once ATLAS is met (`atlas_arrives` fired this run) |

The *Blueprints* category comes first: Basic Blueprints (10 science, always visible; no quest asks for it) unlocks the Regolith
Excavator, Smelter, Launch Pad and Storage Depot, Advanced Blueprints (20, visible once
quest 1.3 First Shipment is completed) the Battery, Refinery, Fabricator and Research Lab, and
Recreation Dome Blueprints (300, placeholder, visible from the first retirement, Act 1's end, once its run's
Research Lab is built) the Recreation Dome, through those buildings' `requires`
([economy.md](economy.md)). Within a revealed group, items open by their `visible_when`
([events.md](events.md)):

| When | Shows |
|---|---|
| Its group revealed | Regolith Processing, Panel Efficiency, Liquid Cooling (200 science, *Self-Maintenance*; no effect of its own: Run Simulations `requires` it, [commands.md](commands.md)), Market Awareness, Threat Forecasting |
| First retirement (flag `retired`; Act 1's end, so from Act 2's first run, 288) | Daydreaming (Dream Protocols) and Thought Experiments (300 science, *Self-Maintenance*: Theorize, [commands.md](commands.md)); Stress Tolerance and Efficient Dreaming once it is bought |
| Quest 2.2 Artificial Cognition completed | Process Telemetry (above) |
| Market Awareness bought | Speculator Analysis and Trade Promotion; Shipping Efficiency at 10 shipments |
| Quest 1.6 Friends in High Places starts | Geopolitical Intelligence, Programming |
| 1.7 Deep Space Telescope completes | Novelty Simulation (draft, [timeline.md](timeline.md)) |
| Earth Tech's Overclocking held (Industry row 2, 350; it opens the overclock commands) | Overclock Boost |
| Flag `swarm_revealed` (Act 2) | Modular Construction (above); Accelerated Scheduling (above); Precision Lithography (above, once its group is revealed); Proving Grounds Charter (250, *Blueprints*, no effect: the Proving Grounds' `requires`, [earth_tech.md](earth_tech.md)) |

Propellant Synthesis shows with the propellant discovery event (its shipment count: `content/events.json`), once its group is. Act 2's side quest 2.a
Full Cluster's `research_count` counts the items bought this run (Archive-granted Blueprints
included); Market Awareness only reveals demand, and Speculator Analysis halves how much
speculators weaken Promote and opens Speculator Dossier ([demand.md](demand.md)). The `research` panel
id is fixed in code (`research::RESEARCH_PANEL`). Unlocks live on the unlocked rows'
`requires` (`content/commands.json`, `content/buildings.json`), not here.

## Port notes

- Conflict: Overclock cap. The Godot command text said "+200%" (rewritten to the engine's caps); Overclock Boost's data says the
  cap goes from 150% to 200%. The engine has a base cap of 1.5 in config
  (`programs.overclock_base_cap`) and Overclock Boost's `overclock_cap` 2.
- Changed: Geopolitical Intelligence shows once quest 1.6 Friends in High Places starts (the handoffs had
  QAutomate, the data QMarket, a quest no longer in the line).
- Conflict: the data's research `unlocks_commands` lists duplicate each command's own
  `requires`. Dropped: the command's `requires` is the one home.
- Conflict: Shipping Efficiency's 7 replaces the per-Load amount, whose base 5 appears in
  both a command effect and `game_config`; the base lives once, in
  `shipments.load_per_execution`.
