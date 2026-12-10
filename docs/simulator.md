# Simulator

`hh-sim`, the native command line. Run from the repo root (paths are relative to it).

```sh
S="cargo run -q --release -p hh-sim --"
$S run --seed 1 --ticks 1700 --policy script            # the scripted opening: 1,700 days of Act 1's one run
$S run --scenario rich --ticks 100 --policy greedy      # from a named starting state
$S run --scenario-file my.json --ticks 50               # from any scenario file
$S run --seed 5 --ticks 1000 --json                     # machine-readable, with the full state (--save out/r.json: the record)
$S replay out/r.json                                    # rebuild and check records (--summary: the end state)
$S objectives reference/scenarios/run1_fresh.json      # a Godot optimizer scenario, scored
$S show                                                 # resolved config, hashes, revision
$S scenarios                                            # the embedded scenarios
$S gates                                                # what each quest opens, from the content
$S golden                                               # the golden game's fingerprint and hashes
$S battle fleet --industry 10.5 --days 10950 --seed 1   # the fleet two factors build (ui/battle.md); also arrival
$S timelines --seed 11 --timelines 3                    # a career through N falls (--json)
```

`timelines` plays a live player from a new game until N timelines have ended. Each end (a
fall, or a win after the arrival's third wave) prints its years, runs, credits earned and
investment per axis, a line per arrival wave (outcome, ships left, ticks, fingerprint), the
fleet's ships and strength estimate at the arrival, the records after it, and (258) a `done:`
line: the year each quest of Act 2 on (chain and side, by content's beats), the Artificial
Cognition project and (291) each rank-5 ideology project completed. What it costs: [experiments-costs.md](experiments-costs.md).
`--earth-tech P,N` sets the funnel and ticks itself, and the generalist then leaves them
alone (`et=0`, 272). `--knobs k=v,...` (273) adds the player's knobs after the tier's and
`--earth-tech`'s (a later one wins; the generalist's, `generalist::KNOBS`), so an A/B variant
needs no env switch; an unknown knob is a usage error. What the player moves at the arrival (272's read): Fringe's rows (each
cuts the swarm's intel), shipyard output's level through the alert level (the Nationalist's rank
adds to it a day) and Aerospace's ship rows; fleet strength otherwise follows the calendar.
Each fall's JSON has `spent` (277): per building, copies bought that timeline, their credits
and their whole price in credits' worth (other costs at the generalist's unit prices), for a
spending share; Act 2's beats are in `end.chronicle.pins` (every milestone: Earth Tech rows
reached, quests, scout waves, research, projects), by calendar day: a retirement's gap moves
the calendar with no ticks played. Timeline 1's `ticks` start at the reveal, so a `trace` of
the same career needs Act 1's ticks added to its `--max-ticks`.

`late-row --row ROW --building B` (277) plays to timeline `--timeline` (2)'s start, grants
Earth Tech row (or pick part) ROW by the `EarthTechRow` cheat, then plays `--days` twice from
there, B allowed and barred (the `bar` knob), and prints credits, copies, Earth Tech made and
fleet strength per side: a late row judged without reaching it. Driver:
`experiments/results/277_balance_economy_dec5_content/late_rows.py`.

`battle arrival`: fleets through the arrival's waves by its rules (rank fixed, nothing built
between; `--config` a trial config; `--per-wave` each type's ships left after each wave). On
one thread an arrival of 200 ships takes ~0.07 s, of 1,000 ~0.2 s (262). Drivers: `scripts/shipcal/`.

Each command refuses an option it doesn't read (`hh-sim help` lists each one's; `battle` and
`timelines` keep theirs in `hh-sim <command> help`); a config, milestones, human-models or
play-log file that won't load prints its cause alone (exit 2). Documented elsewhere: `checkpoints`
([checkpoints.md](checkpoints.md)), `generalist` ([generalist.md](generalist.md)), `handsfree`
([handsfree.md](handsfree.md)) and `farm` ([farming.md](farming.md)).

**A read of many careers farms** (308): `farm-seeds 1 6 out/<item>/r.jsonl handsfree
--timelines 8`, then `hh-sim farm --table out/<item>/r.jsonl` prints the local run's table,
less its wall times.
`timelines` reads farm the same way; candidate files go under `experiments/results/<item>/farm/`,
committed first. The recipe, the records and the file tree: [farming.md](farming.md).

## Measuring play

The simulator measures balance and pacing: sim players ([agents.md](agents.md)) play whole
careers in game time, against the targets in [principles.md](principles.md).

`$SK` below stands for a player's spec. A bare tier name is one (`skilled`, `medium`,
`casual`, `expert`: `agents::TIERS`, on the Nationalist): skilled is `generalist:commit=1`,
medium and casual the same plus `min_gap=`, the expert the author's spec (agents.md,
*Roster*). Generalist beside expert on seed S: `trace --agents skilled --first-seed S
--retirements 3`, the same with `expert`; then `--economy --every 50` or `--at T` where they part.

