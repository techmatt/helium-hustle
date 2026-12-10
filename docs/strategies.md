# Strategies

How the expert sim player decides what a run is for (Matt, 2026-12-01; 197, 199; the
rulings: [rulings/sim-players.md](rulings/sim-players.md)). Since 221 the expert runs only
when Matt asks; the default player everywhere is the generalist ([agents.md](agents.md)),
which needs no strategies. Two parts: an offline **search** and a **player** that plays
what it found, with no rollouts of its own. The player and its model:
[planner.md](planner.md).

## What a strategy is

One run's choices, at the level of lines and timing (`agents/strategy.rs`, `Strategy`).
The planner's model still works out every purchase; a strategy holds no building counts.

| Field | The choice |
|---|---|
| `earn` | The credit commands the spare processor steps may run (unset: any). The model runs the best that can run, and builds each as a line: its research, makers of what its steps spend, processors. |
| `rest` | With nothing being bought and no goal owing credits, the spare steps leave a command that adds boredom for the best that adds none. |
| `export`, `export_first` | A good sold from the pads promoted, as a line on the critical path (its pad, its maker, the research that opens its Promote), before or after the goal's own payments. |
| `shortcuts` | A goal that fits the run is hurried: chains that only cut its days are bought. Off: only what the goal can't move without. |
| `tool` | The axis's boredom tool is used. |
| `learn` | A free research slot buys the cheapest research an event of this run showed that no run of the career has bought: once bought it shows in every later run from the start. It pays only in the runs after, so only the career stage (below) can choose it. |
| `pay_from` | Percent of the run's expected days before which nothing is paid into a project and Fund is not seated: the run grows first. (What a full store would spill is paid meanwhile, and paying starts sooner where a project's most a day would leave something unpaid at the run's end.) |
| `fit`, `margin` | Growth's patience: a purchase is made when the days to afford it plus the days to pay it back fit `fit` percent of the days left, and it nets `margin` percent over its cost by the run's end. |
| `procs` | Processors a line's chain may add ahead. |
| `goal_from` | Against a quest's project out of the run's reach: the percent of the run's expected days from which growth buys the chain that most raises the project's least-paid cost by the run's end (a credit growth chain first when that gets it sooner). 100: never, growth weighs credits alone. |

The ids a strategy names (a command, a good) are data the search found from content. No
code names one ([planner.md](planner.md), *Names*).

## Where they live

