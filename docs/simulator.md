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
```

Each command refuses an option it doesn't read (`hh-sim help` lists each one's).

## Measuring play

The simulator measures balance and pacing: sim players ([agents.md](agents.md)) play whole
careers in game time, against the targets in [principles.md](principles.md).

```sh
$S ladder                                     # the ladder: experiments/ladder.json (~20 s)
$S ladder --agents author --humans mixed --seeds 8 --retirements 5   # any slice of it
$S experiment experiments/ceiling.json        # the oracle beside the author (~20 min on 6 threads)
$S experiment experiments/balance.json --out out/b   # any spec
$S summarize out/experiments/ladder/games.jsonl      # each game's runs, milestones, career (mid-read too)
$S compare --config-b configs/other.json      # two configs, paired on the same seeds
$S compare --set boredom.base_cap=500         # a param (or module.variant=name) against the base
$S balance                                    # the judge's missed targets, as balance: lines (~5 s)
$S trace --agents author --retirements 2      # one career (the grid's first agent at --first-seed; --retirements at least 1): actions, the agent's notes (#; the oracle's carry its last plan note and the author's look), the career log
$S trace --lines                              # ... and each day's program lines run, in queue order
$S trace --agents oracle --first-seed 2 --at 1500   # the state at a tick: what walls a run in
$S agents                                     # the ladder's rungs (specs: agents.md, *Roster*)
$S speed                                      # native engine speed
node scripts/wasm-speed.mjs                   # the same in wasm (on web/src/wasm)
$S params --write                             # docs/rules param tables from REGISTRY (a test fails when stale)
$S playlog C:/Code/gdrive-sync/helium-hustle/playlogs/<career>.jsonl   # a human's career (--json: one line)
$S vs-human C:/Code/gdrive-sync/helium-hustle/playlogs/<career>.jsonl  # the sim players beside it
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

