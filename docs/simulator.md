# Simulator

`hh-sim`, the native command line. Run from the repo root (paths are relative to it).

```sh
S="cargo run -q --release -p hh-sim --"
$S run --seed 1 --ticks 1700 --policy script            # the scripted opening, to a retirement
$S run --scenario rich --ticks 100 --policy greedy      # from a named starting state
$S run --scenario-file my.json --ticks 50               # from any scenario file
$S run --seed 5 --ticks 1000 --json                     # machine-readable, with the full state (--save out/r.json: the record)
$S replay out/r.json                                    # rebuild and check records (--summary: the end state)
$S objectives reference/scenarios/run1_fresh.json      # a Godot optimizer scenario, scored
$S show                                                 # resolved config, hashes, revision
$S scenarios                                            # the embedded scenarios
$S gates                                                # what each quest opens, from the content
$S golden                                               # the golden game's fingerprint and hashes
$S battle play --industry 10.5 --days 10950 --seed 1    # the space battle mock (ui/battle.md); also fleet, sweep
$S timelines --seed 11 --timelines 3                    # a career through N falls (--json)
```

`timelines` plays a live player from a new game until N timelines have ended. Each end (a
fall, or a win after the arrival's third wave) prints its years, runs, credits earned and
investment per axis, one line per arrival wave read from its record (outcome, ships left,
ticks, fingerprint), and the records after it. About 9 s for 3 timelines on one
thread (seed 11).

`battle arrival`: fleets through the arrival's waves by its rules (rank fixed, nothing built
between; `--config`: a trial config). 16 seeds of 200 ships ~1 s a thread, of
1,000 minutes. Drivers: 238's `calib.py`, `trial.py`, `pipeline.py`.

Each command refuses an option it doesn't read (`hh-sim help` lists each one's).

## Measuring play

The simulator measures balance and pacing: sim players ([agents.md](agents.md)) play whole
careers in game time, against the targets in [principles.md](principles.md).

`$SK` below stands for a player's spec. A bare tier name is one (`skilled`, `medium`,
`casual`, `expert`: `agents::TIERS`, on the Nationalist): skilled is `generalist:commit=1`,
medium and casual the same plus `min_gap=`, the expert the author's spec (agents.md,
*Roster*). Generalist beside expert on seed S: `trace --agents skilled --first-seed S
--retirements 3`, the same with `expert`; then `--economy --every 50` or `--at T` where they part.

```sh
$S ladder                                     # the ladder: experiments/ladder.json (times: experiments.md, *Costs*)
$S ladder --agents $SK --humans mixed --seeds 8 --retirements 5   # any slice of it
$S experiment experiments/balance.json --out out/b   # any spec
$S summarize out/experiments/ladder/games.jsonl      # each game's runs, milestones, career (mid-read too)
$S compare --config-b configs/other.json      # two configs, paired on the same seeds
$S compare --set boredom.base_cap=500         # a param (or module.variant=name) against the base
$S balance                                    # the judge's missed targets, as balance: lines
$S trace --agents $SK --retirements 2         # one career (the first agent at --first-seed; --retirements at least 1): actions, notes (#), the career log, a table by run
$S trace --lines                              # ... and each day's program lines run, in queue order
$S trace --agents $SK --first-seed 2 --at 1500   # the state at a tick: what walls a run in
$S trace --economy --run 3 --every 50   # a run over time: stocks, rates, buys, why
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

**`playlog`** replays a web play log ([web/README.md](../web/README.md), *Play logs*) and
checks the fingerprint logged at its last tick (exit 1 on a mismatch). It measures the
career with a sim player's `Meter` (`career.rs`), so its tables are the ladder's for one
human row; its real time is
the log's wall clock (time with the page closed doesn't count). Then where the time went,
the replayed career log as `trace` prints it, each run's events, and the projects' progress
at the end. `--json` prints the career's `GameResult` with the time use.

### Against a human

**`vs-human LOG`** replays the log, plays each sim player (the ladder's, or `--agents`) on the
log's config, seed and scenario for as many ticks as the human played (`--ticks N` for more),
and prints them beside the human: ticks, retirements, each run's length, credits and
decisions (`+` marks the run under way), decisions and ticks a decision, buildings and
commands used; the milestones in career ticks and retirements; real time (the human's from
the log's clock, each player's under the ladder's human models or `--humans`), with minutes
a decision. Then the human against the **best player** (most milestones, then most credits
earned): buildings and commands only one side used, and where the human first parted from it,
matching the two build orders purchase by purchase, run by run (a purchase in a run's last
tick counts in the next run): first in **when** (the same building further apart than
`vs_human`'s bounds in `configs/sim/milestones.json`) and first in **what** (a different building, or one side
bought nothing), with each side's next five purchases. `--json`: one line, every row's
`GameResult` and the divergence. Exit 1 if the log doesn't replay to its fingerprint.
**`--skilled`** (131; from the record since 135) reads the log's **play record** instead
of replaying it, so it works on a log from any revision, beside the skilled player
(`agents::skilled`, Nationalist: [agents.md](agents.md)) on today's rules, the log's config
and seed, for as many ticks: each milestone's run and day, each main quest's completion and
research's first purchase (147: the record's `event` lines; the skilled career's actions
are played again under the same recorder, so both sides read alike), each global project's
first completion and the first, the first rank 5 this run (its axis), projects done and
credits a day by run. **Human floor** (Matt, 147; a warning, never gating): an `At/ahead`
column (`yes`: met at or before the human by run then day, or the human never did) on the
milestones, main quests and first project; a run-1 one the skilled player is behind on
prints `warning: human floor: ...` (`--json`: `human_floor`), and `warning_checks.py --human` runs it over every recorded, unaccelerated
log. The skilled side's play: `trace --agents skilled --first-seed <seed>` when
the log's config is the baseline's (146). Alone: no `--agents` or `--humans` (`--agent SPEC`: that player instead). A log from
before 135 has no record and says so; one from before 147 has no quest or research rows on
its side. Logs land where web/README.md, *Play logs*, says (Matt's in
`C:\Code\gdrive-sync\helium-hustle\playlogs\`, kept for good).

**Old logs.** Loading is tolerant: a header config key added since takes today's default
(`configs/baseline.json`), one since removed is dropped, each with a `warning:` line. Exact replay is still the log's own revision's
(`scripts/baseline.py`); **`playlog LOG --today`** plays the actions best-effort on today's
rules, skipping what today's game refuses, and prints where they first stop working
("run 2 day 412 (tick 1630): Buy Smelter skipped, 22 credits short") and the skips by action.

### Accelerators

Debug only, one bot (`live::Seat`) with its drivers. The **autopilot** (`autopilot.rs`; in the page, Set current quest's player, and the browser scripts' with its
default boost through `window.hhDebug`, [rules](rules/README.md#cheats)) plays on toward the **next milestone**, the **next
main-quest step**, **everything** or a main quest made **current** (steps: `configs/sim/milestones.json` and the `story`
events not `never`); its drivers (`DEFAULT_AGENT`) switch after a long stall. The first is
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
limited to its buildings and commands, until run 1's forced retirement, and prints each
objective's tick against its window (`in`, `early`, `late`, `not hit`), the end condition
and the career log. Objective types: `building`, `resource`, `event` `shipment_complete`,
`boredom_N`. About 0.2 s.
