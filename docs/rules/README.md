# Rules

The rules as implemented, rules revision **84** (`RULES_REVISION` in `crates/hh-core/src/lib.rs`).
History: [../rules-history.md](../rules-history.md).

Act 1 is the Godot build's **Arc 1** ported into `hh-core` (revisions 2 and 3; where its
data and prose disagreed the data won: each page's *Port notes*,
[port_notes.md](../../experiments/results/004_rules_revision1/port_notes.md)).

You are an AI running helium-3 mining on the Moon. Buildings extract and process
resources, all competing for energy; programs of commands run on processors; launch pads
ship goods to Earth for credits at a demand that moves; boredom rises until it forces
retirement, and the career keeps what you learned for the next run.

## Modules

Every module plays; each is one page. A config must name all of them. Each page's *Params*
table is generated from `REGISTRY` and the baseline (`hh-sim params --write`; a test fails when stale).

| Module | Variant | Page | What |
|---|---|---|---|
| `boredom` | `phased` | [boredom.md](boredom.md) | Growth by phase of the run's day, the cap, forced retirement. |
| `economy` | `arc1` | [economy.md](economy.md) | Resources, caps, buildings and their daily resolution, land. |
| `demand` | `arc1` | [demand.md](demand.md) | Demand per tradeable good: noise, speculators, rivals, saturation, Promote. |
| `attention` | `entities` | [attention.md](attention.md) | **Draft** Each adversary's pressure and count of entities (speculators, crews): what draws them in and drives them out. |
| `programs` | `arc1` | [programs.md](programs.md), [commands.md](commands.md) | Programs, processors, instructions (`if` blocks, `build`); running commands, overclocks (commands.md). |
| `dream` | `flat` | [dream.md](dream.md) | What Dream does to boredom. |
| `projects` | `drain` | [projects.md](projects.md) | Projects scoped to a timeline or forever (none to a run), funded over time. |
| `shipments` | `arc1` | [shipments.md](shipments.md) | Launch pads, loading, launching, payouts. |
| `research` | `arc1` | [research.md](research.md) | Science-bought upgrades, gated by visibility. |
| `ideology` | `geometric` | [ideology.md](ideology.md) | Three axes, Fund commands, ranks and each axis's modifier. |
| `events` | `arc1` | [events.md](events.md) | The quest chain, side quests and one-off events, with their unlocks. |
| `achievements` | `arc1` | [achievements.md](achievements.md) | Six achievements with permanent rewards. |
| `career` | `arc1` | [career.md](career.md) | Runs, retirement and its gap, what persists, career bonuses. |
| `timeline` | `draft` | [timeline.md](timeline.md) | Act 2's calendar, the arrival, temporal reset, timeline records; **draft** Acts 3 to 5 (vault, super timeline, ending). |
| `cortex` | `placeholder` | [cortex.md](cortex.md) | Insight from Introspect, talent points, the Cortex tree (placeholder effects), setups in loadouts. |
| `earth_tech` | `placeholder` | [earth_tech.md](earth_tech.md) | Act 2's Earth Tech: tracks, the funnel, Proving Grounds, upgrades. |
| `scouts` | `draft` | [scouts.md](scouts.md) | The swarm's scouts before the arrival, its intel, Earth's warships. |
| `arrival` | `waves` | [arrival.md](arrival.md) | The arrival's three waves, repair between them, the fall or the mothership destroyed. |

## The day

One tick is one in-game day. Each tick, in this order (`Rules::tick`, `rules.rs`):

1. Yesterday's flows fold into the breakdown's rolling average and the day's record
   clears (economy; display only).
2. **Boredom** grows by the phase rate, escalated past the last phase (boredom); then the
   debug **cheat building**, if
   bought, makes and relieves (*Cheats*).
3. **Overclocks** past their last day expire (programs).
4. **Adversaries**: each pressure decays and one entity may arrive or drift away
   (attention), then **demand** decays its forces and is set for the day (demand).
