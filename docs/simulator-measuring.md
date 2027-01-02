# Simulator: measuring play

How `hh-sim` measures balance and pacing: the reading commands, the accelerators, ideology
parity, grid reads and seeds. Split from [simulator.md](simulator.md) in 345; `$S` is that
page's `cargo run -q --release -p hh-sim --`.

## Measuring play

The simulator measures balance and pacing: sim players ([agents.md](agents.md)) play whole
careers in game time, against the targets in [principles.md](principles.md).

`$SK` below stands for a player's spec. A bare tier name is one (`skilled`, `strong`, `medium`,
`casual`, `simple`, `earth-first`, `own-ships`, `expert`: `agents::TIERS`, each timeline's ideology its objective's): skilled is `generalist:commit=1,plan=23`,
strong the same (369), medium with `plan=13` and `agents::MEDIUM_KNOBS`, casual with `plan=3`, `min_gap=45` and `agents::CASUAL_KNOBS`, the expert the author's spec (agents.md,
*Roster*). Generalist beside expert on seed S: `trace --agents skilled --first-seed S
--retirements 3`, the same with `expert`; then `--economy --every 50` or `--at T` where they part.

**The fleet by who made it** (307; three parts since 601; `timelines`, each timeline's `fleet`, and `farm_pair.py`'s
`strength:` rows). They sum to `strength`:

- `own_strength`: the player's own ships (Ships and AEGIS project completions), as strong as they stand in the fleet;
- `yards_strength`: Earth's yards had the player done nothing (their ships at the yards' base output and ship tech 1;
  Earth Tech's ship-type unlocks count here);
- `added_strength`: what launches, Drydocks and Earth Tech added to the yards, and what the player's ships fill of their mix.

`units_player` and `units_yard` are each side's ships before the color mix. Before 600 the record was read once
more after wave 1, so in older reads a timeline that beat wave 1 and then fell holds only what that wave left.

**ATLAS's actions** (601, each timeline's `atlas.choices`, by kind: those paid anything, then those not): how many, the Insight asked and
paid, and what the player reckoned they would cost against their price in credits ([generalist-insight.md](generalist-insight.md)).
`atlas.introspect_days` are the days Introspect was open: its runs over them are the processors on it.

**Ready-made measures.** `python scripts/farm_pair.py BASE=F ARM=F` pairs two farmed `timelines --json` reads, timeline by
timeline: credits, launches, run lengths (`days a run`, and `last run, days`, the one the arrival cuts), Dream, Gardens, the fleet, the alert
bar, Earth Tech, science, Insight, ATLAS, waves. All of them: `MEASURES` in the script; `--keys` with a word none holds prints every
name. A new number goes there, not in an item's own script.

**Every field of a timeline** (`timelines --json`, each record of `falls`): `timelines::Fall`
(`crates/hh-sim/src/timelines.rs`; each field's comment says what it holds): `end` (the state's `TimelineEnd`:
battles, chronicle, records), `done` (every quest, but only some projects: below), `launches`, `spent`, `fleet`, `earth_tech`, `science`, `market`, `cortex`,
`ship_funding`, `projects_paid`, `projects_excess` (613: its part from excess production) and more.

**A timeline's Insight** (597), in the same record: `end.insight` is what was made and kept, after ATLAS's share and
without the carry or any grant; `end.insight_start` the carry it began with (absent at 0), `cortex.start_insight` the next
timeline's; `atlas.paid` what he took; `atlas.insight_gained` every rise in the stock, grants too, plus what he took;
`market.command_runs.introspect` the times Introspect ran, which over `atlas.introspect_days` is the processors on it.

**When a thing was done** (613): `end.chronicle.pins[]` is `{at: {day}, kind, id}`, `day` the calendar day counted from 2100's
first (so no timeline's first day is 0: `timeline::first_day`); a pin with `at.act1` counts Act 1's own days.
`done` has every quest, but of the projects only `TRACKED_PROJECTS` and `REPEATED` (`timelines.rs`), by year; the pins have every quest, project,
research and Earth Tech row and each scout wave. One exception: the quest a win completes (Silence the Resonator) is pinned in the next
timeline's record, so read it from `done` (before 669 `done` gave it the next timeline's first year).

