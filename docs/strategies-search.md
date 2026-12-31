# The strategy search

How `hh-sim strategy search` finds the expert's strategies, its objective, cost and
guards. Split from [strategies.md](strategies.md) (what a strategy is, where they
live, what is known weak, reading what it found).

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

A checkpoint carries one seed. The search and the reads give it many futures by changing the saved
game's seed to the read's (`strategize::reseed`; every later draw is made from it, 634): the same
start, another future. What the save already holds stays: the run under way keeps its prices, and what
differs is every later run's, the scouts' next moves and the battles. So a read that
ends with the run it starts in is one sample however many seeds it is given, unless scouts are here or due or it reaches the arrival.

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