5. **Upkeep-free buildings** (Solar Panels) produce (economy).
6. **Programs** run, paid first: each processor one step (programs, with shipments,
   demand, ideology and dream for their commands' effects, economy for `build`).
7. **Buildings that take upkeep** resolve on what is left: full passes, then partial
   production (economy).
8. **Projects** drain their funding (projects).
9. **Pads** cool down (shipments).
10. **Speculator bursts and rival dumps** when due, landing only while their adversary is
    present (demand).
11. The day's **rate** per resource is kept for the Resources panel's per-day number (programs),
    then the **clamp**: every resource cut to its cap (overflow counted) and lifted to zero
    (economy).
12. **Quests, side quests and events** check their conditions (events).
13. **Achievements** check the day's flows and stockpiles (achievements).
14. **Ideology** bests are recorded in the career (ideology); a queued **Cortex** addition
    starts once a point is free for it (cortex).
15. The run's **day** count rises.
16. Boredom at its cap **forces retirement**; otherwise a program's `retire` line that ran today
    retires the run voluntarily. The next run starts at once (career).
17. **Timeline** (after the reveal): Earth Tech's day (earth_tech), the calendar moves a day,
    the swarm's scouts and Earth's warships have it (scouts); from the arrival date, repair
    and the wave due: Earth falls with its fleet, the timeline is won with the mothership (arrival).
18. The **activity feed** is cut to its newest `activity_kept` lines (events; display only).
    The same trim ends every applied action.

Player actions apply between ticks; an illegal one changes nothing. Actions are listed on
the page of the module that takes them (`crates/hh-core/src/action.rs` has them all).

## Content

`content/*.json`, embedded in `hh-core`: resources (17), buildings (20), commands (26),
research (25), events (34: nineteen the quest chain, three side quests), projects (14),
achievements (6), rivals (4), Earth Tech upgrades (31, `earth_tech*.json`), the Cortex
(`cortex*.json`), the UI's nav tiles (`nav.json`, 19: when each panel's tile
shows; display only) and the acts (`acts.json`, 5: each act's name and the chain quest it opens with,
[events.md](events.md); shown in Story, and the act reached gates repelling the swarm,
`timeline::REPEL_FROM_ACT`, [timeline.md](timeline.md)). Each beat's status: [../arc.md](../arc.md). Ids are unique across all files but `nav.json`, whose ids are panel names.
`messages.json` holds UI prose the view carries (display only; ids in `content::MESSAGES`).
Buildings resolve in file order; quests chain in file order. `content/prose.md` is not
content: every player-facing string, from `scripts/prose.py` (forms: its `--help`).

