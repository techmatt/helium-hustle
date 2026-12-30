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
`--earth-tech`'s (a later one wins; the generalist's, `generalist::KNOBS`), so an A/B variant
needs no env switch; an unknown knob is a usage error. What the player moves at the arrival: Fringe's rows (each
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
the disuse that is a finding (Promote, the Industry and Fringe tracks), each with its reason, are in
`timelines/tools.rs`; clear a reason there once it stops holding. What a tier knows is read off its own knobs, so `--knobs engines=0`
warns too. A `--from` state saved mid-timeline may warn falsely. Nothing gates on it.

Farmed, `farm --table` prints the lines for the whole read, and `scripts/farm_pair.py` for each `--json`
file (one alone: `win NAME=FILE`); a plain `--json` read prints them to stderr. `--lean` counts only what it keeps. **Disuse in an `ab` read goes
unwarned:** read a player change once with `timelines` too.

## An A/B read (`ab`)

"Should this number be X or Y" in one command (394), on the strongest player unless told:

```sh
$S ab content:buildings.fusion_plant.produces.energy 60,40 --from-timeline 3 --first-seed 6015 --resolve 0.1
$S ab set:boredom.base_cap 100,120 --metric credits           # a config param, from a new game
$S ab knob:min_gap 1,2,3 --farm                               # a player knob, three arms, farmed
$S ab knobs -,min_gap=2,min_gap=2+max_gap=20 --farm           # whole knob lists (- for none)
```

Each value is an arm, compared with the first on the same seeds. A target is a content number
(`content:FILE.ID.PATH`: the row `ID` of `content/FILE.json`, then the keys to the value), a
config param (`set:MODULE.KEY`), a player knob (`knob:NAME`) or whole knob lists (`knobs`); no commit and no build: a content
arm's reads take `--content-set FILE.ID.PATH=VALUE` (any command but `ab` does), which changes that one
value for the process, and `timelines` takes `--set` as `compare` does.

- **The fork** (`--from-timeline K`): each seed's career is played once, at the shipped
  numbers, to timeline K's start and saved; every arm plays on from that state for `--timelines`
  more. The states sit under `out/ab/states/<hash>/` (the hash covers the rules revision,
  content, config, the player, its code (`checkpoints::player_code`) and K) and every later question with the same ones finds them. That
  is exact for a number that cannot matter before timeline K (a late Earth Tech row's building
  matters within a timeline, so K is still a choice of how deep in the career to ask). For a
  number that matters from the start it reads the number's effect on a mid-career game,
  without what the earlier timelines would have passed down: say so when reporting it.
- **The measures**, each as the arm's mean, the paired difference from the first arm, its
  standard error and t: `won` (the share of the arm's timelines won), `waves` (arrival waves
  won a timeline), `first_win`, `ratio` (wave 1's strength ratio), `fleet`, `player_fleet`,
  `credits`. For a building's number it
  also counts the copies bought in each arm and the seeds whose play differed at all: an arm
  that changes no seed's play never came into play.
- **Stopping**: seeds go in batches (`--batch`, default 12). From `--min-seeds` (default 24)
  on it stops when `--metric` (default `won`) is decided for every arm: |t| at `--z` (default
  2.5, about 4% two-sided over the three looks from 24 to 48 seeds for a normal measure, 400's simulation); or, with `--resolve D`, once the difference plus Z standard errors is within D ("no
  difference as large as D"); or no seed's play differed; or `--max-seeds` (default 48) are
  spent. Pick the measure the number most plausibly moves: `won` needs the most seeds. Arms
  diverge chaotically after the fork, so pairing removes little noise: a lone |t| on `won`
  with `waves`, `ratio` and `fleet` flat is most often noise (394's pilot read t 2.6 on 12
  seeds for a change the fresh read did not show). Confirm on more seeds.
- **Where it runs**: locally on `--threads` (each arm's batch a child `hh-sim farm --disk`), or
  with `--farm` through `farm-seeds --at HEAD` (from Git Bash; a content arm other than the
  shipped value `--native-only`, since a browser worker has loaded the shipped content; a
  fork's states committed under an `experiments/results/<item>/farm/` folder, `--states`: it
  saves them and asks for the commit). Farmed, the arms run one `farm-seeds` job after another
  (one commit, built once, but N arms cost N jobs in sequence); the report's last line gives
  each arm's wall time.
- **The watch**: an arm's read is `timelines --json --lean`, which plays the same career and
  leaves the ship-funding, achievement, Earth Tech, market, science and projects-paid reads of its record empty (no
  measure here uses them; the record says `"lean": true`, and `--lean` without `--json` is
  refused); a lean record against a full one reads as play that differed. `--full-watch` reads the arms under the whole watch, in a `--dir` of its own.
- A batch already in `--dir` (default `out/ab/<target>-<hash of the options>/`) is not played
  again when its `.key` file (the fork, the arm's read and a farm's commit) matches, and is
  refused when it does not, naming each input that moved (a fork's states likewise, by their
  `key.json`); the report is also written there (`report.txt`). Seeds for a read that must not
  be tuned on come from the ledger ([seeds.md](seeds.md)). What it costs:
  [experiments-costs.md](experiments-costs.md).
- **Farm files already played** (411): `$S ab --read BASE.jsonl ARM.jsonl [...]` prints the
  same table over existing `timelines --json` or `handsfree --json` farm reads, paired on the
  seeds every file holds (a handsfree read adds `score`); it plays nothing. Use it, not a
  per-item pairing script, for any two farm files.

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
