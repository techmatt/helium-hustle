# Agents

The simulator's players (`crates/hh-sim/src/agents/`). What they're measured against:
[principles.md](principles.md); how they're run: [simulator.md](simulator.md),
[experiments.md](experiments.md).

## Roster

Each player has one job (131): balance work reads the tiers, the fixtures guard the code.

| Player (spec) | Role | Read by |
|---|---|---|
| `random` | **Fixture**: uniform actions; replay, refusal and robustness floor | ladder, `PINNED` |
| `greedy` | **Fixture**: the builder alone (no programs, projects or retirement) | ladder, `PINNED` |
| `casual` (`agents::casual(k)`: skilled's spec plus `min_gap=45` and `CASUAL_KNOBS`) | **Casual tier** (200, 221; by knowledge since 433): the generalist with plain programs, no speculator counters, every good sold by price (Matt, Dec 28; 545), the simple ship rule and the simple talent order (449), no bought energy (519), no rank but the early one every tier plays for (545), a look every 45 days | ladder, the judge (`balance.json`), the live autoplayer, `hh-sim generalist` |
| `simple` (`agents::simple(k)`: skilled's spec plus `SIMPLE_KNOBS`) | **A player like Matt's own** (484): two pads on Helium-3, one processor on Promote, no Arbitrage Engines, the rest as casual, at medium's looks; not a tier | `hh-sim timelines --player simple` |
| `medium` (`agents::medium(k)`: skilled's spec plus `MEDIUM_KNOBS`) | **Medium tier** (200, 221; by knowledge since 433): the generalist with the simple ship rule (a second class once credits pile up, 519), the simple talent order (449) and no seats of its own for the pads' loads (519), at skilled's looks | ladder, the judge, `axes` medium, the live autoplayer, `hh-sim generalist`, the debug checkpoints (625) |
| `earth-first`, `own-ships` (skilled plus `EARTH_FIRST_KNOBS`, `OWN_SHIPS_KNOBS`) | **Specialists** (551), not tiers: [generalist-ships.md](generalist-ships.md), *The two specialists* | `hh-sim timelines --player` |
| `handsoff` | **Measure**: Act 1's exit, automation alone ([rulings/sim.md](rulings/sim.md)); the expert at medium's looks (Nationalist) until `if` opens; its own read starts with `if` open (`experiments/handsoff.json`, 203) | `handsoff.json`'s *Hands-off* (the ladder's reads it against the generalist medium), `HANDSOFF_PIN` |
| skilled (`agents::skilled(k)`: `generalist:commit=k,one_axis=1,plan=23`) | **Skilled tier** (Matt, 2026-12-03; 221), the generalist at full strength (below), a look every 15 days (433): the default player everywhere | `axes` skilled, `vs-human --skilled`, the live autoplayer's skilled and Set current quest (with no axis named, each timeline's objective brings one: [generalist-plans.md](generalist-plans.md)), `hh-sim generalist` |
| expert (`agents::expert(k)`: `author:econ=1,cond=0,commit=k,fund_procs=3,plan=econ_arc,strat=<start>`) | **The expert** (Matt, 191; on request since 221): the planner under the author ([planner.md](planner.md)) on its stored strategies ([strategies.md](strategies.md)); `tool=0,promote=0` plays it with no boredom tool and no Promote | the live autoplayer's last choice, `ECON_PIN`, `strategy`, `--agent` |
| reference opening (`axes::REFERENCE_SPEC`) | **Yardstick** (189): the author on a fixed script ([planner.md](planner.md)) | `axes --reference` |
| human models (`configs/sim/humans.json`) | **Human model**: real minutes from looks; not a player | ladder `--humans`, `vs-human` |

Each is read by a check or a tier.

**Missing for balance work** (not built): a human-calibrated tier from Matt's logged
careers (`vs-human --skilled` sets one beside it).

**Gaps to skilled** (326's proposal, read on fresh seeds 4843-4866, 8 timelines; the gap is
the paired mean first mothership fall behind skilled's, never counted as timeline 9;
[326's write-up](../experiments/results/326_telescope_rate_and_player_pass/README.md). The mothership's fall is now sized to timeline 2 for skilled, 4 for medium and 8 for casual ([rulings/battle.md](rulings/battle.md)); at
659 a third of skilled took 2 and all by 4, 3 of 48 medium by 4, casual none: [659's write-up](../experiments/results/659_sim_players_plan_timelines/README.md)):

| Player | Gap it should keep | Revision 121 |
|---|---|---|
| medium | within a timeline of skilled | +1.25 (SE 0.64); 19 of 24 fall |
| casual | some careers fall it by timeline 8 | never (0 of 24) at its 110-day looks then, ~35k credits a timeline; since 433 it looks every 45 days and knows less (its fleet beside the others': [433's write-up](../experiments/results/433_sim_player_overhaul/README.md)) |
| hands-free | within a timeline of skilled | +1.62 (SE 0.60); 17 of 24 fall |
| expert | an Act 1 player; its Act 2 is its own (Matt, #11467) | never (0 of 24): its Act 1 plan reused in Act 2 |
| hands-off | its loadout plays whole runs (falls are not its measure: no ship line) | fixed runs ~1,310 days (were ~15) |

## Plans (`agents/plan.rs`)

Players run plans (Matt, 2026-11-28); the expert plays the one committed plan, `econ_arc`;
the generalist tiers play none. What a plan is and how the author follows it:
[author.md](author.md#plans-agentsplanrs), *Plans*.

## Rules every player follows

- **Actions only; the view for most.** An agent gets a `Player`: `view()` (the engine's `View`
  less the fields no sim player reads: `Rules::agent_view`) and `apply(action)`. Sim players
  may read the content tables and the config directly (Matt, 2026-11-30; rulings/sim-expert.md).
  The planner under the author, the generalist and the side driver also read the session
  (`Player::session()`: rules, config, state). Every player acts only through `apply`.
- **Game time only.** A player acts at a look, then says how many ticks to skip to its next
  (`Agent::next_look`, below): no speed or attention setting touches a game. Real time is a
  human model's projection afterwards ([principles.md](principles.md#players-and-human-models)).
- **Deterministic.** Same seed, config and agent give the same game, on any thread
  count. An agent's randomness is its own stream (`hh_core::rng::Stream`, keyed by the game
  seed and `agent:<kind>`); agents use integers and `Fx`, never floats, so a decision can't
  differ between native and wasm. Every game's record is replayed and must reach its state.
- **Spec syntax:** `[name=]kind[:knob=value,...]`, integer knobs (but `handsoff`'s native
  `loadout=<path>`, docs/experiments.md, the author's `plan=` and `strat=`, and the generalist's `talents=`); a name
  labels a player (`slow=generalist:min_gap=200`); an unknown knob is an error.
- **Program slots:** the author's five (main, Dream, Fund, market, construction; main and
  Dream swap by `Directives::program_slots`); the generalist's 0 main, 1 Fund, 2 Introspect and Dream, 3 Buy Energy, 4 Promote in Act 2; the side
  driver's the last; the hands-off player's its loadout's.
- **Who seats processors, and when** (a run starts with one on A, 436): the generalist and
  the author (`set_seats`) at every look, the run's day 0 included; hands-off by its loadout's
  `seat` line on day 0; greedy puts all on its one program; random seats at random; the
  hands-free sets by their hypervisor's `assign processors` lines.
- **Agent code is player code** ([rulings/sim.md](rulings/sim.md)).
- **Pinned games.** An agent edit changes how a player plays, not the game: no
  `RULES_REVISION` bump. Agent edits are guarded by the pinned games (`PINNED`, `HANDSOFF_PIN`,
  the generalist's `GENERALIST_PIN` and the expert's `ECON_PIN`, in
  `crates/hh-sim/tests/cli.rs`): a refactor keeps them.

| Rung | What it does |
|---|---|
| `random` | Each look, `actions` times: one action uniform over what the view offers (`Random::act`); the pad hand below; retires with chance 1 in `retire_odds` a look; looks every `every` ticks. |
| `greedy` | The **builder**: buys the best-scored building it can afford (land included), up to `buys` a look, never saving; the cheapest affordable research; one command on the first program with every processor, chosen afresh each look. No projects, no voluntary retirement. Looks again when its target comes within reach, at most `max_gap` ticks on. |
| `generalist` | The **default player** (221, below): plain heuristics, no search, no stored strategy. |
| `author` | The **expert** ([author.md](author.md)): the planner under it picks what to build and research (no builder weights, no research lists; `econ=0`, the plain author, is refused, 200); condition programs kept in the library; projects, ideology, Dream, market; retires a stale run. |
| `handsoff` | **Automation alone**: the expert at medium's looks until `if` opens, then from the next run the best known loadout (`configs/sim/handsoff_loadout.txt`, below) at each reset; its one hand is a stale-run retirement. |

Knobs and defaults: each rung's `KNOBS` and `k.get(name, default)` calls (`hh-sim agents`).

Research (the expert's): the planner's pick (handsoff inherits it), never an item that
only sets a career flag (`roles::only_a_flag`; the other players': `buys_research`).

## The builder (`builder.rs`)

The `greedy` fixture's scored build order (scoring and resolving: the module doc). The
author reads none of it: it buys the planner's pick through `buy.rs`'s `try_buy`, and at sparse looks
(its gap past `hand_gap`) buys land once credits cover the land alone
(`buy_land_for`, 171).

Every player (random, greedy, the generalist, the author and those built on it) has one fixed hand on pads:
a pad with No cargo, or a first pad on another good (empty, or its cargo fits back in the
stockpile), carries the first good a pad may carry now (`pad_goods`: Titanium during Smelting and First Shipment,
then He-3; `agents::pick_cargo`, each look; the golden script re-points every empty pad
likewise). Until the Launch Pads command opens (Full Load done), every player hand-launches a full pad or one
holding a `launch_cargo` quest's amount (`agents::hand_launch`; so Full Load, a full pad of He-3,
always needs a Refinery and a hand look), and a pad it empties takes
its cargo pick in the same look (else the standing cycle reloads the old good). The hands-off loadout
sets `set pads he3 1`.

## The generalist (`generalist.rs`)

The default player (Matt, 2026-12-03; 221): casual and medium are it knowing less (433, the
tiers: [rulings/sim-players.md](rulings/sim-players.md)), strong is skilled, and the live
autoplayer plays it (strong by default). Each knob in one
line: [rulings/sim-knobs.md](rulings/sim-knobs.md) and [rulings/sim-knobs-act2.md](rulings/sim-knobs-act2.md). What it does at each look, its special-case table and its
readouts: [generalist.md](generalist.md).

## The program author (`author.rs`)

The expert: the author with the planner under it, on its stored strategies
(`agents::expert`). Its target, programs, research and projects are in
[author.md](author.md).

## When it looks

Every player looks when a decision is useful; how often is a knob. After acting, the author
reads, from the view alone, the ticks until: its target is affordable (credits at this run's
income a day between its last two looks; other costs at the view's `per_day`); the next
research it wants is affordable; boredom reaches `dream_at`; a returning pad is back; a stale
run would retire. The soonest not already true is its gap, clamped to
`min_gap`..`max_gap`; `max_gap` covers what it can't foresee (events, demand, stalls). The generalist looks every `min_gap` days (15; casual 45). Greedy
waits for its target or `max_gap`; random looks every `every` ticks; a forced retirement (Act 2 on) or
Act 1's end wakes any player. Looks are sparse past `hand_gap`, where the author writes the standing cycle.

**The hands-off player** (`handsoff.rs`): its programs are data,
`configs/sim/handsoff_loadout.txt` (the form: `agents/loadout.rs`; its tabs: the file's
header; 524: `var NAME = 3000` lines at the top of a tab declare program variables, and a
`var_<name>=N` knob overrides a number for a loadout search), replaced when the rules or the best
loadout change (then re-pin `HANDSOFF_PIN`).
Each reset it loads the tabs through the library and seats processors by its `seat` line.
Until `if` opens it buys Programming and Conditional Logic (the research that opens it) once it
has the science (without them the player would never reach its loadout); it loads the loadout at the next run's day 0.
317's loadout (one tab, for 310's Act 2 economy) ships He-3 from early in a run and sells
compute only in a `while credits < 200` bootstrap loop: a program lights one costed line a
day whatever its processors (430: more processors repeat that line), so every line costs a
day and the shorter program wins.
Its loadout's runs are Act 2's (since 288), so Act 2's rules (ATLAS once its land passes his mark, 306-307) bite them: after
such a change, `hh-sim trace experiments/handsoff.json --agents handsoff --seeds 1
--retirements 5 --economy --run 2` shows run 2's wall before the full lane does.

## The planner (`planner/`)

A model of the economy read from content ([planner.md](planner.md)), under the author (189;
under every author since 200: what to build and research is the model's, on a strategy
searched offline, [strategies.md](strategies.md), or with none stored the model's own
defaults; no rollouts, 197). 188's standalone
`planner` player is gone; its model stays. That page also holds the reference opening.

**For Act 2 the player would need** (not built; planner.md, *Beyond Act 1*): each
adversary's next action as a state it forecasts (ATLAS's Land tax takes a share of the credits earned); the run's
days left from the timeline's calendar and the swarm's clock, not boredom alone; a value
for what a run leaves across a reset (the timeline records) in the search's career score
(200 scores Act 1's runs); Act 2's quest conditions in its goal walk.

## Adding a rung

A rung is a module under `agents/` implementing `Agent` (`act`, `next_look`, and `note` for traces),
named in `agents::build` and `RUNGS`. A test plays it in a small grid (`tests/cli.rs`).
