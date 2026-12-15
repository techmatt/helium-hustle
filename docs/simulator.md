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

**A read of many careers farms** (308): `farm-seeds --at HEAD 1 6 out/<item>/r.jsonl handsfree
--timelines 8`, then `hh-sim farm --table out/<item>/r.jsonl` prints the local run's table,
less its wall times.
`timelines` reads farm the same way (`--from` too, one state a seed by `{seed}`, 375); candidate files go under `experiments/results/<item>/farm/`,
committed first. The recipe, the records and the file tree: [farming.md](farming.md).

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
