# Strategies

How the skilled sim player decides what a run is for (Matt, 2026-12-01; 197; the rulings:
[rulings/sim-players.md](rulings/sim-players.md)). Two parts: a **search** that runs
offline, for minutes, and a **player** that plays what the search found in well under a
second a run, with no rollouts of its own. The player and its model:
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
| `pay_from` | Percent of the run's expected days before which nothing is paid into a project and Fund is not seated: the run grows first. (What a full store would spill is paid meanwhile, and paying starts sooner where a project's most a day would leave something unpaid at the run's end.) |
| `fit`, `margin` | Growth's patience: a purchase is made when the days to afford it plus the days to pay it back fit `fit` percent of the days left, and it nets `margin` percent over its cost by the run's end. |
| `procs` | Processors a line's chain may add ahead. |

The ids a strategy names (a command, a good) are data the search found from content. No
code names one ([planner.md](planner.md), *Names*).

## Where they live

`configs/sim/strategies.json`, built into `hh-sim` and the wasm (the live autoplayer reads
no files). One entry a **start**: `career` (a new game committed to the Nationalist: a
strategy for each of runs 1 to 3; a later run plays the nearest earlier run's),
`career_humanist` and `career_rationalist` (the same for the other two axes: `search new
--axis 2`, `--axis 3`), or a checkpoint id ([checkpoints.md](checkpoints.md)). An entry records the rules revision and the config and
content hashes it was searched on, its seeds, what the search cost, and per run the best
strategy of each of the ten best line combinations it tried, with its score: a balance
read as it stands. `hh-sim strategy
show` prints it as play advice.

The skilled player (`agents::skilled`) plays its axis's career entry (`strat=career`,
`strat=career_humanist`, ...; the Nationalist's where its own is not stored). `hh-sim checkpoints vs ID`
and `hh-sim strategy read ID` play the entry searched from that checkpoint when one is
stored. A run with no strategy stored plays `Strategy::default()`: the model's own choices.

**Stale.** A rules change does not regenerate them. An entry searched on another rules
revision is stale: it still plays (a strategy is only choices), `strategy show` and
`strategy read` mark it, and `python scripts/warning_checks.py` reports it (kind
`checkpoints`). One command regenerates every stored start, the career first, each on
the seeds and the axis it was searched on:

```
cargo run --release -p hh-sim -- strategy regenerate
```

A checkpoint start is searched from the saved checkpoint as it stands; when the
checkpoints are stale too, regenerate the career alone first (`strategy search new
--seeds 6 --write`), then `checkpoints make`, then `strategy regenerate`.

## The search

`hh-sim strategy search START` plays the skilled player to the end of the run on every
search seed under each candidate, and keeps the best. First every combination of the line
choices (`earn`, `export`, `tool`, `shortcuts`, `rest`) at three pay-in days; then, from
each of the best four, the timing choices one at a time, the others held, until a pass
changes nothing. The values come from content: every credit command, every good a Promote
command names. For `new`, each run is searched from the states the runs before it leave on
each seed.

A checkpoint carries one seed. The search and the reads give it many futures by restarting
every RNG stream of the saved game from the read's seed (`strategize::reseed`): the same
start, another future. Until something random is touched (a launch's demand, an event) two
seeds play alike.

**The objective** (Matt, 197), compared in this order over the seeds' sum:

1. the main quests and kept projects done by the run's end;
2. the day the last of them was done (a goal that can finish: the fewest days);
3. what is paid into what is still open: each cost's paid share of the quest's project,
   summed (a rank: the run's best score over the rank's), plus every other kept project's;
4. that project's least-paid cost; the side quests done; the credits earned.

*Default (197, open):* line 3 is the sum, not the least-paid cost the project completes
on, and "what the run leaves that the next one keeps" is read as lines 1 and 4's kept
things, not a value for the next run's play.

**Cost** (197, six threads): a search plays about 3,300 runs for each run it searches,
two to three minutes; the write-up has the measured times
(`experiments/results/197_skilled_player_search_then_fast_policy/`).

## Reading what it found

```
cargo run --release -p hh-sim -- strategy read run3_telescope --seeds 8 --first-seed 101 --reference
```

plays the stored strategies on seeds the search did not see (it warns when one is the
search's own) and prints, per seed and as medians, each run's days, how it ended, the
credits it earned, what the goal was paid by cost and summed, and the goals done with the
day of the last. `--reference` adds the reference opening from the same starts;
`--plain` the player with no strategy; `--trace` the first seed's purchases with the
planner's note; `--try RUN=JSON` a strategy given by hand for one run; `--runs N` how
many runs of a `new` career. It ends with the wall time of the careers it played.

**A content variant** (`--content DIR`, on `search` and `read`): the content files in
`DIR` stand in for the game's for that process (`content::set_variant`; never the game's
own content, which no test or build reads from there). A variant's search writes only to
its own file (`--file F`, with `--key K` for its name there): `--write` into the game's
file is refused. 197's variant and its read:
`experiments/results/197_skilled_player_search_then_fast_policy/`.

**Another build's player from the same starts.** `strategy read ID --dump DIR` writes the
reseeded saves as checkpoint files `ID_<seed>.json`; another build reads one with
`checkpoints vs ID_<seed> --dir DIR`.