**What Focus gave a track** (447, `timelines --json` without `--lean`): each timeline's
`falls[].earth_tech.focused`, by track, up to the arrival, gaps included; `tracks` beside it has
the rows and points and `made` what the player sent. Side by side over farmed arms, with the
year each row was reached: `python experiments/results/447_earth_x10_consequences/read.py
BASE.jsonl ARM.jsonl ... [--years] [--by-timeline]`.

**Where the science goes** (498, `timelines --json` without `--lean`): each timeline's
`falls[].science`: what the labs, Theorize and Buy Science (`bought`) made, what went to Earth Tech and
was paid for research, each item's runs and run days, and the full pad launches that eased boredom with
what they took off. As Markdown tables, with where the credits went:
`python experiments/results/498_sim_players_adapt_to_science/tables.py science,items,credits,launches FILE...`
(files named `<any>.<player>.<axis>.jsonl`: the tables label each by its name).

**What a timeline's credits bought** (519, the same lines): credits by project and by source, goods paid into
ships, buildings bought a run, launches and Earth Tech rows, a mean over timelines 2-4 (`--t`: each apart):
`python experiments/results/519_sim_players_adapt_to_new_rules/ships.py FILE...`.

```sh
$S ladder                                     # the ladder: experiments/ladder.json (times: experiments-costs.md)
$S ladder --agents $SK --humans mixed --seeds 8 --retirements 5   # any slice of it
$S experiment experiments/balance.json --out out/b   # any spec
$S summarize out/experiments/ladder/games.jsonl      # each game's runs, milestones, career (mid-read too)
$S compare --config-b configs/other.json      # two configs, paired on the same seeds
$S compare --set boredom.base_cap=500         # a param (or module.variant=name) against the base
$S balance                                    # the judge's missed targets, as balance: lines
$S trace --agents $SK --retirements 2         # one career (the first agent at --first-seed; --seeds 4,7 traces each seed named, in turn; --retirements at least 1): actions, notes (#), the career log, a table by run
$S trace --lines                              # ... and each day's program lines run, in queue order: "p1: 2 cloud_compute ran" is program 1's line 2 (its place, not a count)
$S trace --agents $SK --first-seed 2 --at 1500   # the state at a tick: what walls a run in
$S trace --economy --run 3 --every 50   # a run over time: stocks, rates, buys (each research named, 365), why
$S trace --agents $SK --refusals --run 3   # refused actions per run by kind (hh_core::action::Refusal) and action: why a player stalls
$S agents                                     # the rungs (agents.md, *Roster*)
$S speed                                      # native engine speed
node scripts/wasm-speed.mjs                   # the same in wasm (on web/src/wasm: build it with HH_WASM_PROFILE=release first)
$S params --write                             # docs/rules param tables from REGISTRY, costs.md from content (a test fails when stale)
$S playlog C:/Code/gdrive-sync/helium-hustle/playlogs/<career>.jsonl   # a human's career (--json: one line)
$S vs-human C:/Code/gdrive-sync/helium-hustle/playlogs/<career>.jsonl  # the sim players beside it
$S strategy read new --reference              # the expert on its searched strategies (strategies.md; `search` finds them)
$S accelerate --seed 3                        # debug: the autopilot (Accelerators)
```

**Act 2 in a trace:** a `trace` stops at its `--retirements` (Act 1 ends at the first); read
Act 2 with `handsfree --trace [--reference]` (`--knobs` for a generalist variant), `trace --at
T`, which plays to tick T whatever the retirements, or `trace --economy --timeline T` (raise
`--max-ticks` to reach it). `trace --player P --knobs K --seed S` names the player as
`timelines` does.

