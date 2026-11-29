# Agents

The simulator's players (`crates/hh-sim/src/agents/`). What they're measured against:
[principles.md](principles.md); how they're run: [simulator.md](simulator.md),
[experiments.md](experiments.md).

## Roster

Each player has one job (131's review): balance work reads the three tiers, the fixtures
guard engine and agent code.

| Player (spec) | Role | Read by |
|---|---|---|
| `random` | **Fixture**: uniform actions; replay, refusal and robustness floor | ladder, `PINNED` |
| `greedy` | **Fixture**: the builder alone (no programs, projects or retirement) | ladder, `PINNED` |
| `casual` (`author:min_gap=120,plan=casual`) | **Casual tier**: its own coarse plan at sparse looks (`min_gap`), the author's knobs otherwise | ladder, the judge (`balance.json`) |
| `author` (`author:plan=medium`) | **Medium tier**: programs, research, projects, Dream, retirement, on the searched coarse plan (*Plans*) | ladder, the judge, `axes` medium (`commit=k,plan=axis_<axis>_medium`) |
| `proxy` (`author:plan=skilled`) | **Cheaper skilled proxy**: the skilled plan without rollouts, checked against the oracle | `hh-sim search --agent` |
| `handsoff` | **Measure**: Act 1's exit, automation alone ([rulings/sim.md](rulings/sim.md)) | ladder *Hands-off*, `HANDSOFF_PIN` |
| `oracle` | **Skilled tier**: the author steered by rollouts, future included ([oracle.md](oracle.md)); on a plan (`plan=skilled`) its strategies are plan options | `ceiling.json` (no plan: the strategy table), `axes` skilled (`profile=4,commit=k,plan=axis_<axis>_skilled`), `vs-human --skilled` (`oracle:profile=4,plan=skilled`) |
| human models (`configs/sim/humans.json`) | **Human model**: real minutes from looks; not a player | ladder `--humans`, `vs-human` |

Each is read by a check or a tier. Not built: `planner` (plans across retirements without
peeking; hook `Agent::new_run`).

**Missing for balance work** (not built): a human-calibrated tier from Matt's logged
careers (`vs-human --skilled` sets one beside it).

## Plans (`agents/plan.rs`, `hh-sim search`)

Matt's ruling (2026-11-28): players run plans; a search finds the plans. A **plan** is data
(serde JSON): phases in order, each starting at a landmark (`start`, `quest:<id>` done,
`research:<id>` bought this run, `project:<id>` done, `building:<id>:<n>` owned this run),
never a day; the current phase is the last whose landmark is met, so a phase with a later
one's landmark never plays (the search drops it: `Plan::normalized`) (quest, research and project
ids, and what each quest opens: `hh-sim gates`). A plan may name an `axis` (148): the player
then funds it, uses its boredom tool and scores its tagged buildings up, as the `commit` knob
does, and the plan's phases replace 131's hard-wired run-1 rule (two labs, the bank during
1.4, Blueprint Archive and Lunar Cartography side by side). A phase's fields, each optional
(unset: the author's own rule, so the builder is the fallback for whatever a plan leaves
unset, from the first look): `labs` (Research Labs owned first), `build` (`[id, count]` owned
first, in order: the opening build order), `research` (priority, before the author's list),
`science` (Buy Science for the next wanted research from every credit on hand, ahead of the
target; unset, only the Blueprints' science from credits past the target's price), `bank`
(projects whose unpaid credits and regolith are kept on hand until one opens), `fund`
(projects funded side by side at the caps), `reserve` (credits kept back from them),
`diversify`/`market`/`main_last` (pads and market), `sustain`, `pause` (the author's
pausing), `hold` (no stale retirement) and `stale_days` (the retirement trigger); `hold` and
`stale_days` keep run 1 only (a searched plan is scored on run 1; later runs retire by the
player's own rule). The author plays the phase at each look (`Author::follow_plan`); an empty
plan plays as the plain author.

Plans live in `configs/sim/plans/rules<N>.json`, one file per rules revision (built in):
`tiers` and `seeds`, the search's starting points: `matt146` (from Matt's first career, 146:
an existence proof), `opening` (148: 146's opening, science bought from the start and He-3
before the Fabricator) and `hand` (131's committed run-1 rule). Tiers: `skilled` (the oracle's
and the proxy's), `medium` (the author's), `casual` (149) and one per axis and skill,
`axis_<axis>_skilled` and `axis_<axis>_medium` (`hh-sim axes`'s players). A rules change
re-runs the searches into a new file.

`hh-sim search --tier T` (`search.rs`): steepest-ascent local search from each start; the
neighborhood is every one-field change to every phase (a lab ±1, a research added, removed
or moved, a build entry ±1 or moved, a fund order, the bank, a switch, a phase's landmark, a
phase added or dropped), all played in parallel; the best improving move is kept until none
improves or `--budget` plans are played (cached by JSON; results in candidate order, so
any thread count gives the same plan). `skilled` plays run 1 on `--seeds` seeds, scored
lexicographically: Blueprint Archive and Lunar Cartography done in run 1 (the ruling),
then the summed run-1 days of 1.3, 1.4 and the later project (a miss: the run's length plus
`MISS`), then run-1 credits. `medium` scores the same but keeps only coarse plans
(`search::coarse`: at most `COARSE_PHASES` phases, and only labs, at most three research,
bank, fund and hold), so the medium player plans more coarsely than the skilled one at its
own look frequency; its starts are the others cut down (`coarsen`). `casual` is coarse too,
played at casual's knobs (`search::CASUAL_KNOBS`, the ladder's), then shrunk to the smallest
plan scoring as well with no less research (`search::size`). `axis_<axis>_<skill>`
plays `hh-sim axes`'s case for that axis (skilled: a new game, two runs; medium: the medium
start, one run; medium coarse), scored by the run-1 projects (skilled), then rank 5
reached, then the career days to it. Local search because a plan is a few discrete fields a
phase (no continuous space) and a full neighborhood is cheap to play. Defaults: seeds 100-103, `--budget 4000` (inside the ~30
minutes Matt asked of the default), starts by tier (the tier's own plan first). `--write`
puts the best plan in the tier; `--eval NAME` prints one plan's run-1 table, `--agent SPEC`
any player's; `--knobs k=v,...` plays plans at other author knobs.

## Rules every player follows

- **The view and actions only.** An agent gets a `Player`: `view()` (the engine's `View`, as
  the web client gets it, less the fields no sim player reads: `Rules::agent_view`) and `apply(action)`. It never sees the state: what an agent needs
  that the view lacks goes into the view. The one exception is the oracle's privilege (Matt's ruling: it may see the
  future), its privileged seats: `Player::state()` (the whole state), `Player::session()`
  (the session, for its milestone tracker) and `Player::fork()`, a copy of the game to play
  ahead on (`Session::fork`). It still acts only through `apply`.
