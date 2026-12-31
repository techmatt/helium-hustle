# The hands-free benchmark (`hh-sim handsfree`)

A sim benchmark for the program language (Matt, Dec 7; 294, 296). A set of saved programs
takes over at Act 2's first run and plays the career on its own. A startup program (the
"hypervisor") is reloaded every run and chains in the rest. The goal is to destroy the
mothership. Players never get these programs: they measure what the language can say, and
whatever a good program can't say is a finding. Code: `crates/hh-sim/src/handsfree.rs` (the set, the hand, the traces and the report in `handsfree/`).
Programs: `configs/sim/handsfree/`. Its catch-up to rules 401-405 and the trial of the newer
instructions on it: `experiments/results/406_players_catch_up_and_instruction_trial/`. The current set's
rebuild: `experiments/results/484_overnight_sim_players_and_balance/` (331's retune:
`experiments/results/331_handsfree_retune_and_skilled_fallback/`; 317's:
`experiments/results/317_sim_player_update/`); the programs' earlier history and the ablation
of what made them win: `experiments/results/296_hands_free_programs_2/` (294's first pass:
`experiments/results/294_hands_free_benchmark/`).

## Running it

```
S=target/release/hh-sim.exe        # cargo build --release -p hh-sim first
$S handsfree                                   # the shipped set, seed 1, 20 timelines
$S handsfree --seeds 1,2,3 --threads 3 --quiet # the score over seeds
$S handsfree --programs out/me/try --trace     # another set; a line per run, its first days' seats
$S handsfree --reference --seeds 1,2,3         # the yardstick: the generalist plays on (as `timelines`' skilled)
$S handsfree --reference --granted             # ... owning the new start's unlocks
$S handsfree --old-start                       # 294's start
$S handsfree --without metaprogramming,introspect    # the new start less some unlocks
$S handsfree --config out/me/cfg.json          # another config (an ablation of a rule; no --set: edit a copy of configs/baseline.json)
$S handsfree --seeds 1,2,3,4,5,6 --stop-losing 4 # stop once the mean score can't be 4 or less
$S handsfree --reference --knobs ship_day=0    # a generalist variant (its knobs, as timelines')
$S handsfree --seeds 1,2 --json                # a JSON line a career: falls as timelines --json, entries
$S handsfree --seeds 1,2 --save out/me/cp      # each career's last state, for `timelines --from` (366)
$S handsfree --programs DIR --from out/me/cp/{seed}.json --seeds 1,2 --timelines 1 --json   # the set plays on from there (533)
```

Whether every program set still plays as it did on another build: `experiments/results/527_variable_lifetimes_timeline_and_forever/sets.py`
(`play` on each side with its `target/fast/hh-sim.exe`, then `diff`; about 1 minute a side). Its traces hold line numbers, so a set whose files gained or lost
a line compares by `--json` instead: `python scripts/farm_diff.py A B` lists each field that differs between two such
reads (files, or folders of them), paired by seed.

A batch of seeds farms to the remote workers (308): `farm-seeds --at HEAD 1 6 out/<item>/r.jsonl
handsfree --timelines 8`, then `$S farm --table out/<item>/r.jsonl` prints this output less the
wall times; a candidate set farms from `experiments/results/<item>/farm/` ([farming.md](farming.md)).
A farmed record is a JSON line: `seed`, `cmd`, `text` (this output), `score`, `cap` (the
no-win score: `score == cap` means no win) and `length`, with `--json` also `falls`,
`achievements` and `bests`: read the fields, never parse `text` (farming.md, *The command*).

`--reference` plays the generalist as `timelines --player strong` does (394 found their
first-win timelines equal to three digits): beside a `timelines` read of a generalist change
it is the same careers again, not an independent check.

