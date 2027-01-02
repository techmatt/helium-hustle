# Rules

The rules as implemented, rules revision **298** (`RULES_REVISION` in `crates/hh-core/src/lib.rs`).
History: [../rules-history.md](../rules-history.md). The page's layout: [web/SCREEN.md](../../web/SCREEN.md); its views: `docs/ui/`.

Act 1 is the Godot build's **Arc 1** ported into `hh-core` (revisions 2 and 3; where its
data and prose disagreed the data won: [port-notes.md](port-notes.md),
[port_notes.md](../../experiments/results/004_rules_revision1/port_notes.md)).

You are an AI running helium-3 mining on the Moon. Buildings extract and process
resources, all competing for energy; programs of commands run on processors; launch pads
ship goods to Earth for credits at a demand that moves. Act 1 is one run, ended by the Deep
Space Telescope; from Act 2 boredom rises until it forces retirement, and the career keeps
what you learned for the next run.

## Modules

Every module plays; each is one page. A config must name all of them. Each page's *Params*
table is generated from `REGISTRY` and the baseline (`hh-sim params --write`; a test fails when stale),
as are content's base costs of buildings, commands, research and projects ([costs.md](costs.md), 345, 469).

| Module | Variant | Page | What |
|---|---|---|---|
| `boredom` | `phased` | [boredom.md](boredom.md) | Growth by phase of the run's day, the cap and forced retirement (none in Act 1). |
| `economy` | `arc1` | [economy.md](economy.md), [upkeep.md](upkeep.md), [buildings.md](buildings.md) | Resources, caps, land, the clamp; the buildings' daily resolution and who is paid first (upkeep.md); prices, buying, selling, switching off (buildings.md). |
| `demand` | `level` | [demand.md](demand.md) | Demand per tradeable good: the level launches lower and Promote raises, the market swing, the speculators' share. |
| `speculators` | `waves` | [speculators.md](speculators.md) | The first adversary: a crowd on each market, the waves that bring them, what makes them leave. |
| `atlas` | `cycle` | [atlas.md](atlas.md) | **Draft** ATLAS, Act 2's adversary: his notice, cycle, strength, actions, price and timeline. |
| `programs` | `arc1` | [programs.md](programs.md), [programs-locked.md](programs-locked.md), [programs-blocks.md](programs-blocks.md), [programs-library.md](programs-library.md), [programs-verbs.md](programs-verbs.md), [programs-pads.md](programs-pads.md), [programs-startup.md](programs-startup.md), [programs-fund.md](programs-fund.md), [programs-readings.md](programs-readings.md), [programs-text.md](programs-text.md), [programs-text-help.md](programs-text-help.md), [programs-variables.md](programs-variables.md), [programs-variables-text.md](programs-variables-text.md), [programs-lists.md](programs-lists.md), [programs-results.md](programs-results.md), [programs-actions.md](programs-actions.md), [commands.md](commands.md) | Programs, processors, instructions (`build`); locked lines and what unlocks them (programs-locked.md); blocks, `while` loops and `until done` (programs-blocks.md); the library and unsaved edits (programs-library.md); verbs (programs-verbs.md); the startup program (programs-startup.md); conditions and readings (programs-readings.md); the text form (programs-text.md), its completion and fixes (programs-text-help.md); variables, their types and `X = value` (programs-variables.md), text ones (programs-variables-text.md); lists and `X = LIST[key]` (programs-lists.md); line outcomes and results (programs-results.md); the actions and their refusals (programs-actions.md); running commands, overclocks (commands.md). |
| `dream` | `flat` | [dream.md](dream.md) | What Dream does to boredom. |
| `projects` | `drain` | [projects.md](projects.md), [reserves.md](reserves.md) (what the player keeps back from the drain and from loading), [projects-rewards.md](projects-rewards.md), [projects-rows.md](projects-rows.md), [projects-ships.md](projects-ships.md) | Projects scoped to a timeline or forever (none to a run), funded over time; the reward kinds (projects-rewards.md). |
| `shipments` | `arc1` | [shipments.md](shipments.md) | Launch pads, loading, launching, payouts. |
| `research` | `arc1` | [research.md](research.md), [research-rows.md](research-rows.md) | Science-bought upgrades, gated by visibility; the rows and when each shows (research-rows.md). |
| `ideology` | `geometric` | [ideology.md](ideology.md) | Three axes, Fund commands, ranks and what each does. |
| `events` | `arc1` | [events.md](events.md), [events-conditions.md](events-conditions.md), [events-display.md](events-display.md) | The quest chain, side quests and one-off events, with their unlocks; story modals and the activity feed (events-display.md). |
| `achievements` | `grid` | [achievements.md](achievements.md) | The achievements grid: rows of six, a row's reward paid with at most one missing. |
| `career` | `arc1` | [career.md](career.md) | Runs, retirement and its gap, what persists, career bonuses. |
| `timeline` | `draft` | [timeline.md](timeline.md), [timeline-records.md](timeline-records.md) | Act 2's calendar, the arrival, the temporal reset; the timeline records and their wave bonus (timeline-records.md). |
| `cortex` | `placeholder` | [cortex.md](cortex.md), [cortex-setups.md](cortex-setups.md) | Insight from Introspect, talent points, the Cortex tree and its talents; the Talents library and the planner (cortex-setups.md). |
| `earth_tech` | `placeholder` | [earth_tech.md](earth_tech.md), [earth_tech_rows.md](earth_tech_rows.md) | Act 2's Earth Tech: tracks, the funnel, Proving Grounds, what carries; the rows (earth_tech_rows.md): the grid, upgrades, Tech level, track levers, how the special ones work (the list: [../tables/earth-tech.md](../tables/earth-tech.md)). |
| `chorus` | `draft` | [chorus.md](chorus.md) | Chorus Tech, a draft piece of Act 3: when it opens, cores and where they come from, the picks. |
| `cipher` | `hold` | [cipher.md](cipher.md) | **Draft** CIPHER, the adversary who holds processors: his notice, his share, the ransom and Autopay, his projects, what each processor count shows. |
| `scouts` | `draft` | [scouts.md](scouts.md), [production.md](production.md) | The swarm's scouts before the arrival, its intel; the alert level, shipyard output, the shipyards and ship tech (production.md). |
| `arrival` | `waves` | [arrival.md](arrival.md), [arrival-fleets.md](arrival-fleets.md) | The arrival's three waves, repair between them, the fall or the mothership destroyed; a fleet's strength by color and what a wave leaves of it, ship costs. |

