# 221: the generalist player

Matt's rulings of Dec 3 (docs/rulings/sim-players.md): a boring, heuristic default player
(`agents/generalist.rs`, its special cases in `agents/generalist/cases.rs`); the
search-then-play player is now the expert, run on request.

## The bar: the Telescope by run 5 — unmet

Fresh seeds 3663-3678 (docs/seeds.md), `hh-sim generalist --seeds 16 --first-seed 3663
--runs 10 --max-ticks 60000`, release build, rules revision 66:

| Tier | Telescope by run 5 | Rank 5 (1.5) | Telescope (1.6) | Furthest otherwise |
|---|---|---|---|---|
| skilled | 0/16 | 12/16, median run 4 (two in run 5) | 12/16, median run 8 | rank 4 every run (4 seeds) |
| medium | 0/16 | 0/16 | 0/16 | 1.4 in run 1; rank 4 a run at best |
| casual | 0/16 | 0/16 | 0/16 | 1.3 at run 2 day 1101; 1.4 never |
| expert (for scale) | 16/16 | 16/16, run 2 | 16/16, median run 3 | |

Every skilled career does Act 1's first four quests in run 1 (1.4 at day 861-988). Files:
[fresh_read_3663-3678.txt](fresh_read_3663-3678.txt),
[expert_3663-3678.txt](expert_3663-3678.txt); the dev seeds 1-8 it was tuned on:
[dev_read_1-8.txt](dev_read_1-8.txt) (skilled 4/8 rank 5 in run 4, Telescope run 8).

## Why rank 5 comes late

Rank 5 needs a score of about 725 inside one run (the score falls about 90% across a
retirement). Fund costs 5 credits and a processor step for +1, so the rank is bought at about
one point a day by one funding processor, from the day the Fund research (400 science) is
done to the run's end. The generalist's runs 2+ open slowly (research wiped: blueprints
bought again, then labs), reach the Fund research around day 440-670, and end at about
day 1090-1260 by boredom (dev-seed traces, `hh-sim trace --at`): 450-700 points. The expert gets there in run 2 because its run 1
finishes the Blueprint Archive (blueprints carried over) and its run 2 is lean (two Data
Centers, two labs, Fund from about day 415, a Recreation Dome for a longer run).

What moved it (dev seeds): Fund at half the processors (`fund_share` 50), pausing Fund while
saving for a processor, the objective's project taking credits before buildings (the
Telescope from run 8 instead of never), Recreation Dome Blueprints as a table row and the
boredom-cap rule (longer runs). What did not: labs before the second processor, more labs
(patience), a run-1 project standing in for a late rank (the Archive never finished: the
growth rules spent the credits), the export line ahead of the rank (rank 2), saving for the
boredom-cap building (rank 3). Next candidates: finish the Blueprint Archive in run 1 (the
expert's lever), and a run-2 export line under a rank so Fund has credits for a second
funding processor.

## Wiring

- Skilled, medium and casual (`agents::{skilled, medium, casual}`) are the generalist; the
  expert is `agents::expert`. The live autoplay's toolbar adds "expert", last.
- Checkpoints are the generalist's (seed 193001: rank 5 in run 4, arc complete); the full
  lane's `stale_checkpoints_are_rebuilt` rebuilds them when the rules revision, config or
  player spec moves. `run3_telescope` is now "Telescope opens" (run 4 on that seed).
- Kept on the expert: the hands-off measure's runs before `if` (its loadout needs the
  Blueprint Archive the expert finishes in run 1: on the generalist its run 2 never
  researches), and the debug autopilot's drivers (side content and later acts).
- The strategies-stale warning is gone from `scripts/warning_checks.py`.
