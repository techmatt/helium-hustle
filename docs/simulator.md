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
$S effect-lines                                         # each card's description and the effect lines it prints (a prose pass's table)
$S view-texts                                           # the texts the view shows over three careers (scripts/engine_text.py's examples), ~40 s
$S effect-rows                                          # every effect as a JSON row (scripts/effect_audit.py's input: effect-audit.md)
$S golden                                               # the golden game's fingerprint and hashes
$S battle fleet --industry 10.5 --days 10950 --seed 1   # the fleet two factors build (ui/battle.md); also arrival, even, left
$S timelines --seed 11 --timelines 3                    # a career through N falls (--json: one indented object; farmed, a {seed, career} line a seed)
```

`timelines` plays a live player from a new game until N timelines have ended. Each end (a
fall, or a win after the arrival's third wave) prints its years, runs, credits earned and
investment per axis, a line per arrival wave (outcome, ships left, ticks, fingerprint), the
fleet's ships and strength estimate at the arrival, the records after it, and (258) a `done:`
line: the year each quest of Act 2 on (chain and side, by content's beats), the projects
of `TRACKED_PROJECTS` (Artificial Cognition, the rank-5 ideology projects, AEGIS, the Deep Space Telescope) and every
completion of a Science Institute Grant or an Orbital Drydock. What it costs: [experiments-costs.md](experiments-costs.md).
`--earth-tech P,N` sets the funnel and ticks itself, and the generalist then leaves them
alone (`et=0`, 272). `--knobs k=v,...` (273) adds the player's knobs after the tier's and
`--earth-tech`'s (a later one wins, but an objective's row covers both: [generalist-plans.md](generalist-plans.md); the generalist's, `generalist::KNOBS`), so an A/B variant
needs no env switch; an unknown knob is a usage error. `--plan insight,fleet` (659) gives each timeline its objective in place of the
tier's own plan, the last one held ([generalist-plans.md](generalist-plans.md)); each end's `plan:` line names the objective and ideology it played (`objective` and `ideology` in
JSON), the year the alert bar filled (`alert_full`) and the alert Warn Earth added (`warned`). What the player moves at the arrival: Fringe's rows (each
cuts the swarm's intel), shipyard output's level through the alert level (the Nationalist's rank
adds to it a day), Aerospace's ship rows, the Orbital Drydock's production bonus and the ships it funds itself
([rules/production.md](rules/production.md)).
Each fall's JSON has `spent` (277): per building, copies bought that timeline, their credits
and their whole price in credits' worth (other costs at the generalist's unit prices), for a
spending share; Act 2's beats are in `end.chronicle.pins` (every milestone: Earth Tech rows
reached, quests, scout waves, research, projects), by calendar day: a retirement's gap moves
the calendar with no ticks played. Timeline 1's `ticks` start at the reveal, so a `trace` of
the same career needs Act 1's ticks added to its `--max-ticks`.

`late-row` (277), a late Earth Tech row judged without reaching it, and `market` (528), what a steady
seller's launches pay: [simulator-measuring.md](simulator-measuring.md), *A late row* and *A steady seller*.

`playlog LOG` (a human's log) also prints **a table of its runs** (528): timeline,
years, days, credits earned, credits, science and Insight left, launches by good, Arbitrage
Engines and the credit record's multiplier; `--json` has them as `runs`. The rest, and a log
from an older revision: [simulator-humans.md](simulator-humans.md).

`battle arrival`: fleets through the arrival's waves by its rules (rank fixed, nothing built
between; `--config` a trial config; `--per-wave` each type's ships left after each wave). On
one thread an arrival of 200 ships takes ~0.07 s, of 1,000 ~0.2 s (262). `battle even` (542): each fleet's even fight against one wave ([experiments-costs-battle.md](experiments-costs-battle.md)).

Each command refuses an option it doesn't read (`hh-sim help` lists each one's; `battle`,
`timelines`, `handsfree`, `farm`, `ab`, `late-row`, `market`, `cortex-read` and `odds` keep theirs in
`hh-sim <command> help`); a config, milestones, human-models or
play-log file that won't load prints its cause alone (exit 2). Documented elsewhere: `checkpoints`
([checkpoints.md](checkpoints.md)), `generalist` ([generalist.md](generalist.md)), `handsfree`
([handsfree.md](handsfree.md); `--from` hands a mid-career state to a program set), `farm` ([farming.md](farming.md)), `cortex-read`
([experiments-costs.md](experiments-costs.md)) and `odds`
([experiments-costs-battle.md](experiments-costs-battle.md)).

**A read of many careers farms** (308): `farm-seeds --at HEAD 1 6 out/<item>/r.jsonl handsfree
--timelines 8`, then `hh-sim farm --table out/<item>/r.jsonl` prints the local run's table,
less its wall times.
`timelines` reads farm the same way (`--from` too, one state a seed by `{seed}`, 375), and so does `generalist` (519); candidate files go under `experiments/results/<item>/farm/`,
committed first. The recipe, the records and the file tree: [farming.md](farming.md).

## A tool a tier stopped using

A `timelines` read of casual, medium, skilled or strong ends with a line for each tool the tier knows and the
whole read never used, or hardly (575); nothing when all is well:

    warning: Arbitrage Engines never used by skilled: 0 built in 3 timelines

**Suspect weak play first:** a rules change moved a price or an estimate and the player stopped, as Promote did in 550;
or its estimate was wrong, as the engines' was until 574. Look there before reading anything else. The tools, how each is counted, the least use and
the disuse that is a finding (the Industry and Fringe tracks), each with its reason, are in
`timelines/tools.rs`; clear a reason there once it stops holding. What a tier knows is read off its own knobs, so `--knobs engines=0`
warns too. A `--from` state saved mid-timeline may warn falsely. Nothing gates on it.

Farmed, `farm --table` prints the lines for the whole read, and `scripts/farm_pair.py` for each `--json`
file (one alone: `win NAME=FILE`); a plain `--json` read prints them to stderr. `--lean` counts only what it keeps. **Disuse in an `ab` read goes
unwarned:** read a player change once with `timelines` too.

## An A/B read (`ab`)

One question, two or more values, on paired seeds: [simulator-ab.md](simulator-ab.md).

## Measuring play

Sim players' careers and the commands that read them (`ladder`, `compare`, `balance`,
`trace`), *Accelerators*, *Ideology parity* (`axes`), *Grid reads* and *Seeds*:
[simulator-measuring.md](simulator-measuring.md).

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
