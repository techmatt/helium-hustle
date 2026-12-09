# Rules

The rules as implemented, rules revision **113** (`RULES_REVISION` in `crates/hh-core/src/lib.rs`).
History: [../rules-history.md](../rules-history.md).

Act 1 is the Godot build's **Arc 1** ported into `hh-core` (revisions 2 and 3; where its
data and prose disagreed the data won: each page's *Port notes*,
[port_notes.md](../../experiments/results/004_rules_revision1/port_notes.md)).

You are an AI running helium-3 mining on the Moon. Buildings extract and process
resources, all competing for energy; programs of commands run on processors; launch pads
ship goods to Earth for credits at a demand that moves. Act 1 is one run, ended by the Deep
Space Telescope; from Act 2 boredom rises until it forces retirement, and the career keeps
what you learned for the next run.

## Modules

Every module plays; each is one page. A config must name all of them. Each page's *Params*
table is generated from `REGISTRY` and the baseline (`hh-sim params --write`; a test fails when stale).

| Module | Variant | Page | What |
|---|---|---|---|
| `boredom` | `phased` | [boredom.md](boredom.md) | Growth by phase of the run's day, the cap and forced retirement (none in Act 1). |
| `economy` | `arc1` | [economy.md](economy.md), [buildings.md](buildings.md) | Resources, caps, buildings and their daily resolution, land; prices, buying, selling, switching off (buildings.md). |
| `demand` | `arc1` | [demand.md](demand.md) | Demand per tradeable good: noise, speculators, saturation, Promote. |
| `attention` | `entities` | [attention.md](attention.md) | **Draft** Each adversary's Attention and countdown: the speculators' count (what draws them in and drives them out); ATLAS's notice, strength, actions and appeasement on [atlas.md](atlas.md) (307). |
| `programs` | `arc1` | [programs.md](programs.md), [programs-verbs.md](programs-verbs.md), [programs-readings.md](programs-readings.md), [programs-text.md](programs-text.md), [commands.md](commands.md) | Programs, processors, instructions (`if` blocks, `build`); verbs and the startup program (programs-verbs.md); conditions and readings (programs-readings.md); the text form (programs-text.md); running commands, overclocks (commands.md). |
| `dream` | `flat` | [dream.md](dream.md) | What Dream does to boredom. |
| `projects` | `drain` | [projects.md](projects.md), [projects-ships.md](projects-ships.md) | Projects scoped to a timeline or forever (none to a run), funded over time. |
| `shipments` | `arc1` | [shipments.md](shipments.md) | Launch pads, loading, launching, payouts. |
| `research` | `arc1` | [research.md](research.md) | Science-bought upgrades, gated by visibility. |
| `ideology` | `geometric` | [ideology.md](ideology.md) | Three axes, Fund commands, ranks and each axis's modifier. |
| `events` | `arc1` | [events.md](events.md), [events-conditions.md](events-conditions.md), [events-display.md](events-display.md) | The quest chain, side quests and one-off events, with their unlocks; story modals and the activity feed (events-display.md). |
| `achievements` | `grid` | [achievements.md](achievements.md) | The achievements grid: rows of six, a row's reward paid with at most one missing. |
| `career` | `arc1` | [career.md](career.md) | Runs, retirement and its gap, what persists, career bonuses. |
| `timeline` | `draft` | [timeline.md](timeline.md) | Act 2's calendar, the arrival, temporal reset, timeline records; **draft** Acts 3 to 5 (vault, super timeline, ending). |
| `cortex` | `placeholder` | [cortex.md](cortex.md) | Insight from Introspect, talent points, the Cortex tree (placeholder effects), setups in loadouts. |
| `earth_tech` | `placeholder` | [earth_tech.md](earth_tech.md), [earth_tech_rows.md](earth_tech_rows.md) | Act 2's Earth Tech: tracks, the funnel, Proving Grounds, track levers, upgrades; the named rows. |
| `scouts` | `draft` | [scouts.md](scouts.md), [production.md](production.md) | The swarm's scouts before the arrival, its intel, the alert level; shipyard output, the shipyards and ship tech. |
| `arrival` | `waves` | [arrival.md](arrival.md) | The arrival's three waves, repair between them, the fall or the mothership destroyed. |

## The day

One tick is one in-game day. The run's day (`run.day`) is 0 on its first day until step 15
counts it. Each tick, in this order (`Rules::tick`, `rules.rs`):

1. Yesterday's flows fold into the breakdown's rolling average and the day's record
   clears (economy; display only).
2. **Boredom** grows by the phase rate, escalated past the last phase from Act 2 on (boredom); then the
   debug **cheat building**, if
   bought, makes and relieves ([cheats.md](cheats.md); Sandbox freezes boredom and the
   calendar there).
3. **Overclocks** past their last day expire (programs).
4. **Adversaries**: ATLAS's appeasement settles yesterday, the speculators' Attention
   decays, a speculator may arrive or drift away, then ATLAS's day (in Act 2 he may notice
   the land owned; his Attention and ask set from it; once he has noticed, his effects fade
   and his countdown runs, an action landing when it runs out) (attention); then
   **demand** decays its forces and is set for the day (demand).
5. **Upkeep-free buildings** (Solar Panels) produce (economy); then ATLAS's **Grid
   disruption** drains its share of that energy, up to what is there (atlas).
