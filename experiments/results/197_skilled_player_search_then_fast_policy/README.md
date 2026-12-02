# 197: a skilled player that searches offline and plays fast

Rules 63, `main` at `fab697b`. Searches on seeds 1 to 6. Every read below is on seeds 201
to 208, which no search saw and which were first played for the final read (the item's
development reads used 101 to 108); the two run-3 bars and the careers are read again on
301 to 308 (`confirm.sh`), because one small rule went in after the first look at 201 to
208 (the spill rule, *What to know* below). `regenerate.sh` reruns the searches and reads
(about 20 minutes), `axes.sh` the other two axes, `old_player.sh` today's player beside
them; the printouts are in `reads/`, every median in `reads/summary.txt`. How it works:
[docs/strategies.md](../../../docs/strategies.md), [docs/planner.md](../../../docs/planner.md).

## The three hypotheses, traced

On the old player from `run3_telescope` (`reads/trace_old_planner_day248.txt`, and the code):

1. **Confirmed, and worse than stated.** The model's credit commands were "open commands
   that take energy alone", so Run Simulations (it spends ice) was not an income even once
   open, and no chain made a command's inputs. Liquid Cooling was weighed alone at a gain
   of 0.00. A Data Center was priced at Sell Cloud Compute's rate less its boredom: 2.07
   credits a day.
2. **Partly.** A chain's boredom did shorten the run in the model, but nothing without
   boredom was ever an earner, so the saving had nothing to act on. A launch chain with
   made fuel was proposed and priced at 4.17 a day (1.65 with fuel bought).
3. **Confirmed, with a second cause.** The rollout score ranked the goal's share left
   unpaid above credits. And with the goal out of reach the planner counted itself
   "pressed": with nothing critical to buy it bought nothing (the stop at day 494).
   With the rollouts simply off, the old player earned 5,940 and paid about 6,000.