**`vs-human LOG`** replays the log, plays each sim player (the ladder's less any oracle, or `--agents`) on the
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
(`skilled=oracle:profile=4,plan=skilled`, [agents.md](agents.md) *Plans*) on today's rules, the log's config
and seed, for as many ticks: each milestone's run and day, each main quest's completion and
research's first purchase (147: the record's `event` lines; the skilled career's actions
are played again under the same recorder, so both sides read alike), each global project's
first completion and the first, the first rank 5 this run (its axis), projects done and
credits a day by run. **Human floor** (Matt, 147; a warning, never gating): an `At/ahead`
column (`yes`: met at or before the human by run then day, or the human never did) on the
milestones, main quests and first project; a run-1 one the skilled player is behind on
prints `warning: human floor: ...` (`--json`: `human_floor`), and `warning_checks.py --human` runs it over every recorded, unaccelerated
log. The skilled side's play: `trace --agents oracle:profile=4,plan=skilled --first-seed <seed>` when
the log's config is the baseline's (146). Alone: no `--agents` or `--humans`. A log from
before 135 has no record and says so; one from before 147 has no quest or research rows on
its side. Logs land where web/README.md, *Play logs*, says (Matt's in
`C:\Code\gdrive-sync\helium-hustle\playlogs\`, kept for good).

**Old logs.** Loading is tolerant: a header config key added since takes today's default
(`configs/baseline.json`), one since removed is dropped, each with a `warning:` line. Exact replay is still the log's own revision's
(`scripts/baseline.py`); **`playlog LOG --today`** plays the actions best-effort on today's
rules, skipping what today's game refuses, and prints where they first stop working
("run 2 day 412 (tick 1630): Buy Smelter skipped, 22 credits short") and the skips by action.

### Accelerators

Debug only, one bot (`live::Seat`: an agent, its look gap, its new-run hook) with two
drivers. The **autopilot** (`autopilot.rs`, the debug menu's cheats, with its default
boost, [rules](rules/README.md#cheats)) plays on toward the **next milestone**, the **next
main-quest step** or **everything** (steps: `configs/sim/milestones.json` and the `story`
events not `never`); its drivers (`DEFAULT_AGENT`) switch after a long stall. A boost or
autopilot marks the career `accelerated`, a speed past 200x its log: `playlog` says so,
`vs-human` refuses it (`--include-accelerated`), the autopilot's days count as jumped.
`accelerate` plays a fresh career so natively. The **live autoplayer** (`live.rs`; web:
`store.ts`, `ui/Autoplay.tsx`) plays the page's game at its speed (`live::spec`: player and
ideology to a plan), marking nothing `accelerated`. Its moves are `by: "autoplayer"`;
`vs-human --skilled` reads the human from after its last move or switch-off
(`Log::human_from`; a checkpoint log's `human_from_tick`, plus the record's catch-up tick):
goals before go unjudged. Plain `vs-human` refuses such a log (`--include-autoplayer`).

### Ideology parity

**`axes`** (130; on plans, 148) plays one plan-run player per axis at each skill:
*skilled*, the oracle on its axis's searched plan
(`oracle:profile=4,commit=k,plan=axis_<axis>_skilled`) from a new game; *medium*, the author
on its coarse axis plan (`author:commit=k,plan=axis_<axis>_medium`) from a new game with
Blueprint Archive, Lunar Cartography and Foundation Grant completed (`--fresh`: a new
game, 170; searched on both, 171; `--handoff`: 165's stopgap; `--fixed`: 130's
committed players, the strategy table and 131's run-1 rule, for a before/after). Each career
stops when this run's rank on its axis first reaches 5 (Friends in High Places) or after
`--runs` runs; it prints the run and day, the projects done by then, and per run its days
(`f` forced), best axis score as % of the rank-5 score, Supply Line's and Fund's days, each
project completed that run with its day (`ba@1012`) and the global projects done at its end;
then a *Parity bars* table: each axis's result against the ideology-parity ruling's bars
(rulings/sim.md), so a weak or broken axis shows as a number. It plays through
`career::drive` (a `Watch` per caller). `--seeds`, `--first-seed`, `--skills`, `--axes`,
`--set`, `--threads`. A thread with no case left plays the remaining cases' rollouts
(`hh-sim::pool`): the same games, never more than `--threads` threads.

### Grid reads

The grid options, specs, output, the career-log format, every measure, what a read costs and
recipes for reads against another revision: [experiments.md](experiments.md).

### Seeds

The **seed ledger**: a read that must not be tuned on (a baseline, a confirming read) takes
fresh seeds: `python scripts/seeds.py next N` prints the next N; `--take` also moves *Next
free* past them (every seed below it counts as spent). The item records its range here and in
its write-up. Before freezing a long read, every player and knob changed since its last full
dev career plays one. **Dev seeds** 1-3 are for development, on/off checks and the standing specs
(`ladder.json`, `ceiling.json`, `balance.json` start at 1).

Spent (superseded reads marked *sup.*): 1-3 and 100-103 (005, development), 1000-1004 (005,
rev-2 baseline), 2000-2003 (005, a compare), 3000-3004 (008, sup.), 3005-3009 (008, rev-3
baseline), 3010-3012 (011, sup.), 3013-3015 (011, the oracle's final read), 3016-3023 (035,
loadouts), 4-8 (036, development), 3024-3039 (036, sup.), 3040-3047 (036, hands-off against
main), 3048-3055 (037, sup.), 3056-3063 (037, verbs: hands-off share), 3064-3071 (038,
sup.), 3072-3079 (038, done steps), 3080-3087 (039, hands-off retire and fund lines),
0 (041, tuning), 3088-3093 (041, autopilot; 042, development), 3094-3096 (042), 3097-3104 (044), 3105-3112 (046, paired), 3113-3118 (060, sup.), 3119-3124 (060, loadouts), 3125-3130 (061, hands-off loadout), 3131-3136 (062, hands-off retire line), 3137-3142 (065, step-cost players, fresh read), 3143-3146 (074, the author's run-1 opening), 3147-3149 (130, sup.), 3150-3152 (130, ideology parity final read), 3153-3155 (130, final), 3156-3158 (131, a final read before the diff review's bank fix), 3159-3161 (131, final read), 3162-3163 (147, sup.), 3164-3165 (147, the skilled run-1 final read after the diff review, with seed 0), 3166-3167 (148, the skilled run-1 final read on plans, with seed 0), 200-205 and 3168-3171 (149, casual), 3172-3177 (154, casual at sparse looks, final read), 3178-3181 (164, every tier's searched plan against its rules-54 plan, final read), 1100-1115 (170, 171: `--write`'s fresh check, reused), 3182-3185 (170, final read), 3186-3197 (171, final reads).

Next free: 3198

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
- **`script`** is a fixed Arc 1 opening, one decision a day (`driver.rs`): its build order,
  the Blueprints and Regolith Processing research, pad cargo, Program A's command and, once
  program logic opens, a condition program. It never funds projects or retires voluntarily.

## `objectives`

Plays a Godot optimizer scenario file (`reference/scenarios/*.json`) with the script,
limited to its buildings and commands, until run 1's forced retirement, and prints each
objective's tick against its window (`in`, `early`, `late`, `not hit`), the end condition
and the career log. Objective types: `building`, `resource`, `event` `shipment_complete`,
`boredom_N`. About 0.2 s.
