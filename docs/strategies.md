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

`configs/sim/strategies.json`, built into `hh-sim` and the wasm (the live autoplayer reads
no files). One entry a **start**: `career` (a new game committed to the Nationalist: a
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

`hh-sim strategy search START` plays the expert to the end of the run on every
search seed under each candidate, and keeps the best, in two stages; a new career's
search then runs the `learn` branch (below) after run 1.

1. **The run alone.** Every combination of the line choices (`earn`, `export`, `tool`,
   `shortcuts`, `rest`) at three pay-in days; then, from each of the best four, the timing
   choices one at a time, the others held, until a pass changes nothing. Scored on the run
   by itself (below, *The run's own score*).
2. **The career** (200). A shortlist: the best strategy of each of the six (`--shortlist N`,
   at most ten) best line
   combinations, each with and without `learn`, goal growth never, from the start or from
   30%, and pay-ins from its own day or from 60%; then the timing choices and `learn` one
   at a time from the best of them, at most two passes. Each candidate is scored by the
   career it leaves (*The objective*); the best wins. `--run-only` skips this stage. Its
   run-1 log line's `the last on day N of the career` is a day past run 1's end; a day
   inside run 1 means the tail stopped at run 1 (203's bug): stop the search.

The values come from content: every credit command, every good a Promote command names.
For `new`, each run is searched from the states the runs before it leave on each seed.

A checkpoint carries one seed. The search and the reads give it many futures by restarting
every RNG stream of the saved game from the read's seed (`strategize::reseed`): the same
start, another future. Until something random is touched (a launch's demand, an event) two
seeds play alike.

**The objective** (Matt, 197, 199 and 200): a run is judged by what the runs after it do
with what it leaves. The career stage plays the candidate's run, then the later runs of
the search (a career's on the strategies stored for them, a checkpoint's next run on the
candidate's own), and one run more while the goal is still open at the last of them.
Compared in this order over the seeds' sum:

1. the main quests and kept projects done by the last run's end;
2. the day the last of them was done, counted from the searched run's start (the fewest);
3. for a goal still open then, the shares of its costs paid, summed (a cost paid in full
   takes no more, so a run that fills one leaves the next run to pay the others): growing
   the engine first wins where that brings the goal closer over the career;
4. its least-paid cost; the side quests done; the searched run's own credits.

Research that pays only in a later run (`learn`) and an engine grown before paying a
goal the run can't finish are judged this way, without naming either.

*The run's own score* (stage 1, and what `tried` lists): the goals done by the run's end;
the fewest days to the last; for a goal still open, its least-paid cost (the lowest paid
share among the costs of the quest's project; a rank: the run's best score over the
rank's), then the shares summed; the side quests; the credits earned.

**Cost** (six threads, a quiet box). 207, the Nationalist's four runs on 6 seeds: warm about
3 minutes (about 1,250 career rollouts), cold about 18 (about 17,000). 203: a new game's three runs with the `learn` branch
about 17 minutes (about 20,000 run-rollouts; the branch's second search of runs 2 and 3
about 40% of them, none when run 1 keeps `learn` itself); a checkpoint start about six
minutes on four threads (200). With `--shortlist 10` (206): about 17 minutes on 6 seeds,
27 on 10, 42 on 16.

**The `learn` branch** (200; in the search since 203). The career stage scores run 1
against the runs after as they are stored, and those were searched without the research
`learn` buys, so it can miss a career that wants it. A new career's search therefore,
after run 1, searches runs 2 and 3 on run 1 as kept, and, when run 1 was kept without
`learn`, plays run 1 again with it and searches runs 2 and 3 again on what that leaves.
Each whole career is scored from the start by the career score on the search's seeds;
the better is kept (a tie: without `learn`), and run 1's `tried` list says which with
both scores. `--other F` writes the career not kept to `F`, for a held-out read of both.
Progress goes to stderr as each stage and run finishes. `--try 1=JSON` (a run given by
hand) and `--run-only` skip the branch.

**The held-out guard** (206). Before `--write` stores what a search found (and so in every
`regenerate`), it plays that and the entry stored under its key on the guard's 16 fixed
seeds (`GUARD_FIRST`, `strategize/guard.rs`; docs/seeds.md), each for as many runs as the
longer of the two, and prints both reads, counted on the career's goals (207; a run that
only pays into a project breaks no arc): each run's level is the main quests and kept
projects done by its end on the median seed, the higher of the two reads'; per run, the
seeds that had done that many, and the median career day the last run's level was reached.
It refuses to store, saying why, when in any run any number of goals (not
only the level) is reached on fewer seeds, or on as many everywhere with a later median
day; a tie stores. A refused `search` exits with a failed check;
`regenerate` keeps the stored entry (restamped to the current revision when stale: the
guard just played it on these rules) and goes on to the next. The entry
stored records both reads (`held_out`, shown by `strategy show`). `strategy read` prints
the same arc line and warns on the guard's seeds. Searches choose on the guard's seeds, so
a final read of what was stored takes fresh ones. Given every run by `--try`, a search
searches nothing and only the guard runs (seconds): how a hand-made career is checked.

## Known weak

Accepted for now (Matt, 199 and 200); not to be chased without a new ruling.

- **The Nationalist's Telescope comes latest of the three** (run 3, titanium its last cost
  to fill; 207's reads), more than a quarter later than before the Telescope's 207 costs.
- **The Nationalist's career researches Propellant Synthesis but never builds the
  simulations line** (200): its run 3 finishes the Telescope without it. From
  `run3_telescope`, run 3 built the line (stored as `telescope_run`, run 3's; 255 moved it).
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
