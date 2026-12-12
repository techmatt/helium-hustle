# The hands-free benchmark (`hh-sim handsfree`)

A sim benchmark for the program language (Matt, Dec 7; 294, 296). A set of saved programs
takes over at Act 2's first run and plays the career on its own. A startup program (the
"hypervisor") is reloaded every run and chains in the rest. The goal is to destroy the
mothership. Players never get these programs: they measure what the language can say, and
whatever a good program can't say is a finding. Code: `crates/hh-sim/src/handsfree.rs`.
Programs: `configs/sim/handsfree/`. The current set's retune:
`experiments/results/331_handsfree_retune_and_skilled_fallback/` (317's:
`experiments/results/317_sim_player_update/`); the programs' earlier history and the ablation
of what made them win: `experiments/results/296_hands_free_programs_2/` (294's first pass:
`experiments/results/294_hands_free_benchmark/`).

## Running it

```
S=target/release/hh-sim.exe        # cargo build --release -p hh-sim first
$S handsfree                                   # the shipped set, seed 1, 20 timelines
$S handsfree --seeds 1,2,3 --threads 3 --quiet # the score over seeds
$S handsfree --programs out/me/try --trace     # another set; a line per run
$S handsfree --reference --seeds 1,2,3         # the yardstick: the generalist plays on (as `timelines`' skilled)
$S handsfree --reference --granted             # ... owning the new start's unlocks
$S handsfree --old-start                       # 294's start
$S handsfree --without bootstrap,introspect    # the new start less some unlocks
$S handsfree --config out/me/cfg.json          # another config (an ablation of a rule)
$S handsfree --seeds 1,2,3,4,5,6 --stop-losing 4 # stop once the mean score can't be 4 or less
```

A batch of seeds farms to the remote workers (308): `farm-seeds 1 6 out/<item>/r.jsonl
handsfree --timelines 8`, then `$S farm --table out/<item>/r.jsonl` prints this output less the
wall times; a candidate set farms from `experiments/results/<item>/farm/` ([farming.md](farming.md)).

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

