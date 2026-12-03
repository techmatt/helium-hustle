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
| `casual` (`agents::casual(k)`: skilled's spec plus `min_gap=110`) | **Casual tier** (200, 221): the generalist at sparse looks (`agents::CASUAL_GAP`) | ladder, the judge (`balance.json`), the live autoplayer, `hh-sim generalist` |
| `medium` (`agents::medium(k)`: skilled's spec plus `min_gap=15`) | **Medium tier** (200, 221): the generalist at sparser looks than skilled (`agents::MEDIUM_GAP`) | ladder, the judge, `axes` medium, the live autoplayer, `hh-sim generalist` |
| `handsoff` | **Measure**: Act 1's exit, automation alone ([rulings/sim.md](rulings/sim.md)); the expert at medium's looks (Nationalist) until `if` opens (221: its loadout needs the Blueprint Archive the expert finishes in run 1); its own read starts with `if` open (`experiments/handsoff.json`, 203) | `handsoff.json`'s *Hands-off* (the ladder's reads it against the generalist medium), `HANDSOFF_PIN` |
| skilled (`agents::skilled(k)`: `generalist:commit=k`) | **Skilled tier** (Matt, 2026-12-03; 221), the generalist at full strength (below): the default player everywhere | `axes` skilled, `vs-human --skilled`, the live autoplayer's skilled, Set current quest and the checkpoints (Nationalist when no axis is named), `hh-sim generalist` |
| expert (`agents::expert(k)`: `author:econ=1,cond=0,commit=k,fund_procs=3,plan=econ_arc,strat=<start>`) | **The expert** (Matt, 191; on request since 221): the planner under the author ([planner.md](planner.md)) on its stored strategies ([strategies.md](strategies.md)); `tool=0,promote=0` plays it with no boredom tool and no Promote | the live autoplayer's last choice, `ECON_PIN`, `strategy`, `--agent` |
| reference opening (`axes::REFERENCE_SPEC`) | **Yardstick** (189): the author on a fixed script ([planner.md](planner.md)) | `axes --reference` |
| human models (`configs/sim/humans.json`) | **Human model**: real minutes from looks; not a player | ladder `--humans`, `vs-human` |

Each is read by a check or a tier.

**Missing for balance work** (not built): a human-calibrated tier from Matt's logged
careers (`vs-human --skilled` sets one beside it).

## Plans (`agents/plan.rs`)

Matt's ruling (2026-11-28): players run plans. One plan is committed, the hand-written
three-run arc `econ_arc` (`configs/sim/plans/econ_arc.json`, built in; planner.md), and
every tier plays it (200: the plain author's searched tier plans, their plan file and
`hh-sim search` are removed; a `plan=<path>.json` still plays any plan file). A **plan** is data
(serde JSON): phases in order, each starting at a landmark (`start`, `quest:<id>` done,
`research:<id>` bought this run, `project:<id>` done, `building:<id>:<n>` owned this run,
`run:<n>` run n or later),
never a day; the current phase is the last whose landmark is met, so a phase with a later
one's landmark never plays (`Plan::normalized` drops it); `quest:` and
`project:` are career-wide, so the last such phase met opens every later run until a
this-run or `run:<n>` landmark is met (quest, research and project
ids, and what each quest opens: `hh-sim gates`). A plan may name an `axis` (148): the player
then funds it, uses its boredom tool and scores its tagged buildings up, as the `commit` knob
does. A phase's fields (`plan::Phase`'s doc comments say each), all optional (unset: the
author's own rule): `labs`, `build` and `research` (all three set aside each look: the
planner picks what to build and research), `science`, `bank`, `fund`,
`reserve`, `diversify`/`market`/`main_last`, `sustain`, `pause`, `hold` and `stale_days`
(these two run 1 only), `retire` (180), `share` (183), `only` (189). The author plays the phase
at each look (`Author::follow_plan`).

## Rules every player follows

- **Actions only; the view for most.** An agent gets a `Player`: `view()` (the engine's `View`
  less the fields no sim player reads: `Rules::agent_view`) and `apply(action)`. Sim players
  may read the content tables and the config directly (Matt, 2026-11-30; rulings/sim-players.md).
  The planner under the author also reads the session (`Player::session()`: rules,
  config, state). The other rungs read the view alone. Every player acts only through
  `apply`.
- **Game time only.** A player acts at a look, then says how many ticks to skip to its next
  (`Agent::next_look`, below): no speed or attention setting touches a game. Real time is a
  human model's projection afterwards ([principles.md](principles.md#players-and-human-models)).
- **Deterministic.** Same seed, config and agent give the same game, on any thread
  count. An agent's randomness is its own stream (`hh_core::rng::Stream`, keyed by the game
  seed and `agent:<kind>`); agents use integers and `Fx`, never floats, so a decision can't
  differ between native and wasm. Every game's record is replayed and must reach its state.
- **Spec syntax:** `[name=]kind[:knob=value,...]`, integer knobs (but `handsoff`'s native
  `loadout=<path>`, docs/experiments.md); a name labels a player
  (`casual=author:min_gap=110`); an unknown knob is an error.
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