**A career.** At each look the player reads the view and acts, then says how many ticks to
skip to its next look (`Agent::next_look`, [agents.md](agents.md#when-it-looks)); a forced
retirement wakes it early. The career ends at the spec's `retirements` (or `max_ticks`). Results are ticks and **decisions** (looks that applied an
action). Real time is not part of play: a **human model** (`configs/sim/humans.json`,
[principles.md](principles.md#players-and-human-models)) maps a career's looks to real minutes
afterwards, so the same game reads under any model.

**Human play logs**: `playlog` (replay one, `--today` on today's rules) and `vs-human`
(the sim players beside it, the human floor): [simulator-humans.md](simulator-humans.md).

### Accelerators

Debug only, one bot (`live::Seat`) with its drivers. The **autopilot** (`autopilot.rs`; in the page, Set current quest's player, and the browser scripts' with its
default boost through `window.hhDebug`, [rules](rules/cheats.md)) plays on toward the **next milestone**, the **next
main-quest step**, **everything** or a main quest made **current** (steps: `configs/sim/milestones.json` and the `story`
events not `never`); its drivers (`DEFAULT_AGENT`) switch after a long stall. The first is
the **side driver** (`side:<author knobs>`, `agents/side.rs`, 206): the expert with a
layer that, each look, pursues the first open side quest (the view's) or milestone it knows
(a building owned, research, commands used, a research count, a rank on every axis),
following each row's requirements; it pauses the pads that ship a wanted
command's missing input.
After a timeline's end it funds again the global
projects no main quest asks for; the autopilot's alone, never a tier or a read
(`SIDE_DEBUG=1` prints its note). `accelerate` prints each step with its driver (`d2`) and
`side` for a side step, to stdout either way, exiting 1 when a step is missed. A boost or
autopilot marks the career `accelerated`, a speed past 200x its log: `playlog` says so,
`vs-human` refuses it (`--include-accelerated`), the autopilot's days count as jumped.
`accelerate` plays a fresh career natively. The **live autoplayer** (`live.rs`; web:
`store.ts`, `ui/Autoplay.tsx`) plays the page's game at its speed (`live::spec`: player and
ideology to a plan), marking nothing `accelerated`. Its moves are `by: "autoplayer"`;
`vs-human --skilled` reads the human from after its last move or switch-off
(`Log::human_from`; a checkpoint log's `human_from_tick`, plus the record's catch-up tick):
goals before go unjudged. Plain `vs-human` refuses such a log (`--include-autoplayer`).

### Ideology parity

**`axes`** (130) plays one committed player per axis at each skill:
*skilled*, the generalist committed to the axis (`agents::skilled`, 221; `--knobs k=v,...`
adds its knobs, `generalist::KNOBS`) from a new game; *medium*, the same
player less what medium does not know to do (`agents::medium`, 433) from a new game with
Blueprint Archive, Lunar Cartography and Foundation Grant completed (`--fresh`: a new
game). Each career
stops when this run's rank on its axis first reaches 5 (Friends in High Places) or after
`--runs` runs; it prints the run and day, the projects done by then, and per run its days
(`f` forced), best axis score as % of the rank-5 score, Supply Line's and Fund's days, each
project completed that run with its day (`ba@1012`) and the global projects done at its end;
then a *Parity bars* table: each axis's result against the ideology-parity ruling's bars
(rulings/sim.md), so a weak or broken axis shows as a number. It plays through
`career::drive` (a `Watch` per caller). `--seeds`, `--first-seed`, `--skills`, `--axes`,
`--set`, `--threads` (`hh-sim::pool`: the same games on any thread count).

### Grid reads

The grid options, specs, output, the career-log format, every measure, what a read costs and
recipes for reads against another revision: [experiments.md](experiments.md).

### Seeds

The **seed ledger** (fresh seeds for a read that must not be tuned on, the spent ranges
and the dev seeds): [seeds.md](seeds.md), read and moved by `python scripts/seeds.py`.

## A late row

`late-row --row ROW --building B` (277) plays to timeline `--timeline` (2)'s start, grants
Earth Tech row (or pick part) ROW by the `EarthTechRow` cheat, then plays `--days` twice from
there, B allowed and barred (the `bar` knob), and prints credits, copies, Earth Tech made and
fleet strength per side: a late row judged without reaching it. Driver:
`experiments/results/277_balance_economy_dec5_content/late_rows.py`.

## A steady seller

`market` (528): what a steady seller's launches pay, for price tuning, a row for each
combination of the lists given: `$S market --goods he3 --launches 46 --days 2395 --engines 0,2,4
--promotes 0,2 --credit-factor 1.25 --set speculators.engine_removal=0.5`. `--rate R` is full launches a
day instead of a count. It prints the credits, those with no speculators, the share kept, and
mean demand over the days and at the launches, through the engine's own rules and no others: no
boredom, buildings or purchases, launches the only credits. About 0.3 s a row.
`--batch N` holds due launches until N wait, then sends N on one day; `--hold-at X` starts a batch only at
demand X or more (576). `Most waiting` is the pads that takes; what still waits on the last day is never
sold. Neither a launch's fuel and energy nor Promote's own costs are taken off.
