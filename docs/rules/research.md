# Research (module `research`, variant `arc1`)

Research items are one-time upgrades bought with science between days. Each is hidden
until a visibility condition holds, is lost at retirement (bought again each run, but for
the project rewards under *Buying* and the `career_flag` items, kept for good), and
either unlocks commands or buildings (through their own `requires`) or changes a number
elsewhere. Buying is a player action; research has no step of its own in
[the day](day.md), and its effects are read where they apply.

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
| `never` | never: a row kept in the engine, not placed in the game yet (an earlier run's purchase doesn't show it either, 409) |
| `event_completed` | that event fired this run ([events.md](events.md)) |
| `event_seen` | the career has seen that event, this run or an earlier one (401) |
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

**Price** in science (research's only cost): `cost` × the Cortex's `research_cost_mult`, and × `research_repeat_cost_mult` for an
item bought in an ended timeline ([cortex.md](cortex.md), *Effects*); an item tagged to an
`ideology` axis is ÷ that axis's modifier, rounded to whole units (361: the Abstract Theorems, Rationalist). If the item was bought
in an earlier run, each live `research_discount` project reward whose
`category` is null or the item's multiplies the price by its `mult`, in content order
([projects-rewards.md](projects-rewards.md); the Blueprint Archive's, Blueprints only); if it was bought in
any run of the career (this timeline's or an ended one's, `saga.researched_before`), each
live `career_research_discount` (386: the Universal Research Archive's) multiplies it by its
`mult` too. Each product is floored once (the [rounding rule](numbers.md#rounding)). The
Research card shows the price before these discounts struck through, its cut on hover.

**Buying** checks, in order: the `research` panel is enabled this run (quest 1.1 First Light's completion opens
it, [events.md](events.md); the nav's Research tile shows with it); not already bought this
run; visible; its `requires` item
bought this run, or, one kept for good (`career_flag`), in any run (452), if it names one; science at least the price. Then science falls by the
price, the item is added to the run's research and the career's `researched`, the run's
research count rises by one (folded into the career's lifetime total at retirement), and
the career log records it. A new run starts with no research, but for items a live
`starting_research` project reward names (the Blueprint Archive: both Blueprints and Propellant Synthesis), which
count as bought from day 0 of every run while the project counts as completed ([projects-rewards.md](projects-rewards.md)).
While a live `keep_research` reward holds (283: the Universal Research Archive), a run also starts
owning every item the career bought this timeline (`career.researched`).

**Effects** (`effect` on the row), each live while the item is bought this run:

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
  (*Extraction*, visible once this run's Research Lab is built): `excavator_output_mult`
  ([economy.md](economy.md)). Precision Lithography (*Extraction*, visible once
  `swarm_revealed` is set, so from Act 2, once this run's Research Lab is built; 289):
  `fabricator_output_mult` (one buff a building: [../rulings/buildings.md](../rulings/buildings.md)).
- `building_cost_add` (`buildings`, `resource`, `value`): each new copy of each named building
  costs `value` more of the resource, flat ([buildings.md](buildings.md), *Price*).
- `building_growth_cut` (`amount`, `except`): Modular Construction (*Blueprints*,
  `visible_when: never` since 409, kept for an Act 3 gate not designed yet; 350, Earth Tech's
  Industry row 2 before):
  `amount` off every reached building's price step, never below the floor
  ([buildings.md](buildings.md), *Price growth*).
- `all` (`effects`): several effects at once, each as on its own; never nested, never a
  `career_flag` (a flag is read only as a row's whole effect). Grid
  Recalibration (*Extraction*, shown while Earth Tech's Industry row 5 is held; 289):
  `power_plant_output_mult` (Solar Panels, Fuel Cell Arrays and Fusion Plants) and a
  credits `building_cost_add` on each new one.
- `building_output_add` (`building`, `resource`, `value`): each copy of the building makes
  `value` more of the resource, added to its `produces` before the output factor
  ([economy.md](economy.md)). Panel Efficiency (placeholder, *Extraction*, shown as Regolith
  Processing is): Solar Panels' energy.
- `building_scale` (`building`, `value`): each copy of the building makes and burns `value`
  times as much, its `produces` (after the adds) and its `upkeep`, before every factor
  ([economy.md](economy.md)). Rich Fuel Mix (386, placeholder name and price, *Extraction*,
  shown while Earth Tech's Fuel Cell Array part is held): Fuel Cell Arrays ×1.5.
- `career_flag` (`flag`): buying it sets the career flag `flag`, which retirements and a
  timeline's end keep (research lasts a run or forever, never a timeline: Matt, Dec 4;
  message 8082); while the flag holds the item never shows. Programming (visible once quest 1.6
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
  Two more open the program language ([programs.md](programs.md), *Unlock*; 452, Matt: three
  researches, each bought once), category *Programs*: **Conditional Logic** (visible once
  `programming` is set, `requires` Programming) sets `logic_if`; **Metaprogramming** (visible
  once `swarm_revealed` and `logic_if` are set, `requires` Conditional Logic) sets `metaprogramming`. A save
  from before them gets the flag of what it had opened (`research::grant_past_projects`): the
  Conditional Logic project the first; Bootstrap, or the Fringe Institute's variables, both. Electrochemistry is
  an Industry Earth Tech row since 248 ([earth_tech.md](earth_tech.md)). The UI marks every
  career-flag item with the gold ∞ Kept chip.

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

`content/research.json`: its groups, when each is revealed and when each row shows: [research-rows.md](research-rows.md).

## Port notes

- Godot's overclock cap text and data disagreed: the base cap is config
  (`programs.overclock_base_cap`), Overclock Boost's `overclock_cap` raises it. Its research
  `unlocks_commands` lists were dropped (a command's `requires` is the one home), and
  Shipping Efficiency's per-Load base lives once, in `shipments.load_per_execution`.