`configs/sim/strategies.json`, built into `hh-sim` and the wasm: every player plays the
built-in copy (317), so a build plays what it was built with; only the search reads the file. One entry a **start**: `career` (a new game committed to the Nationalist: a
strategy for each of runs 1 to 3; a later run plays the nearest earlier run's),
`career_humanist` and `career_rationalist` (the same for the other two axes: `search new
--axis 2`, `--axis 3`), or a checkpoint id ([checkpoints.md](checkpoints.md)). An entry records the rules revision and the config and
content hashes it was searched on, its seeds, what the search cost, and per run the best
strategy of each of the ten best line combinations it tried, with its score. `hh-sim strategy
show` prints it as play advice.

The expert (`agents::expert`) plays its axis's career entry (`strat=career`,
`strat=career_humanist`, ...; the Nationalist's where its own is not stored). `hh-sim
strategy read ID` plays the entry searched from that checkpoint when one is stored. A run
with no strategy stored plays `Strategy::default()`: the model's own choices.

**Stale, and out of routine work (Matt, 2026-12-03; 221).** A rules change does not
regenerate them, and nothing routine asks it to: reports carry no stale mark or warning.
An entry searched on another rules revision still plays (a strategy is only choices);
`strategy show`, `strategy read` and `strategy stale` mark it, for when Matt asks for the
expert. Only the rules revision decides it: an entry's config and content hashes are a
record. On request, one command regenerates every stored start (or the keys named), the career first, each on
the seeds and the axis it was searched on, through the held-out guard (below); it takes
only `--threads` and `--cold`:

```
cargo run --release -p hh-sim -- strategy regenerate [career_humanist ...] [--cold]
```

**Warm** (207). A career is searched for three runs with `--extend`: where the career found
leaves its last run's goal project unfinished on over half the search seeds, a run more,
searched (warm) from the found last run's strategy (decided on the find, not the stored
career: a run searched past a done goal plays another act). `search --warm`: each run starts from its stored
strategy (none: the nearest earlier run's) and tries each choice, lines then timing and
`learn`, one at a time under the career score (at most two passes), on what the run before
leaves; no `learn` branch. The guard refusing the warm result, or the stored career not
ending a run on every seed, falls back to the full search; `--cold` goes straight to it.

A checkpoint start is searched from the saved checkpoint as it stands (made by the
generalist since 221, so a stored checkpoint start predates today's checkpoints). A career's
search runs its `learn` branch itself (below), and a warm one tries `learn` both ways in
its timing pass: a stored `learn` is kept or dropped by the career score, never by omission.

## The search

Its stages, *The objective*, *Cost*, the `learn` branch and the held-out guard:
[strategies-search.md](strategies-search.md).

## Known weak

Accepted for now (Matt, 199 and 200); not to be chased without a new ruling.

- **The Nationalist's Telescope comes latest of the three** (titanium its last cost to
  fill; 207's reads on the three-run arc, run 3), more than a quarter later than before the
  Telescope's 207 costs. Not re-read since 288 made Act 1 one run.
- **The Nationalist's career researches Propellant Synthesis but never builds the
  simulations line** (200, on the three-run arc): its run 3 finished the Telescope without
  it; from `run3_telescope`, run 3 built the line (stored as `telescope_run`; 255 moved it).
  Not re-read since 288.
- **Goal growth looks one chain ahead** (199): it starts on a searched day, not when the
  model says the credit engine is big enough; the career score now picks that day by what
  the run after pays.

## Reading what it found

```
cargo run --release -p hh-sim -- strategy read telescope_run --seeds 8 --first-seed 101 --reference
```

plays the stored strategies on seeds the search did not see (it warns when one is the
search's own) and prints, per seed and as medians, each run's days, how it ended, the
credits it earned, what the goal was paid by cost and summed, and the goals done with the
day of the last. `--reference` adds the reference opening from the same starts;
`--plain` the player with no strategy; `--trace` the first seed's purchases with the
planner's note; `--try RUN=JSON` a strategy given by hand for one run; `--runs N` how
many runs of a `new` career. It ends with the wall time of the careers it played; a
speed read is `strategy read new --threads 1` (one career at a time).

**The arc per axis, held-out:** a `strategy read new` ends with the guard's `arc:` line
(each run's level as seeds done, the median career day of the last); under each run, its
goal project's costs as they filled (the seeds and median day of each, and which filled
last). A search a later item may replay: `--write --file experiments/results/<item>/found.json`,
committed (the read text alone can't replay it, 206).

**A content variant** (`--content DIR`, on `search` and `read`): the content files in
`DIR` stand in for the game's for that process (`content::set_variant`; never the game's
own content, which no test or build reads from there). A variant's search writes only to
its own file (`--file F`, with `--key K` for its name there): `--write` into the game's
file is refused. 197's variant and its read:
`experiments/results/197_skilled_player_search_then_fast_policy/`.

**Another build's player from the same starts.** `strategy read ID --dump DIR` writes the
reseeded saves as checkpoint files `ID_<seed>.json`; another build reads one with
`checkpoints vs ID_<seed> --dir DIR`.

**A refactor of the search, checked:** no test plays a search, so run `strategy search new
--seeds 1 --runs 1 --threads 3` (about a minute, writes nothing) on this build and on a
`scripts/baseline.py` copy of main, and diff the two outputs with the stderr seconds and the
last line's wall time cut: they match line for line when the search's choices are unchanged.