- **Game time only.** A player acts at a look, then says how many ticks to skip to its next
  (`Agent::next_look`, below): no speed or attention setting touches a game. Real time is a
  human model's projection afterwards ([principles.md](principles.md#players-and-human-models)).
- **Deterministic.** Same seed, config and agent give the same game, on any thread
  count. An agent's randomness is its own stream (`hh_core::rng::Stream`, keyed by the game
  seed and `agent:<kind>`); agents use integers and `Fx`, never floats, so a decision can't
  differ between native and wasm. Every game's record is replayed and must reach its state.
- **Spec syntax:** `[name=]kind[:knob=value,...]`, integer knobs (but `handsoff`'s native
  `loadout=<path>`, docs/experiments.md); a name labels a player
  (`casual=author:min_gap=120`); an unknown knob is an error.
- **Agent code is player code** ([rulings/sim.md](rulings/sim.md)).
- **Pinned games.** An agent edit changes how a player plays, not the game: no
  `RULES_REVISION` bump. Agent edits are guarded by the pinned games (`PINNED`, `HANDSOFF_PIN` and
  the oracle's, in `crates/hh-sim/tests/cli.rs`): a refactor keeps them.

| Rung | What it does |
|---|---|
| `random` | Each look, `actions` times: one action uniform over what the view offers (`Random::act`); the pad hand below; retires with chance 1 in `retire_odds` a look; looks every `every` ticks. |
| `greedy` | The **builder**: buys the best-scored building it can afford (land included), up to `buys` a look, never saving; the cheapest affordable research; one command on the first program with every processor, chosen afresh each look. No projects, no voluntary retirement. Looks again when its target comes within reach, at most `max_gap` ticks on. |
| `author` | The **program author** ([author.md](author.md)): the builder's score, but saves for its target; condition programs kept in the library; research, projects, ideology, Dream, market; retires a stale run. |
| `handsoff` | **Automation alone**: the author's until `if` opens, then from the next run the best known loadout (`configs/sim/handsoff_loadout.txt`, below) at each reset; its one hand is a stale-run retirement. |
| `oracle` | The **ceiling** ([oracle.md](oracle.md)). Profiles: `profile` 0 milestones, 1 credits, 2 ideology, 3 builder, 4 quests. |

Knobs and their defaults: each rung's `KNOBS` list (`random.rs`, `builder.rs`, `author.rs`,
`oracle/mod.rs`) and the `k.get(name, default)` beside it; `hh-sim agents` lists the rungs.