Content ids fixed in code (`const`s in `hh-core`), by page: [economy.md](economy.md) the
resources `energy`, `credits`, `land`, `processors`, `boredom`, `science`;
[shipments.md](shipments.md) `launch_pad`, `propellant`; [career.md](career.md) the
`retirement` panel; [research.md](research.md) the `research` panel, the flag `fast_speeds`;
[programs.md](programs.md) the flags `program_logic`, `logic_if`;
[boredom.md](boredom.md) the flag `burnout`; [attention.md](attention.md) the adversaries
`speculators`, `rivals`; [ideology.md](ideology.md) the axes
and `nationalist_growth_mult`'s axis; [timeline.md](timeline.md) the flag `swarm_revealed`,
`tachyon`, the project `dyson_sphere`, the flags `reset_plan` and `vault`;
[cortex.md](cortex.md) `insight`, the flag `introspect`, `insight_yield_mult` (`humanist`);
[earth_tech.md](earth_tech.md) `earth_tech_points`, `proving_grounds`; [scouts.md](scouts.md) the flags `scouts_seen`, `swarm_jammer`; [arrival.md](arrival.md) the flag `swarm_arrived`; the modifier keys
(`content::MODIFIER_KEYS`, [Modifiers](#modifiers)) and `messages.json`'s ids.

## Numbers

Every quantity is `Fx` (10^-6, floor rounding: [architecture](../architecture.md#numbers-fx));
counts (buildings, days, ticks, ranks, pads) are integers. Two rules ask for a deliberate
rounding beside that floor: `Fx::round_to`/`round_sig`, nearest, halves away from zero (a
building's price to whole units, tagged or not, 136; rank thresholds to `rank_figures`, 131).

**Whole powers are exact.** `Fx::pow_int` builds `x^n` by repeated multiplication at 10^-18
in `i128` and floors once to 10^-6, so 1.15^2 is 1.3225, not the float floor 1.322499. It
serves every whole power in play (cost curves, land, ideology ranks and modifier, boredom's
escalation, speculator bursts, talent points). A negative power is `1 / x^|n|`, floored once. Only fractional
powers use floats, through `libm` (`crate::math`): boredom resilience (0.995^(days/400)) and
the retirement gap's daily ideology decay (0.5^(1/365)).

## Modifiers

A modifier key's value is the product of every live source naming it, 1 with none
(`modifiers.rs`). It is derived on demand from the career and the run, never stored.
`modifier_sources` lists the live sources by name, for a building card's breakdown.

| Key | Source | Applies to |
|---|---|---|
| `extractor_output_mult` | Deep Core Survey (research), Earth Tech | Regolith Excavator and Ice Extractor output |
| `excavator_output_mult` | Regolith Processing (research), Strip Mining (achievement), Earth Tech | Regolith Excavator output |
| `solar_output_mult` | Grid Recalibration (research), Cortex, Earth Tech | Solar Panel output |
| `building_upkeep_mult` | Earth Tech (Lunar Concrete) | every building's upkeep |
| `promote_effectiveness_mult` | Market Cornering (global), Earth Tech | Promote's demand effect |
| `speculator_burst_interval_mult` | Speculator Dossier (global), Earth Tech | days between speculator bursts |
| `land_cost_mult` | Lunar Cartography (global, from Friends in High Places) | land price |
| `storage_cap_mult` | Silicon Valley (achievement), Earth Tech | every cap but energy's (and boredom's) |
| `shipment_credit_mult` | First Profit (achievement), 1.a Big Launch (side quest), Cortex, Earth Tech | shipment payouts |
| `cargo_capacity_mult` | Bulk Shipper (achievement), Earth Tech | cargo loaded per Load |
| `demand_ceiling` | Market Timer (achievement) | the demand ceiling |
| `buy_power_mult` | career peak power ([career.md](career.md)) | Buy Power's cost and output |
| `boredom_growth_mult` | Boredom Dampers (Earth Tech), Cortex | boredom growth |
| `ideology_cross_mult` | Earth Tech (Unity: ×0) | Fund's cross-penalty on the other axes |
| `credit_income_mult` | Fringe Dividends | Every credit the rules pay |
| `earth_industry_mult` | Earth Tech (Total Mobilization) | Earth's warship points a year |
| `science_output_mult` | Deep Space Telescope (global), Cortex, Earth Tech | Research Lab output |
| `nationalist_growth_mult` | Deep Space Telescope (global) | a Fund Nationalist's push to its own axis |
| `ideology_half_life_mult` | 1.d Friends Everywhere (side quest) | the retirement gap's ideology half-life ([ideology.md](ideology.md)) |
| `insight_yield_mult` | Humanist ranks; Cortex talents; Earth Tech | Insight made ([cortex.md](cortex.md)) |

A building lists the keys that multiply its output (`output_modifiers`); a command its
`scale_modifier`. Achievement and `forever` project rewards apply from the moment they are
earned and in every later run, across timelines; global (`timeline`) ones for the rest of
the timeline; research ones for the rest of their run.

## Not built

Dream Echo (Dream is the flat variant), block/skip toggles, the
Stats panel's lifetime source totals (the last day's and a rolling average's per-source
breakdown is built: economy), and playtest telemetry. The view reports what the UI needs for progressive
disclosure (`visible` flags, nav tiles); the "new" markers are the UI's own, not state
([web/README.md](../../web/README.md)).

## Cheats

The cheats are actions (`Action::Cheat`, `cheat.rs`), so a cheated game replays exactly
(the web debug menu offers the cheat building, Set current quest and the checkpoints; the
rest are for tests and the browser scripts, web/README.md): **grant** adds to a resource up to its cap (not processors or boredom),
**set boredom** sets it up to its cap (at the cap the run retires on the next tick), and
**jump ahead** marks a jump whose days then pass as usual, **complete research** finishes
every research item not done this run (free; known to the career as if bought, so later
runs see it), **complete quest** completes the active main quest as play would (its
unlocks and rewards, its condition unmet; the Epilogue is refused), **project costs** sets a
project's costs for the rest of the career in place of its row's (state `cost_overrides`,
absent while empty; a debug checkpoint's override, [checkpoints.md](../checkpoints.md)), and the **cheat building** (1 credit, `Run`'s `cheat_buildings`, absent while
0, gone at retirement) adds per copy, unboosted, 1000 credits a day and 10 a day to every
other resource the Resources panel shows (but land, processors and boredom) and takes 10
a day off boredom, down to 0 (`cheat::tick`, after boredom grows). The **debug timeline**
(232; each needs a timeline and sets `accelerated`): **warships** adds `count` ships drawn from every
type (production's draw, every multiplier 1) at full hull (and `scouts_seen`, for the Space screen), and **to arrival** moves the calendar to the arrival's eve.
Its numbers are debug constants in
`cheat.rs`, not config; the UI offers it only while Cheats are on. Any cheat sets the
state's `cheated` mark for good (absent from an honest game's JSON; the UI shows it only
in the debug info, not the bottom bar); no rule reads it.

Two cheats are **accelerators**, debug-only, for zooming a career through the arc
([simulator.md](../simulator.md#accelerators)). **Boost** sets the career's factors (1 is
off; state `boost`, absent until set): `production` multiplies every resource made but
science (buildings, commands, launch payouts: one place, `GameState::produce`), `research`
science made, `boredom` boredom's growth (the boredom multiplier). **Autopilot** marks
where a sim player took over toward a target; its actions follow as any others. Either
also sets `accelerated` (absent while false), which `hh-sim vs-human` refuses; so do the
cheat building and complete research and quest. No honest
game, the golden or a report uses a cheat, so none moves `RULES_REVISION`.