**The player's own fleet** (307, `timelines`, each timeline's `fleet`): `player_made` is the
fleet at the arrival less Earth's own (its yards' ships at the yards' base output, before the
launch factor and Earth Tech multiply it, at ship tech 1). The player's ships (Ships and AEGIS project
completions × their kind's strength) and what shipments and Earth Tech add to the yards
count as the player's; the bonus ship and Earth Tech's ship-type unlocks count as Earth's.

```sh
$S ladder                                     # the ladder: experiments/ladder.json (times: experiments-costs.md)
$S ladder --agents $SK --humans mixed --seeds 8 --retirements 5   # any slice of it
$S experiment experiments/balance.json --out out/b   # any spec
$S summarize out/experiments/ladder/games.jsonl      # each game's runs, milestones, career (mid-read too)
$S compare --config-b configs/other.json      # two configs, paired on the same seeds
$S compare --set boredom.base_cap=500         # a param (or module.variant=name) against the base
$S balance                                    # the judge's missed targets, as balance: lines
$S trace --agents $SK --retirements 2         # one career (the first agent at --first-seed; --seeds 4,7 traces each seed named, in turn; --retirements at least 1): actions, notes (#), the career log, a table by run
$S trace --lines                              # ... and each day's program lines run, in queue order
$S trace --agents $SK --first-seed 2 --at 1500   # the state at a tick: what walls a run in
$S trace --economy --run 3 --every 50   # a run over time: stocks, rates, buys, why
$S trace --agents $SK --refusals --run 3   # refused actions per run by kind (hh_core::action::Refusal) and action: why a player stalls
$S agents                                     # the rungs (agents.md, *Roster*)
$S speed                                      # native engine speed
node scripts/wasm-speed.mjs                   # the same in wasm (on web/src/wasm)
$S params --write                             # docs/rules param tables from REGISTRY (a test fails when stale)
$S playlog C:/Code/gdrive-sync/helium-hustle/playlogs/<career>.jsonl   # a human's career (--json: one line)
$S vs-human C:/Code/gdrive-sync/helium-hustle/playlogs/<career>.jsonl  # the sim players beside it
$S strategy read new --reference              # the expert on its searched strategies (strategies.md; `search` finds them)
$S accelerate --seed 3                        # debug: the autopilot (Accelerators)
```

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
the expert on the Nationalist (288: first, it plays Act 1's one run through), the second
the **side driver** (`side:<author knobs>`, `agents/side.rs`, 206): the expert with a
layer that, each look, pursues the first open side quest (the view's) or milestone it knows
(a building owned, research, commands used, a research count, a rank on every axis, one
launch's credits), following each row's requirements; it pauses the pads that ship a wanted
command's missing input, and fills the last pad with the good worth most a unit until its
payout reaches a wanted launch (207). After a timeline's end funds again the global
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
player at medium's sparser looks (`agents::medium`, 200) from a new game with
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

## `run` and `replay`

Options and defaults: the usage (`hh-sim --help`; with no command it prints as an error). `--save F` writes the game's
record (`hh-record/1`); `--json` prints one line: hashes, fingerprint, `replay_ok`, the state.

`run` prints the tick, run and day, each resource (amount, cap, next day's change), the
buildings owned, the career log (quests, achievements, projects, research, retirements),
the fingerprint and the replay check (the record replayed must equal the final state). Exit
codes: 0 ok, 1 a failed replay or record check, 2 bad arguments or a bad config.

`replay` prints each record's final tick and fingerprint, warns on another revision or a
differing fingerprint, and exits 1 on any warning or failure. `--summary` adds each end
state as `run` prints it (resources, buildings, the career log): the way to inspect a saved
mid-career state without a throwaway test.

## Policies

Policies live in `hh-core` (`driver.rs`) because the golden game and the wasm parity check
use one; the agents that measure play live here ([agents.md](agents.md)). Both read only the
view and act only through actions.

- **`idle`** (the default) does nothing.
- **`greedy`** buys every affordable building in content order (from a new game, nothing:
  no program runs, so nothing is earned); `greedy:every=N` tries every N ticks.
- **`script`** is a fixed Act 1 opening, one decision a day (`driver.rs`): its build order,
  the Blueprints and Regolith Processing research, pad cargo, Program A's command and, once
  program logic opens, a condition program. It never funds projects or retires voluntarily.

## `objectives`

Plays a Godot optimizer scenario file (`reference/scenarios/*.json`) with the script,
limited to its buildings and commands, until its end condition (boredom at the scenario's
threshold, the Godot run's end; Act 1 has no forced retirement, 288), a retirement or
`max_ticks`, and prints each
objective's tick against its window (`in`, `early`, `late`, `not hit`), the end condition
and the career log. Objective types: `building`, `resource`, `event` `shipment_complete`,
`boredom_N`. About 0.2 s.