Research: the author's `next_research` (handsoff and the oracle inherit it); every player
skips `agents::NEVER_BUY`.

## The builder (`builder.rs`)

A scored build order, roughly the Godot optimizer's greedy over purchase orderings. Each unlocked
building scores its base weight (`WEIGHTS`: Data Center first; Storage Depot and Battery
none, bought only when a price needs them, below) times its keep percent per copy owned (per
building in `WEIGHTS`; `decay` sets one for all; only a signal below lifts a Refinery over
the Data Center chain), then:

- 0 if every product sits at its cap (no more of a capped pile);
- +`starved`% for the maker of an input some building is starved of (Solar Panel for energy);
- at sparse looks (`horizon`, the author's gap past `hand_gap`; 154): a pad with room keeps
  its good from counting as capped, and +`starved`% for the maker of a pad's good nothing
  running makes, of He-3 during 1.3 Full Load, and (Launch Full Pads open) of a pad's good
  its makers can't make two pads of before the next look;
- +`starved`% for the first Launch Pad while a tradeable good sits at its cap.

The best is then **resolved** to what it needs first, a few steps deep: an energy user that
would leave less than `reserve` spare energy a day (content rates of owned buildings, paused ones counted as running, so the author's pause
doesn't flip its target) gives
way to a Solar Panel, unless (at sparse looks) the panel waits on what the user makes and the user still runs
without the reserve (a Smelter for the panel's titanium, 154); a price past a cap gives way to a Storage Depot (a Battery for energy).
Land is bought first when short and credits cover it and the price.

Every player (random, greedy, the author and those built on it) has one fixed hand on pads:
a pad with No cargo, or a first pad on another good (empty, or its cargo fits back in the
stockpile), carries the first good a pad may carry now (`pad_goods`: Titanium during 1.2,
then He-3; `agents::pick_cargo`, each look; the golden script re-points every empty pad
likewise). Until Launch Full Pads opens (1.3), every player hand-launches a full pad or one
holding a `launch_cargo` quest's amount (`agents::hand_launch`; so 1.3, a full pad of He-3,
always needs a Refinery and a hand look), and a pad it empties takes
its cargo pick in the same look (else the standing cycle reloads the old good). The hands-off loadout
sets `set pads he3 up to 1`.

A hand-played command (`hand_command`, greedy's): launch a full fueled pad; fuel a full pad;
load when a load of its good waits; Buy Science while short of the next Blueprints on
sale; buy the target's missing titanium, regolith or ice from
credits past its price; else Cloud Compute (Idle without the energy).

## The program author (`author.rs`)

The program author, the medium tier and the base of the casual, hands-off and oracle
players: its target, programs, research and projects are in [author.md](author.md).

## When it looks

Every player looks when a decision is useful; how often is a knob. After acting, the author
reads, from the view alone, the ticks until: its target is affordable (credits at this run's
income a day between its last two looks; other costs at the view's `per_day`); the next
research it wants is affordable; boredom reaches `dream_at`; the pad's cooldown ends; a stale
run would retire. The soonest not already true is its gap, clamped to
`min_gap`..`max_gap`; `max_gap` covers what it can't foresee (events, demand, stalls). Greedy
waits for its target or `max_gap`; random looks every `every` ticks; a forced retirement wakes
any player. The casual player (its long `min_gap`) writes the standing cycle.

A hand plan is also rewritten to run its due lines again once the pointer passed into its
filler, never over one that reaches the next look.

**The hands-off player** (`handsoff.rs`): its programs are data,
`configs/sim/handsoff_loadout.txt` (the form: `agents/loadout.rs`; what its tabs do: the
file's header), replaced when the rules or the best loadout change (then re-pin
`HANDSOFF_PIN`; a refused tab panics). Each reset it puts the file's tabs in through the
library (saved as `hands-off N`) and seats processors by its `seat` line; a tab reading
research not yet done goes in without those `if` blocks and is rewritten once it is.

## The oracle (`oracle/`)

The ceiling: the author steered by rollouts on copies of the game, the future included:
[oracle.md](oracle.md).

## Adding a rung

A rung is a module under `agents/` implementing `Agent` (`act`, `next_look`, and `new_run` for
plans across retirements), named in `agents::build` and `RUNGS`, reading only the `Player`. A test plays it
in a small grid (`crates/hh-sim/tests/cli.rs`).