**Where it stands (331, rules 126):** the shipped set (51 lines, four programs) destroys
the mothership in 21-24 of 24 careers within 8 timelines at `swarm_scale` 3.0, none in
timeline 2 (median first fall: 4.0 on 331's fresh seeds 4955-4978, 3.0 on 332's 4979-5002,
5.0 on 335's 5003-5026). Skilled, with its Earth Tech play (332) and fleet funding (335),
fell it in 7 of 24 there (wave-1 strength 604 to the set's 686; launches 100 a timeline to
187), medium in 3. The set is the strongest sim player, so `swarm_scale` is sized against
it (Matt, Dec 11: median first fall about timeline 4, none in 2;
[rulings/battle.md](rulings/battle.md)). Its variables: `FUNNEL_DAY` (all science to Earth
from that day), `CLIMBED` (the earner's flag that frees `research cheapest`) and
`SPACE_TIMELINE` / `SPACE_RUN` (Focus turns from Industry to Aerospace); `RANK` is 328's. Reads:
`experiments/results/331_handsfree_retune_and_skilled_fallback/`.

## The player

- The generalist plays a new game through Act 1. At Act 2's first run (the first run
  after the first retirement out of Act 1), before anyone looks at it (a run the
  generalist retired into by choice waits one tick), the hand-over replaces the career's
  library with the set, each program with its Cortex setup saved beside it.
- **The new start (the default, 296)** grants every programming unlock the career lacks:
  Programming and Conditional Logic (`programming`, `program_logic`, `logic_if`), Process
  Telemetry's readings, Bootstrap (the career flag), Artificial Cognition's permanent
  unlock (Introspect, the Cortex and its free point) and (328) program variables; under
  `--old-start` a set's variable lines stay locked. The timeline project itself is not
  built. The report names what was granted. The hand loads the startup program into
  Program A for that first run, puts every processor on it, marks it startup, and never
  acts again: the programs alone play.
- **The old start (`--old-start`, 294's)** grants only Programming and Conditional Logic;
  the rest must be earned. Before Bootstrap, the hand does only what Bootstrap's lines
  would do. At each run's start it loads the startup program into Program A and puts every
  processor on it. At each look it plays the lines Bootstrap still locks, as if open:
  `focus`, `pick`, `send science`, `load cortex`, and the `load`, `assign processors`,
  `research` and `retire` lines of a locked `if` (or its `else`) reading the timeline, the
  run number or a `%` (the run day alone is open with `if` since 295). A command or a
  `build` in such a block is the program's own work and stays undone. As in the game, a
  tab with no processor runs nothing, an `if` locked for another reason (any other
  Telemetry reading) skips both its bodies, a line locked on its own for another reason
  (`research cheapest` before Telemetry) stays undone, and `focus` on a track not yet open
  changes nothing. Once Bootstrap is built it marks the startup program and stops.
- `--without` takes flags out of the new start (`program_readings`, `bootstrap`,
  `introspect`); without Bootstrap the hand plays its lines as under the old start.
- A set the game would refuse (more programs than library slots, a long name, a misplaced
  `else`) stops the career with an error at the hand-over.
- Everything else (research, buildings, projects, Earth Tech) is earned in play. No cheats,
  no rules or balance changes.

Defaults taken while the rulings were open (staging, Dec 7-8; they stand until Matt rules):
the flags are granted at the hand-over if missing; Cortex setups are written straight into
the library entries; the generalist plays live up to Act 2 (no checkpoint); `--reference`
is the plain generalist, the granted one a side read.

## The program files

One file per saved program. The file's stem is its name (`load economy into 1` names
`economy.txt`).

- `# ...` is a note, kept out of the program.
- `@startup` marks the hypervisor; a set has exactly one.
- `@cortex a, b#1, ...` saves a Cortex setup beside the program (talent ids, `#n` a pick).
- Every other line is a program line in the game's text form (docs/rules/programs-text.md),
  indented under an `if`, `else` or `while` (blocks nest: two spaces a level).
- `NAME = 3000`, anywhere, is a program variable's header line (328): the hand-over puts
  the set's variables in the career's table (two files giving one name different values is
  an error). `--vars NAME=V,...` overrides them for a sweep.

**What it earns (328).** Each career prints `achievements:`, every entry earned after the
hand-over (`id t<timeline> r<run> d<day>`; one settled as a timeline ends, as wave 3's are,
carries that timeline's last day), and `bests:`, each entry's best standing while it
could be earned (`id have/target`, `id*` once earned; a fixed program entry only while the
run is fixed; entries settled by an event, the waves', First Profit and Arbitrageur, are
left out). The
achievement sets: `configs/sim/achievements/`.

## Improving them

Structure first, then numbers. Explore with `--timelines 8` and three seeds (a wave-1
difference under ~0.05 is noise; the fleet is often bimodal by seed, so read all six of a
drop-one), confirm on fresh seeds. `--trace` prints the following:

- **A line per run:** credits on hand and earned, science, Earth Tech made, research done,
  boredom, energy, regolith, He-3, the Nationalist rank and score, the alert fill, the
  timeline's launches and ships, the Industry and Aerospace rows, the buildings owned,
  processors, Insight, talents taken and AEGIS paid.
- **The same line at run days 100, 300 and 600.** Day 300 also lists the research done and
  every locked line with its reason.
- **Each tab's lines at run day 600** with what each did that day, what it was short of, and
  how many processors run. This is where a stall shows: a Data Center unpaid, a line
  failing every pass.

Lessons from 294's and 296's passes, all still true of the rules:

- **Processors first.** With the new start, the Cortex's free point buys `logic-root`
  (its extra processors): a set without it collapses to one processor and ~0-900 credits a run.
  A run start puts every processor on Program A, so the hypervisor sets A to 1 before
  giving the earner the rest.
- **Steps are the economy.** Every line costs a step, done or not. Earn first while nothing
  is affordable (311: `while credits < 3000`, where 296 used `if` with a big repeat) in a tab
  of its own.
- **Artificial Cognition's completion opens the fleet (317).** The new start grants the
  project's unlocks but does not complete it, and only its completion opens Feed the Yards,
  Earth's Armada, the Ships group and AEGIS: from 299 to 317 the set never reached them.
  `fund artificial_cognition all` in timeline 1 opens them for the career.
- **Warships from spare credits (317):** Cutters (wave 2's counter) funded past a reserve
  of credits; with no reserve, or a low one, the economy starves (no propellant, no launches).
- **Ship from the start (317):** since 310 a He-3 pad, loaded and launched by its own
  one-processor tab, out-earns the fading compute.
- **Earth Tech is the fleet (331).** Research is wiped at every retirement, and past the
  Dome's blueprints `research cheapest` buys rows a set never uses: `send science 100%` from
  run day 800, with 5-7 Proving Grounds a run, made three times the Earth Tech, and
  Industry's capstone (shipyard output ×1.5) came about 2160 where it never had.
- **Focus:** Industry to its capstone, then Aerospace (331). No line reads a track's rows,
  so the turn is by run number, and it is a cliff: a run early and Industry never finishes
  (no career of 48 won), a run late cost a timeline.
- **A flag between tabs (331):** `research cheapest` in one tab takes the science a named
  `research` in another is gathering (cheaper rows keep it under the dearer one's price).
  The earner sets `CLIMBED` once its climb is done; the economy's line waits for it.
- **Insight early:** the earner's Introspect (296: `10x` a pass, 5 or 20 cost fleet; 311:
  `while credits >= 3000`, the same score) gives
  timeline 1 the Insight record whose 0.2 carry pays timeline 2's points. A separate
  Introspect tab works as well if it gets 4 processors in timeline 1; the same turn in
  timeline 2 pushed the win to timeline 3.
- **Less is more:** 294's extras (separate AEGIS and Introspect tabs, the opening titanium
  and ice buys) cost nothing to drop; its Funds and science funnel came back (328: rank 3
  fills Alert; 331). Removals are not additive, so confirm a combination on six seeds.
- **The Cortex setup's order matters:** moving `vigilance-nationalist` from third, or
  reaching for the branch tips (`logic-x`, `vigilance-x`, `logistics-x`), halved the
  arrival fleet.
- **Research in order:** no line reads whether a research is done, so a later one waits
  for a stock its forerunner would have spent.
- **Energy spirals.** A Data Center short of energy stops its processor; gate consumers on
  `energy per day`. 328's sets found more: selling compute and Introspect hold energy at 0
  early in a run, so a Smelter's 25 energy or the next panel never comes (the shipped set
  sits there in timeline 1's runs 2-3); Proving Grounds draw 3 a day each, and their land
  past ~120 owned brings ATLAS's grid drain; a buy priced over its resource's cap (titanium
  20, propellant 30 before Depots) is refused, so a threshold above a cap never fires.
  Programs are paid before building upkeep: a tab that Introspects or Dreams every pass
  leaves refineries and Data Centers unpaid.
- **Run length is the big lever** for most entries: the `endless_run` set's calm tab (Dream
  and Humanists on extra Data Centers' processors, Serenity Cortex nodes) gives runs of
  4,000-6,600 days, which carried Freight Line, Railgun and Hands Off the Lab.
- **A locked `while` body stalls its tab** (its research not done): such loops go in a tab
  whose stall costs nothing. A new Data Center's processor starts unassigned (`assign
  processors N all`).
- **Judge by the fleet, not the ratio:** the battle's ratio moves ±0.3 a timeline with
  intel and the draws; the mean fleet at the arrival moves far less.