`--stop-losing MEAN` (305, off by default) saves a batch's time on a set that is clearly
losing: each seed's best possible score so far (1 before its career begins, the timeline
after its last ended while it plays) is kept, and once their mean is above MEAN every career
still playing stops and those not begun are skipped. The output names each stopped seed and
ends on the bound instead of the score. On more than one thread which seeds were cut short
depends on timing, so a stopped batch's output is not repeatable; the verdict is.

Each career prints, per timeline: what it specialized in (the saved programs seen in a tab,
the Cortex setups followed, the funnel's percents and the ticked tracks), the records after
the fall (credit multiplier, ideology ranks, Earth Tech, Insight), the Earth Tech rows
reached per track, the fleet at the arrival (ships, strength estimate, the swarm's intel
rank, the ship points the fleet that met wave 1 cost), each wave (outcome, battle ratio,
ships kept of those that met it, and the alert fill, shipyard and ship tech multipliers it
began with) and the tracked projects done (AEGIS among them). Then the
growth table, a row per timeline (also under `--quiet`): fleet at the arrival, the most
Cortex points earned, the records in order (credit multiplier, ideology ranks, Earth Tech,
Insight), credits earned a run and the wave-1 ratio. Then the score lines: waves won, the
best ratio, the mean wave-1 ratio, the mean fleet and credits a run from timeline 2 on,
fleet strength by timeline; the score; and the programs' length. A timeline takes ~2.2 s on
one thread (the generalist's ~4.7 s; 305); each seed is one thread.

**The score** is the timelines until the mothership is destroyed: fewer is better, a career
with no win in N timelines counting N+1. Report the programs' length (lines, notes and
blanks not counted) beside it: a slightly worse set that is 20% shorter is probably the
better one. When nothing wins, the measure is the fleet against the waves: the mean wave-1
ratio (1.0 is an even fight), waves won and how far the arrival got.

**Where it stands:** the shipped set wins no wave: none in 8 timelines on 48 seeds, at about 70% of wave 1's strength
(619, rules 278). Its last rebuild won 24 of 24 careers within 3
timelines against a much weaker swarm (484, rules 194); 619 fitted three of its numbers to the energy rules
(`experiments/results/619_handsfree_retune_and_program_leftovers/`), and no pass has fitted it to the swarm since. Its main variables (the rest
are at the head of each file): `BOOT` (Insight that timeline 1's
first runs gather for Head start), `OPENED` (the opening is over), `CLIMBED` (the earner's
flag that frees the economy's research), `PG_WAIT` (how long timeline 1 waits for a Proving
Grounds), `FUNNEL_DAY` (all unspent new science to Earth from that day), `RICH` (ships are funded only
above it), `MIN_DEMAND` (the shipper's) and `SPACE_TIMELINE` / `SPACE_RUN` (Focus turns from
Industry to Aerospace).

## The player

- The generalist plays a new game through Act 1. At Act 2's first run (the first run
  after the first retirement out of Act 1), before anyone looks at it (a run the
  generalist retired into by choice waits one tick), the hand-over replaces the career's
  library with the set, and the Talents library with each program's Cortex setup, named
  after the program (360).
