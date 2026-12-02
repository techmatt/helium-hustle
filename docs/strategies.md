# Strategies

How the skilled sim player decides what a run is for (Matt, 2026-12-01; 197, 199; the
rulings: [rulings/sim-players.md](rulings/sim-players.md)). It is the one way this repo
plays skilled. Two parts: a **search** that runs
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

A checkpoint start is searched from the saved checkpoint as it stands, and the
checkpoints are made by the Nationalist career's player. When the checkpoints are stale
too, the order that searches each start once is the career (`strategy search new --seeds
6 --write`), `checkpoints make`, each checkpoint start, then the other axes:
`experiments/results/199_skilled_player_bake_in/search.sh`.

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

**The objective** (Matt, 197 and 199), compared in this order over the seeds' sum:

1. the main quests and kept projects done by the run's end;
2. the day the last of them was done (a goal that can finish: the fewest days);
3. for a goal still open, its **least-paid cost**: the lowest paid share among the costs
   of the quest's project, the one it completes on (a rank: the run's best score over
   the rank's; a run whose quest is neither: none);
4. the paid shares summed (the quest's project's, plus every other kept project's);
5. the side quests done; the credits earned.

*Default (197, open):* "what the run leaves that the next one keeps" is read as lines 1
and 5's kept things, not a value for the next run's play.

Credits earned come last: against a goal out of reach the best strategy stops growing
its credit income once credits are no longer the least-paid cost (199, held-out seeds, from
`run3_telescope`: 5,300 earned and every cost at least 3.9% paid, where the sum
objective's strategy earned 9,200 and paid no science; from the save Matt played, 10,400
and 7.0% against 31,500 and 1.7%).

**Cost** (199, four or five threads): a search plays 3,600 to 4,100 runs for each run it
searches, about four minutes; a new game's three runs about ten.

## Known weak

Accepted for now (Matt, 199); not to be chased without a new ruling.

- **The Rationalist misses rank 5 in run 2** (96% of it on 16 of 16 held-out seeds; rank 5
  in run 3 on 7), and **the Humanist's Telescope comes late** (run 3, day 1630, median).
  The Nationalist arc missed on 1 of 16 held-out seeds (3540: run 1 ran long). The reads:
  199's write-up.
- **A new career never researches Propellant Synthesis** (199), so no run of it has ice,
  and none builds the simulations line; `run3_telescope`, made by this player, earns 5,300
  to 10,600 where the save Matt played (the older player's, which had bought it) earned
  16,000 and more. It shows only after a run's fourth shipment, or once bought in an
  earlier run: run 1 ships but no chain through it pays back there, and runs 2 and 3 ship
  nothing, so it never shows. The next player item (Matt, 199).
- **What was tried** (197): a strategy choice to buy research for the runs after (`learn`)
  and the goal's own research waiting for the pay day. They fixed both and broke run 1 on
  some seeds. The patch and its reads:
  `experiments/results/197_skilled_player_search_then_fast_policy/tried_learn/`. The
  search needs more seeds, or a score for a run by what the next run does with it, first.
- **Goal growth looks one chain ahead** (199): it starts on a searched day, not when the
  model says the credit engine is big enough, so the searched day swings the result (the
  save Matt played: 7.0% least-paid and 10,400 earned from 30%; 3.7% and 33,300, the
  credits paid in full, from 40% with pay-ins from 40%).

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