Research (the expert's): the planner's pick (handsoff inherits it), never
`agents::NEVER_BUY`.

## The builder (`builder.rs`)

The `greedy` fixture's play (the author uses only its purchase helpers). A scored build order. Each unlocked
building scores its base weight (`WEIGHTS`: Data Center first; Storage Depot and Battery
none, bought only when a price needs them, below) times its keep percent per copy owned (per
building in `WEIGHTS`; `decay` sets one for all; only a signal below lifts a Refinery over
the Data Center chain), then:

- 0 if every product sits at its cap (no more of a capped pile);
- +`starved`% for the maker of an input some building is starved of (Solar Panel for energy);
- +`starved`% for the first Launch Pad while a tradeable good sits at its cap.

The best is then **resolved** to what it needs first, a few steps deep: an energy user that
would leave less than `reserve` spare energy a day (content rates of owned buildings, paused
ones counted as running) gives way to a Solar Panel; a price past a cap gives way to a Storage
Depot (a Battery for energy). Land is bought first when short and credits cover it and the
price. The author reads none of this: it buys the planner's pick through `try_buy`, and at
sparse looks (`horizon`, its gap past `hand_gap`) buys land once credits cover the land alone
(`buy_land_for`, 171).

Every player (random, greedy, the author and those built on it) has one fixed hand on pads:
a pad with No cargo, or a first pad on another good (empty, or its cargo fits back in the
stockpile), carries the first good a pad may carry now (`pad_goods`: Titanium during 1.2,
then He-3; `agents::pick_cargo`, each look; the golden script re-points every empty pad
likewise). Until Launch Full Pads opens (1.3), every player hand-launches a full pad or one
holding a `launch_cargo` quest's amount (`agents::hand_launch`; so 1.3, a full pad of He-3,
always needs a Refinery and a hand look), and a pad it empties takes
its cargo pick in the same look (else the standing cycle reloads the old good). The hands-off loadout
sets `set pads he3 up to 1`.

## The generalist (`generalist.rs`)

The default player (Matt, 2026-12-03; 221; [rulings/sim-players.md](rulings/sim-players.md)):
casual, medium and skilled are it at other looks. Heuristic: nothing searched or stored.
Its **objective** is the main quest's next
step read from the quest's condition (a building, a cargo, trade credits, a rank, a
project). At each look:

- **Builds**, the first that applies (the full order: the module doc of
  `generalist.rs`): the quest's building; the bottleneck's cheapest maker (a resource
  consumed faster than made, the worst first: starve nothing); a building that raises
  boredom's cap once boredom is past half of it; the objective's line (a pad and its good's
  maker for a cargo; for a rank, processors and labs while its Fund research is locked;
  for a project, a second processor); the export line (not under a rank or a project,
  a table rule); pads and makers that keep goods moving; then *a bit of everything*,
  the useful building of fastest payback (under a rank, only within `payback` days; none
  under a project, nor the boredom-cap building). Each target is resolved to what it needs first (energy, storage, a maker
  over buying an input not made past what is eaten).
- **Research:** cheap research first, then the objective's (a rank's Fund research), then
  the table's, then the cheapest. While a rank is funded, no science is bought with credits.
- **Programs:** loads for the goods on hand, a launch; buys of what the target is short
  (science last); the best credit command, then the table's Introspect. For a rank, Fund takes `fund_share` percent of
  the processors, paused while it saves for a processor.
- **Projects:** the table's project while open (Fund waits) takes the excess, its credits
  ahead of every building's; else the objective's, past what its target needs.
- **Cortex:** points along the table's path; a Theorem when Axioms allow.
- **Retires** when nothing has moved (buildings, research, projects, scores, science) for
  `stale_days`; labs and Fund move those most looks, so boredom ends most runs.

**Special cases** (`generalist/cases.rs`; it names no building, command or research
elsewhere; `hh-sim agents` prints the table, each row with its why). Rows copied from the
expert (222) are behaviours, never its counts or days, and frozen: nothing regenerated per
rules revision (the players as a pair, [rulings/sim-players.md](rulings/sim-players.md)).

**Readouts, not bars** (`hh-sim generalist`): per seed, the run and day of each Act 1 main
quest; per tier, the Telescope by run 5 (the bar, Matt) on how many seeds.

## The program author (`author.rs`)

The expert: the author with the planner under it, on its stored strategies
(`agents::expert`). Its target, programs, research and projects are in
[author.md](author.md).

## When it looks

Every player looks when a decision is useful; how often is a knob. After acting, the author
reads, from the view alone, the ticks until: its target is affordable (credits at this run's
income a day between its last two looks; other costs at the view's `per_day`); the next
research it wants is affordable; boredom reaches `dream_at`; the pad's cooldown ends; a stale
run would retire. The soonest not already true is its gap, clamped to
`min_gap`..`max_gap`; `max_gap` covers what it can't foresee (events, demand, stalls). Greedy
waits for its target or `max_gap`; random looks every `every` ticks; a forced retirement wakes
any player. Looks are sparse past `hand_gap`; the casual player (its long `min_gap`) writes the standing cycle.

**The hands-off player** (`handsoff.rs`): its programs are data,
`configs/sim/handsoff_loadout.txt` (the form: `agents/loadout.rs`; its tabs: the file's
header), replaced when the rules or the best loadout change (then re-pin `HANDSOFF_PIN`).
Each reset it loads the tabs through the library and seats processors by its `seat` line.

## The planner (`planner/`)

A model of the economy read from content ([planner.md](planner.md)), under the author (189;
under every author since 200: what to build and research is the model's, on a strategy
searched offline, [strategies.md](strategies.md), or with none stored the model's own
defaults; no rollouts, 197). 188's standalone
`planner` player is gone; its model stays. That page also holds the reference opening.

**For Act 2 the player would need** (not built; planner.md, *Beyond Act 1*): each
adversary's pressure as a state it forecasts (rival crews triple land's price); the run's
days left from the timeline's calendar and the swarm's clock, not boredom alone; a value
for what a run leaves across a reset (Earth techs, the vault) in the search's career score
(200 scores Act 1's runs); the later acts' quest conditions in its goal walk.

## Adding a rung

A rung is a module under `agents/` implementing `Agent` (`act`, `next_look`, and `note` for traces),
named in `agents::build` and `RUNGS`. A test plays it in a small grid (`tests/cli.rs`).