A fourth cause none of them named: research is hidden until its group is revealed (a
Research Lab's first copy), and the model only saw shown research. From a run's start no
chain could reach Liquid Cooling at all.

## What the search found, as play advice

`reads/strategies.txt` has each start's strategy with the best of every other line the
search tried. In words, with what the player then does (`reads/trace_*.txt`, seed 201):

**Run 3 with the Telescope far out of reach (`run3_telescope`, 20,000 a cost).** Build
the engine first, pay late.

- Spare steps on the best credit command open: Sell Cloud Compute until Run Simulations
  can run, then simulations only. No pad, no launches.
- Days 0 to 60: two Excavators, a Smelter, a Solar Panel, a Fabricator. Days 110 to 205:
  a panel, a Research Lab, a Storage Depot, a second lab.
- A second Data Center by day 277, on Sell Cloud Compute while the science comes in.
  Liquid Cooling and Propellant Synthesis near day 290, an Ice Extractor on day 336: both
  processors on Run Simulations, 12 credits a day from day 340.
- More ice and panels, a third Data Center near day 495 (18 a day), a Recreation Dome
  near day 580, a fourth Data Center by day 650 (24 a day), a second Dome by day 740.
- Buy only what nets half again over its cost by the run's end; nothing after day 750.
- Pay nothing into the Telescope until 40% of the run (about day 680), then everything.
- The run lasts 1,707 days. Earned 31,463; paid 22,152: the whole 20,000 credits, and
  little of the rest (circuits 341).

**Run 1 from a new game.** Sell Cloud Compute only, no simulations. Follow the quests (a
pad by day 160, a Refinery near day 300), then a Fabricator, a lab and a second Data
Center by day 560, buying whatever pays back before the run ends. Pay Blueprint Archive
and Lunar Cartography together as they open. Both done by about day 985.

**Run 2 (rank 5).** Grow for the first 30% of the run without seating Fund: the base,
two labs for Fund's research, a second Data Center by day 240, both processors on Sell
Cloud Compute. Then seat Fund on one processor and buy nothing more. Rank 5 on day 1,141.

**Run 3 with the real Telescope (2,100 credits, 750 circuits).** It fits the run, so pay
from day 0 and hurry it: two Fabricators and two labs by day 310. Once the credits are
paid and nothing is being bought, stop Sell Cloud Compute: the steps idle, boredom slows,
and the Fabricators finish the circuits. Done on day 1,377.

**From `qa_voice` (run 1, day 617).** As run 1: Cloud Compute only; pay the two projects
from 60% of the run. Both done on day 1,184.

**The content variant** (`variant/`, made by `make_variant.py`: a simulation pays 3 for
2 ice, a Data Center costs 300, a Refinery makes 2 He-3, an Electrolysis Plant 2
propellant, a pad costs half). The best line changes: **a Refinery and a Launch Pad
first** (day 190), a second Refinery, then made fuel (a Fabricator, a lab, Propellant
Synthesis, an Ice Extractor, an Electrolysis Plant): 16 to 18 credits a day from launches
on one processor from day 800, no second Data Center, no simulations. A Dome near day
1,010. Pay from 75% of the run.

## Bar A: Matt's result

`hh-sim strategy read run3_telescope --seeds 8 --first-seed 201 --reference --plain`
(`reads/read_run3_telescope.txt`). Medians of 8, run 3 from the checkpoint to its forced end:

| Player | Days | Credits earned | Paid: circuits | credits | science | titanium | Summed |
|---|---|---|---|---|---|---|---|
| **The skilled player (197)** | 1,707 | **31,463** | 341 | 20,000 | 741 | 1,070 | **22,152** |
| The same, no strategy stored | 1,520 | 14,414 | 360 | 12,290 | 953 | 592 | 14,195 |
| Today's skilled player (`fab697b`) | 1,140 | 5,365 | 1,036 | 3,247 | 966 | 735 | 5,984 |
| The reference opening | 1,284 | 8,560 | 0 | 0 | 0 | 0 | 0 |
| Matt's second run (rules 62, a yardstick) | 1,700 | 16,069 | 416 | 10,242 | 2,207 | 899 | 13,764 |

Bar: at least 16,000 earned and 13,700 paid. **Met**, and the same on seeds 301 to 308
(`reads/confirm_run3_telescope.txt`). All eight seeds play alike: with no launches
nothing random is touched, so the median of 8 is one line of play.

## Bar B: somewhere it was not built for

One binary, no code change between them; each search found its strategy from the start it
was pointed at. "Today's skilled player" is `fab697b`'s build played from the same
reseeded saves (`old_player.sh`, `reads/old_player_*.txt`), and for the new game its own
`axes` read on the same seeds (`reads/old_player_career_axes.txt`).

| Start | Measure (median of 8) | Skilled (197) | Today's skilled | Reference opening |
|---|---|---|---|---|
| 1. A new game, run 1 | both projects done by run day | **985** (8 of 8) | 1,298 (8 of 8) | never (0 of 8) |
| | credits earned in the run | 9,399 in 1,108 days | about 10,980 in 1,416 days | 8,359 in 1,285 days |
| 2. `qa_voice` (run 1, day 617) | both projects done by run day | **1,184** (8 of 8) | 1,192 (8 of 8; a snapshot every 10 days) | never |
| | credits earned from the checkpoint | **6,755** | 6,720 | 4,835 |
| 3. The variant, `run3_telescope` | credits earned | **13,562** | 10,386 | 8,883 |
| | paid into the Telescope, summed | 7,582 | 7,655 | 0 |
| The same on seeds 301 to 308 | credits earned | **14,153** | 10,531 | 8,843 |
| | paid into the Telescope, summed | **8,275** | 7,735 | 0 |

- **1: met on the objective** (the same goals, about 310 days sooner), **not on credits**:
  the run is 300 days shorter. The objective ranks goals done and their day above
  credits; both are reported.
- **2: met, narrowly** (the same day within the old read's 10-day grain on four seeds,
  sooner on four; 35 more credits). This checkpoint is run 1 mid-run, not run 2 as the
  staging plan assumed.
- **3: met on credits (31% and 34% more); on the sum paid, level on the first seed set
  (1% less, ahead on 5 of 8 seeds) and met on the second (7% more).** Over the 16 seeds
  the medians are 8,046 against 7,713, ahead on 12 (`reads/pooled_variant.txt`). Today's
  player pays circuits, science and titanium into the Telescope from day 10 (3,040 of
  its 7,655); the new one holds them for growth until 75% of the run. The best line did
  change, and the search found it. The game's own run-3 strategy played on
  the variant earns 7,712 and pays 4,560 (`reads/read_variant_games_strategy.txt`): a
  strategy has to be searched on the content it is played on, and it was.

The whole three-run career from a new game (`reads/read_career.txt`): rank 5 in run 2 on
day 1,141 (today's: 1,132) and the real Telescope in run 3 on day 1,377 (today's: 1,542),
on 8 of 8 seeds for both players; 3,626 career days to the Telescope against 4,104. On
seeds 301 to 308 (`reads/confirm_career_nationalist.txt`): 1,139 and 1,377 on 8 of 8,
where today's player reaches rank 5 in run 2 on 6 of 8.

## The other two axes (past the bars)

Each axis has its own career strategies (`career_humanist`, `career_rationalist`,
searched the same way: `axes.sh`). Medians of 8, seeds 201 to 208 then 301 to 308:

| Axis | Measure | Skilled (197) | Today's skilled |
|---|---|---|---|
| Humanist | rank 5, run 2 day | **1,089** and **1,116** (8 of 8, 8 of 8) | 1,132 and 1,134 (8 of 8, 8 of 8) |
| | Telescope, run 3 day | 2,453 and 2,515 (8 of 8, 8 of 8) | **1,908** and **1,787** (8 of 8, 8 of 8) |
| Rationalist | rank 5 in run 2 | never: 96% of it (0 of 8, 0 of 8) | **day 1,132** and **1,133** (6 of 8, 6 of 8) |
| | Telescope in run 3 | never (rank 5 comes in run 3 on 3 and 4 of 8) | **day 1,414** and **1,406** (6 of 8, 6 of 8) |

- **The Humanist** reaches rank 5 sooner and the Telescope about 600 days later: its run
  3 holds boredom down with Dream for 2,500 days and pays slowly.
- **The Rationalist is behind**: no strategy the search can express reaches rank 5 in
  run 2. The Nationalist's fix was a boredom tool that lengthens the run (Domes); the
  Rationalist's tool spends the science Fund's research needs.
- **Why, and what was tried** (`tried_learn/`): runs 2 and 3 of a new career never see
  Propellant Synthesis (it shows after four shipments, or once any run has bought it), so
  they cannot make ice and never build the simulations engine run 3 builds from
  `run3_telescope`. Two rules were built to fix that: a strategy choice to buy research
  found this run for the runs after (`learn`), and the goal's own research waiting for
  the pay day. They fixed the Rationalist's run 2 (rank 5 on 7 of 8, day 1,121) and
  brought the Humanist's Telescope to day 1,467, but run 1 then missed its projects or
  the research on 2 of 8 and 1 of 8 seeds and the arc fell apart behind it: the Nationalist's
  Telescope on 5 of 8 and 3 of 8 seeds, the Rationalist's on none. Set aside, with the
  patch and its reads kept: the search needs more seeds, or a score for a run by what
  the next run does with it, before these rules are safe.

## Bar C: fast

- **Native:** a three-run career is 0.54 s on one thread (8 careers in 4.35 s,
  `reads/time_career_one_thread.txt`); today's takes about 80 s (the `Wall s` column of
  `reads/old_player_career_axes.txt`).