**The design lists** (Cortex talents, the Earth Tech grid, achievements, ideology milestones) are
generated tables: [../tables/](../tables/README.md). The module pages hold the mechanics only.

## The day

The order of a tick's steps and where each lives in code: [day.md](day.md).

## Content

`content/*.json`, embedded in `hh-core`: resources (14), buildings (22), commands (24), their groups (2, `command_groups.json`: Buy and Promote, 351),
research (35), events (46: 17 the quest chain, 9 side quests), projects (34), 6 of them the Ships group's warship classes,
achievements (36) in 6 rows (`achievement_rows.json`), wave achievements (3, `wave_achievements.json`), Earth Tech upgrades (42, `earth_tech*.json`), the Cortex
(`cortex*.json`), the UI's nav tiles (`nav.json`, 18: when each panel's tile
shows; display only) and the acts (`acts.json`, 2: each act's name and opening chain quest,
[events.md](events.md); shown in Story). Each beat's status: [../arc.md](../arc.md). A test holds these counts to the content; other pages
don't repeat them. Ids are unique across all files but `nav.json`, whose ids are panel names, `scenes.json` (its scenes' and slides', unique among themselves), `messages.json` and `panels.json`.
`messages.json` holds UI prose the view carries (display only; ids in `content::MESSAGES`);
`scenes.json` (14) act scenes (display, but for `EarthTechTrack::opens_with`); `panels.json`
the page's help lines, hovers and notices (display only, outside the content hash: [../rules-changes.md](../rules-changes.md)).
Quests chain in file order, and buildings are paid in it unless the day is short, when `upkeep_order.json` says who comes first ([upkeep.md](upkeep.md)). `content/prose.md` is not
content: every player-facing string, from `scripts/prose.py` (forms: its `--help`).

Content ids fixed in code (`const`s in `hh-core`), by page: [economy.md](economy.md) the
resources `energy`, `credits`, `land`, `processors`, `boredom`, `science`;
[shipments.md](shipments.md) `launch_pad`, `propellant`, `mass_driver`; [career.md](career.md) the
`retirement` panel; [research.md](research.md) the `research` panel, the flags `fast_speeds`, `fastest_speed` (`programs::SPEED_FLAGS`); [projects-ships.md](projects-ships.md) the group `ships`;
[programs-locked.md](programs-locked.md) the flags `program_logic`, `logic_if`, `metaprogramming`, [research.md](research.md) `programming`;
[boredom.md](boredom.md) the flag `burnout`; [speculators.md](speculators.md), [atlas.md](atlas.md) and [cipher.md](cipher.md) the adversaries
`speculators`, `atlas` and `cipher`, `regolith` (Lunar fracking), the flags `atlas_met` and `cipher_met`; [ideology.md](ideology.md) the
`ideologies` panel, the axes, each one's growth key (`ideology::growth_key`), which cuts land and which adds research (`LAND_AXIS`, `RESEARCH_AXIS`); [timeline.md](timeline.md) the flag `swarm_revealed`, [career.md](career.md) the flag `retired_in_act2`;
[cortex.md](cortex.md) `insight`, the flag `introspect`, `insight_yield_mult`;
[earth_tech.md](earth_tech.md) the `earth_lab` panel, the tracks' ids, `earth_tech_points`, `proving_grounds`, `scout_study`; [scouts.md](scouts.md) the flags `scouts_seen`, `swarm_jammer`, `telescope_alert`, `yards_fed`, the project `swarm_jammer` and the Earth Tech row `swarm_jammer_design` (production.md); [arrival.md](arrival.md) the flag `swarm_arrived`; [chorus.md](chorus.md) the flag `chorus_open`, the `chorus` panel; the modifier keys
(`content::MODIFIER_KEYS`, [Modifiers](#modifiers)) and `messages.json`'s ids.

## Numbers

Every quantity is `Fx` with one floor rounding; the deliberate roundings, exact whole powers,
where floats may be used: [numbers.md](numbers.md).

## Modifiers

The shared modifier framework and every key's sources and target: [modifiers.md](modifiers.md).

## Not built

Dream Echo (Dream is the flat variant), block/skip toggles, the
Stats panel's lifetime source totals (the last day's and a rolling average's per-source
breakdown is built: economy), and playtest telemetry. The view reports what the UI needs for progressive
disclosure (`visible` flags, nav tiles); the "new" markers are the UI's own, not state
([web/README.md](../../web/README.md)).

## Cheats

Debug actions (`Action::Cheat`, `cheat.rs`), offered only while Cheats are on, among them
the accelerators: their own
page, [cheats.md](cheats.md). No honest game, the golden or a report uses a cheat (but the sim players' *Sim
quest*), so none moves `RULES_REVISION`.
