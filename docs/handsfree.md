# The hands-free benchmark (`hh-sim handsfree`)

A sim benchmark for the program language (Matt, Dec 7; 294). A set of saved programs is put
in place at Act 2's first run and plays the career on its own. A startup program (the
"hypervisor") is reloaded every run and chains in the rest. The goal is to destroy the
mothership. Players never get these programs: they measure what the language can say, and
whatever a good program can't say is a finding. Code: `crates/hh-sim/src/handsfree.rs`.
Programs: `configs/sim/handsfree/`. Results and the programs' history:
`experiments/results/294_hands_free_benchmark/`.

## Running it

```
S=target/release/hh-sim.exe        # cargo build --release -p hh-sim first
$S handsfree                                   # the shipped set, seed 1, 20 timelines
$S handsfree --seeds 1,2,3 --threads 3 --quiet # the score over seeds
$S handsfree --programs out/me/try --trace     # another set; a line per run
$S handsfree --reference --seeds 1,2,3         # the yardstick: the generalist plays on
```

Each career prints, per timeline: what it specialized in (the saved programs seen in a tab,
the Cortex setups followed, the funnel's percents and the ticked tracks), the records after
the fall (credit multiplier, ideology ranks, Earth Tech, Insight), the Earth Tech rows
reached per track, the fleet at the arrival (ships, strength estimate, the swarm's intel
rank) and each wave (outcome, battle ratio, and the alert fill, shipyard and ship tech
multipliers it began with). Then the score lines: waves won, the best ratio, the mean
wave-1 ratio, fleet strength by timeline; the score; and the programs' length. A 20-timeline
career takes ~95 s on one thread (each seed is one thread).

**The score** is the timelines until the mothership is destroyed: fewer is better, 20 the
upper bound, a career with no win counting 21. Report the programs' length (lines, notes
and blanks not counted) beside it; shorter is better at an equal score. When nothing wins,
the measure is the fleet against the waves: the mean wave-1 ratio (1.0 is an even fight),
waves won and how far the arrival got.

**Where it stands (294):** no win in 20 timelines for the shipped set (79 lines) or for
the generalist. Over fresh seeds 4153-4158 the set's mean wave-1 ratio is 0.76 (3 waves
won of 123, fleet 135), against `--reference`'s 0.98 (27 of 147, fleet 161). The limits,
and what the programs wanted to say and couldn't, are in the results write-up.

## The player

- The generalist plays a new game through Act 1. At Act 2's first run (the first run
  after the first retirement out of Act 1), before anyone looks at it (a run the
  generalist retired into by choice waits one tick), the hand-over replaces the career's library
  with the set, each program with its Cortex setup saved beside it. Programming and
  Conditional Logic (`programming`, `program_logic`, `logic_if`) are granted when the
  career lacks them, and the report names which were.
- **Before Bootstrap**, the hand does only what Bootstrap's lines would do. At each run's
  start it loads the startup program into Program A and puts every processor on it. At
  each look it plays the lines Bootstrap still locks, as if open: `focus`, `pick`,
  `send science`, `load cortex`, and the `load`, `assign processors`, `research` and
  `retire` lines of a locked `if` (or its `else`) reading the timeline, the run number or a
  `%` (the run day alone is open with `if` since 295). A command or a `build` in such a block is the program's own work and
  stays undone. As in the game, a tab with no processor runs nothing, an `if` locked for
  another reason (any other Telemetry reading) skips both its bodies, a line locked on its
  own for another reason (`research cheapest` before Telemetry) stays undone, and `focus`
  on a track not yet open changes nothing.
- A set the game would refuse (more programs than library slots, a long name, a misplaced
  `else`) stops the career with an error at the hand-over.
- **Once Bootstrap is built** it sets the startup program and takes no action at all.
- Everything else (research, buildings, projects, Earth Tech) is earned in play. No cheats,
  no rules or balance changes.

Defaults taken while the rulings were open (staging, Dec 7; they stand until Matt rules):
the flags are granted at the hand-over if missing; Cortex setups are written straight into
the library entries; the generalist plays live up to Act 2 (no checkpoint).

## The program files

One file per saved program. The file's stem is its name (`load economy into 1` names
`economy.txt`).

- `# ...` is a note, kept out of the program.
- `@startup` marks the hypervisor; a set has exactly one.
- `@cortex a, b#1, ...` saves a Cortex setup beside the program (talent ids, `#n` a pick).
- Every other line is a program line in the game's text form (docs/rules/programs-text.md),
  indented under an `if` or `else`.

## Improving them

Structure first, then numbers. Explore with one seed and `--trace`, confirm on several,
and search thresholds only at the end. `--trace` prints the following:

- **A line per run:** credits on hand and earned, science, Earth Tech made, research done,
  boredom, energy, regolith, He-3, the Nationalist rank and score, the alert fill, the
  timeline's launches and ships, the Industry and Aerospace rows, and the buildings owned.
- **The same line at run days 100, 300 and 600.** Day 300 also lists the research done and
  every locked line with its reason.
- **Each tab's lines at run day 600** with what each did that day, what it was short of, and
  how many processors run. This is where a stall shows: a Data Center unpaid, a line
  failing every pass.

Lessons from 294's passes, all still true of the rules:

- **Steps are the economy.** Every line costs a step, done or not. A long loop spends half
  its steps on bookkeeping, so earn first while nothing is affordable (`if credits < 200`
  with a big repeat), and give one processor to a second tab that is all earning. The
  generalist builds by direct action, at no step cost, and so out-earns any program.
- **Research in order:** no line reads whether a research is done, so a later one waits
  for a stock its forerunner would have spent (`if science > 400` after the 400-science
  item), and the funnel's band sits above every price.
- **Energy spirals.** A Data Center short of energy stops its processor, and then every line
  fails slowly. Build consumers only while the energy store is over half full. Energy a
  day opens with Conditional Logic (295); the shipped programs, written before, don't read it.
- **Caps gate builds:** titanium holds 20 plus 25 a depot, circuits 10 plus 20. Three Labs
  eat more circuits than one Fabricator makes.
- **A failed `build` moves on.** A `fund` whenever credits pass a mark holds credits under
  that mark for good: it starved 294's first economy of every later build.
- **Shown research only:** `research` waits on its reveal (Panel Efficiency's never came
  in Act 2's runs).
- **Nationalist rank is the cheap lever.** Funds from Geopolitical Intelligence on lift
  the fleet ~10% (the alert, and so Earth's yards, fill sooner); launches would add up to
  ~12% more but need energy a program this size can't spare beside the Funds.
- **Pick the "Pick one" rows:** a reached one gives nothing until picked. Only rows the
  economy reaches count (Industry 1-4 and Aerospace 1-4 here).
- **Judge by the fleet, not the ratio:** the battle's ratio moves ±0.3 a timeline with
  intel and the draws; the mean fleet at the arrival moves far less.