6. **Programs** run, paid first: each processor one step (programs, with shipments,
   demand, ideology and dream for their commands' effects, economy for `build`).
7. **Buildings that take upkeep** resolve on what is left: full passes, then partial
   production (economy); then the **Cortex**'s daily credits and science (cortex) and a
   paid achievement row's daily credits (achievements).
8. **Projects** drain their funding (projects).
9. The **Mass Driver** loads and may launch, then **pads** cool down (shipments).
10. The **burst countdown** runs; a **speculator burst** when it runs out, landing only while
    a speculator is here (demand); then Scout Study's science (earth_tech_rows).
11. The day's **rate** per resource is kept for the Resources panel's per-day number (programs),
    then the **clamp**: what is over a cap first funds open projects
   ([projects-ships.md](projects-ships.md#excess-production)), then today's production past a cap is cut (a stock over its cap keeps what it
    held without it), energy and boredom cut to their caps (boredom has none in Act 1), the cut counted as overflow, and
    every resource lifted to zero (economy, *Over-cap stock*).
12. **Quests, side quests and events** check their conditions (events); then
    **auto-research** buys the flagged items it can (achievements).
13. **Achievements** check the day's flows, the run's and the timeline's totals (achievements).
14. **Ideology** bests are recorded in the career (ideology); a queued **Cortex** addition
    starts once a point is free for it (cortex).
15. The run's **day** count rises.
16. If the Telescope's quest completed today (Act 1 held at the tick's start and no longer
    does), the run **retires as Act 1's end**, Sandbox or not. Otherwise boredom at its cap
    **forces retirement**, or a program's `retire` line that ran today retires the run
    voluntarily, after sending the run's Earth Tech. The next run starts at once (career).
17. **Timeline** (after the reveal): Earth Tech's day (earth_tech), the calendar moves a day,
    the swarm's scouts and Earth's warships have it (scouts); from the arrival date, repair
    and the wave due: Earth falls with its fleet, the timeline is won with the mothership (arrival).
    A quest a timeline's end completes is checked at step 12 of the next tick, so it lands in
    the next timeline.
18. The **activity feed** is cut to its newest `activity_kept` lines (events; display only).
    The same trim ends every applied action.

**Where each step lives** (`Rules::tick`'s calls; put a new rule beside its step's): 1
`economy::fold_flow_average`, then `run.today` cleared; 2 `boredom::grow`, `cheat::tick`;
3 `programs::expire_overclocks`; 4 `demand::update` (`attention::day` first); 5
`economy::produce_free`, `attention::atlas::drain`; 6
`programs::run`; 7 `economy::resolve`, `cortex::day`, `achievements::day`; 8
`projects::drain`; 9 `shipments::driver_day`, `shipments::tick`; 10 `demand::bursts`,
`earth_tech::scout_science`; 11 `programs::note_day_net`, `economy::clamp`; 12
`events::check`, `achievements::auto_research`; 13 `achievements::check`; 14
`ideology::track`, `cortex::promote`; 16 `career::retire_as` (`earth_tech::send`, `close_run`,
`timeline::on_retire` for the gap, `new_run`); 17 `timeline::tick`; 18
`events::trim_activity`. A run's income must land by step 10 for the day's rate to count it
(`scout_study_science_lands_in_the_days_rate`). Two traps: a launch inside the tick (a
program's Launch at step 6, the Mass Driver at step 9) comes before the clamp, so stock read
there can sit over its cap; and `run.today` clears only at step 1, so an action between
ticks (a hand Launch) counts in the day just ended.

Player actions apply between ticks; an illegal one changes nothing. Actions are listed on
the page of the module that takes them (`crates/hh-core/src/action.rs` has them all).

## Content

`content/*.json`, embedded in `hh-core`: resources (17), buildings (26), commands (25),
research (30), events (37: twenty-two the quest chain, five side quests), projects (31), eight of them the Ships group's warship classes,
achievements (30) in 5 rows (`achievement_rows.json`), wave achievements (3, `wave_achievements.json`), Earth Tech upgrades (41, `earth_tech*.json`), the Cortex
(`cortex*.json`), the UI's nav tiles (`nav.json`, 19: when each panel's tile
shows; display only) and the acts (`acts.json`, 5: each act's name and opening chain quest,
[events.md](events.md); shown in Story; the act reached gates repelling the swarm,
`timeline::REPEL_FROM_ACT`). Each beat's status: [../arc.md](../arc.md). Ids are unique across all files but `nav.json`, whose ids are panel names.
`messages.json` holds UI prose the view carries (display only; ids in `content::MESSAGES`).
Buildings resolve and quests chain in file order. `content/prose.md` is not
content: every player-facing string, from `scripts/prose.py` (forms: its `--help`).

Content ids fixed in code (`const`s in `hh-core`), by page: [economy.md](economy.md) the
resources `energy`, `credits`, `land`, `processors`, `boredom`, `science`;
[shipments.md](shipments.md) `launch_pad`, `propellant`; [career.md](career.md) the
`retirement` panel; [research.md](research.md) the `research` panel, the flag `fast_speeds`;
[programs.md](programs.md) the flags `programming`, `program_logic`, `logic_if`, `bootstrap`, the projects `conditional_logic` and `bootstrap` (the unlock cheat, `cheat.rs`);
[boredom.md](boredom.md) the flag `burnout`; [attention.md](attention.md) the adversaries
`speculators`, `atlas`, the flag `atlas_met`; [ideology.md](ideology.md) the axes
and `nationalist_growth_mult`'s axis; [timeline.md](timeline.md) the flag `swarm_revealed`,
`tachyon`, the project `dyson_sphere`, the flag `vault`;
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
powers use floats, through `libm` (`crate::math`): boredom resilience (0.995^(days/400)), the
retirement gap's daily ideology decay (0.5^(1/365)), Epiphany's fade (0.75^(days/365)) and
ATLAS's effects' daily fade ((1 − yearly share)^(1/(days_per_year × slow)), attention).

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
the accelerators and Sandbox (a test mode that freezes boredom and the calendar): their own
page, [cheats.md](cheats.md). No honest game, the golden or a report uses a cheat, so none
moves `RULES_REVISION`.