- **The new start (the default, 296)** grants every programming unlock the career lacks:
  the three researches' flags and program logic's (`programming`, `program_logic`, `logic_if`,
  `metaprogramming`) and
  Artificial Cognition's permanent unlock (Introspect, the Cortex and its free point). The timeline project itself is not
  built. The report names what was granted. The hand loads the startup program into
  Program A for that first run, leaves one processor on it and the rest free as the game
  starts any run (436; the hypervisor's `assign processors` lines place them), marks it
  startup, and never acts again: the programs alone play.
- **The old start (`--old-start`, 294's)** grants only Programming and Conditional Logic;
  the rest must be earned. The hand buys Metaprogramming once it has the science. Until then
  it does only what that research's lines would do. At each run's start it loads the startup
  program into Program A and empties the other tabs (549), its processors as the run started (one on A). At each look it plays
  the lines Metaprogramming still locks, as if open: `focus`, `pick`, `send science`, the
  loads (but not inline code), `assign processors` and `retire`, and the `research` lines of a locked `if` (or its
  `else`) reading the timeline, the run number, a `%` or a variable. A command or a `build` in
  such a block is the program's own work and stays undone. As in the game, a tab with no
  processor runs nothing, an `if` locked for another reason (a panel not open) skips both its
  bodies, and `focus` on a track not yet open changes nothing. Once Metaprogramming is bought
  the hand marks the startup program and stops.
- `--without` takes flags out of the new start (`metaprogramming`, `introspect`); without
  Metaprogramming the hand plays its lines as under the old start and never buys it.
- A set the game would refuse (a long name, a misplaced
  `else`) stops the career with an error at the hand-over.
- Everything else (research, buildings, projects, Earth Tech) is earned in play. No cheats,
  no rules or balance changes.

Defaults taken while the rulings were open (staging, Dec 7-8; they stand until Matt rules):
the flags are granted at the hand-over if missing; Cortex setups are written straight into
the Talents library; the generalist plays live up to Act 2 (no checkpoint); `--reference`
is the plain generalist, the granted one a side read.

## The program files

One file per saved program. The file's stem is its name (`load economy into 1` names
`economy.txt`).

- `# ...` is a note, kept out of the program.
- `@startup` marks the hypervisor; a set has exactly one.
- `@plain` (532) marks a set of one program and no hypervisor: the career starts Act 2 with only Programming,
  program logic and Conditional Logic, and the hand loads the program into Program A with every processor on
  each run's first day, and does nothing else. It takes no `--old-start` or `--without`.
- `@include NAME` puts the lines of `NAME.txt`, from the folder above the set's, in its place
  (440: the achievement sets' shared `opening.txt`). `NAME` may start `../` (Full Roster and Iron Wall take the
  benchmark's `../handsfree/economy`), and an included file may include others beside it.
- `@targets id, ...` names the achievement entries (`content/achievements.json` ids) the set is
  for: each career then prints a `targets:` line, when each was earned or `not earned`.
- `@cortex a, b#1, ...` saves a talent setup named after the program (talent ids, `#n` a
  pick), which `load talents "<name>"` loads.
- Every other line is a program line in the game's text form (docs/rules/programs-text.md),
  indented under an `if`, `else` or `while` (blocks nest: two spaces a level).
- `var NAME = 3000` lines at the top, above every other program line, declare program variables and
  their start values, as in the game
  ([rules/programs-variables.md](rules/programs-variables.md)). `timeline var` and `forever var` read too (527). Two files giving
  one name different values or lifetimes is an error. A program the hypervisor loads over its own tab may name
  the hypervisor's variables: their values last the run. `--vars NAME=V,...` overrides them for a sweep.

**What it earns (328).** Each career prints `achievements:`, every entry earned after the
hand-over (`id t<timeline> r<run> d<day>`; one settled as a timeline ends, as wave 3's are,
carries that timeline's last day), and `bests:`, each entry's best standing while it
could be earned (`id have/target`, `id*` once earned; a hands-free row's entry only while the
run or timeline is hands-free; entries settled by an event, the waves', First Profit and Arbitrageur, are
left out). The
achievement sets: `configs/sim/achievements/`.

**A set in a later timeline (533).** `--from F` hands a saved career (`timelines --save F`; `{seed}` in F is
the seed) to the set on its first day, with the career's talents and records, for `--timelines N` more; a win
doesn't stop it. It closes the funnel the player before left open. With `--json`, `by_timeline` holds
each entry's best standing in each timeline, the events' entries included. This is how achievement goals are read,
at the timeline their row aims at (docs/rulings/achievements.md):
`experiments/results/533_achievement_numbers_pass/read.py` saves the careers (`states`, ~1 minute) and plays a
file of sets on 8 seeds (`batch`, ~3 s a career, 6 threads).

## Improving them

What `--trace` prints and the lessons from the passes so far:
[handsfree-improving.md](handsfree-improving.md).