- **Wasm, as the page's autoplayer runs it** (`wasm_career.mjs`, `reads/wasm_career.txt`):
  a three-run career is about 380 looks and 0.85 s of player time in all; a look takes
  0.76 ms at the median, 8.4 ms at the 95th percentile, 43 ms at the longest. Today's
  first look alone played the rest of the run under every strategy (about 10 s native). The same careers end on the same days in wasm as natively.
- **A search:** 375 to 457 s for a new game's three runs (about 10,000 run-rollouts),
  135 to 156 s for a checkpoint's run (about 3,400), on six threads. `hh-sim checkpoints make` now takes
  under a second (it was about a minute).

## Bar D: nothing named

A test, `agents::roles::tests::the_skilled_player_names_no_content`, reads the eleven
source files the skilled player runs and fails on any string literal equal to the id of a
building, a command or a research of content (and on `fund_{`, `buy_{`, `promote_{`
templates). It passes. Before 197 those files named about 70 (123 with the builder and
the later-act hand). Rows are now found by the part they play (`agents/roles.rs`); a
second test pins today's answers. The plain author's research lists and the builder's
weights sit in `author/plain.rs` and `builder.rs`, on branches the skilled player does not
take. Still named: Act 1's projects and quests in the hand-written arc plan and the author
(`econ_arc.json`, `PROJECTS`, `CAPSTONES`).

## What to know when reading these

- The objective's "most paid" is the **sum** of each cost's paid share (bar A's
  reading), so against a goal out of reach the player pays credits and little else:
  circuits 341 of 20,000. The Telescope completes on its least-paid cost.
- The saved checkpoints were made by the old player and were not regenerated. Seed
  193001 still fits with the new one (rank 5 on run 2's day 1,140, the arc complete).
- Before the pay day a project takes only what a full store would spill (a capped
  resource within a tenth of its cap, at the rate the buildings make it). This rule went
  in after the first read on seeds 201 to 208 showed the variant's sum paid 4% behind
  today's player; it was checked on the search's own seeds (the variant's median sum
  7,777 to 8,093, bar A's unchanged) before it was kept, and every search was run again.
  Two wider rules were tried and removed: a tenth of a full store a day, and everything
  but credits from day 0. Both took what later pieces of a growth chain needed (bar A's
  sum fell from 22,144 to 14,688 with the second).
- Balance, reported only: a Solar Panel costs 1.5 times the last, so power is what
  bounds every line (the player stops at four processors); a pad with bought fuel is priced
  below Sell Cloud Compute; without a growth-first start run 2 reaches rank 5 within
  days of its forced end or not at all (today's player: day 1,132 of about 1,136; the
  same line without its rollouts: 98 to 99.7% on six of eight seeds).
