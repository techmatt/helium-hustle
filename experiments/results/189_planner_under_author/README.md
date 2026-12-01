# 189: the planner under the author

The player: the program author with the `econ` knob, `crates/hh-sim/src/agents/planner/under.rs`
(docs/planner.md). Rules 61, no rules or content change. Dev seeds 100-139; fresh seeds
3284-3507 (taken in the ledger, docs/simulator.md): 3404-3507 are the final code's, the
earlier ones read earlier freezes of the same player (below).

## The reads

```sh
hh-sim axes --skills econ --axes <axis> --seeds 8 --first-seed S --window 100000 --follow --last-run 3 --reference --max-ticks 20000   # fresh_<axis>_<S>.txt
hh-sim axes --skills skilled --axes <axis> --seeds 8 --first-seed S --window 100000 --follow --last-run 3 --reference --max-ticks 20000   # skilled_<axis>_<S>.txt
hh-sim axes --skills econ --axes rationalist --seeds 8 --first-seed 100 --window 100000 --follow --last-run 3 --reference --knobs line=2 --max-ticks 20000   # forced_line_rationalist_100.txt (and humanist, first seed 3492: forced_line_humanist_3492.txt)
hh-sim trace --economy --every 100 --agents author:econ=1,cond=0,commit=1,plan=configs/sim/plans/econ_arc.json --first-seed 3404 --seeds 1 --retirements 3 --max-ticks 9000   # trace_career_nationalist_3404.txt
```

Each `fresh_*.txt` is a read whole: the per-seed rows under *Against the reference opening*,
the bars under *Bars (189)*. About 4 minutes a read (release build, 6 threads).

## The bars (medians over 8 fresh seeds; the reference opening from the same start beside each)

| Axis | Seeds | Run 1 credits a day (player / reference) | Run 3 credits a day (player / reference) | Run 3 launch share (player / reference) | Arc held | Bars met |
|---|---|---|---|---|---|---|
| Nationalist | 3404-3411 | 10.7 / 6.3 | 25.3 / 7.2 | 85% / 57% | 8 of 8 | all four |
| Nationalist | 3428-3435 | 10.8 / 6.3 | 23.6 / 7.1 | 84% / 57% | 8 of 8 | all four |
| Nationalist | 3484-3491 | 10.9 / 6.4 | 27.0 / 7.3 | 84% / 58% | 8 of 8 | all four |
| Humanist | 3452-3459 | 10.9 / 6.5 | 13.2 / 6.8 | 71% / 55% | 8 of 8 | all four |
| Humanist | 3460-3467 | 10.8 / 6.5 | 12.1 / 7.0 | 56% / 56% | 8 of 8 | all four |
| Humanist | 3492-3499 | 10.7 / 6.3 | 11.5 / 7.0 | 48% / 56% | 8 of 8 | three (launch share missed) |
| Rationalist | 3468-3475 | 10.9 / 6.4 | 8.7 / 6.7 | 0% / 54% | 8 of 8 | three (launch share missed) |
| Rationalist | 3476-3483 | 11.2 / 6.4 | 9.2 / 6.9 | 0% / 55% | 8 of 8 | three (launch share missed) |
| Rationalist | 3500-3507 | 10.7 / 6.3 | 8.7 / 7.2 | 0% / 57% | 8 of 8 | three (launch share missed) |

The first axis is the Nationalist: 3404-3411 is the done-when read, the other sets are the
"more seeds" reads. Pooled over each axis's 24 seeds: Nationalist run 3 24.3 a day, share
84%, every seed over half; Humanist 12.2 a day, share 56%, 15 of 24 seeds over half;
Rationalist 8.8 a day, share 0%, 4 of 24 over half; the arc on 24 of 24 for each.

The old skilled players on the same seeds (`skilled_*.txt`): run 1 10.8, 9.2 and 10.1 credits
a day (Nationalist, Humanist, Rationalist), run 3 4.8, 4.8 and 4.6 (under the reference),
launches 0%, the arc on 8 of 8 each. Their reference starts after their own first look of
run 3 (docs/planner.md), so their run-3 pairing is a little rougher than the new player's.

### Earlier freezes (each on its own fresh seeds; the same four bars)

| Freeze | Nationalist | Humanist | Rationalist |
|---|---|---|---|
| 1:11am (3284-3331) | 9.4, 16.3, 78%, 8/8; 9.4, 13.2, 77%, 8/8 | 9.0, 12.6, 72%, 8/8; 9.3, 12.1, 69%, 8/8 | 8.9, 8.4, 0%, 7/8; 9.1, 9.0, 0%, 7/8 |
| 1:50am (3332-3355) | 8.1, 12.0, 74%, 8/8 | 9.5, 10.1, 50%, 8/8 | 9.5, 9.0, 0%, 8/8 |
| 2:56am (3356-3403) | 8.9, 21.1, 84%, 8/8; 9.4, 21.8, 84%, 8/8 | 9.6, 14.4, 65%, 8/8; 9.4, 14.0, 69%, 8/8 | 9.5, 9.0, 0%, 8/8; 8.8, 9.0, 0%, 8/8 |
| 4:47am (3404-3451) | the final code's (above) | 10.6, 10.0, 45%, 8/8; 10.7, 13.4, 72%, 8/8 | 10.6, 8.6, 0%, 8/8; 10.7, 8.6, 0%, 7/8 |

(Run 1 a day, run 3 a day, run 3 launch share, arc.) The Nationalist met all four bars on
every set of every freeze. The Humanist's launch share moved between 45% and 72% across
ten sets, over half on seven. Their files are in the kept folder, not here.

## What the trace found

Matt's arithmetic (two Refineries alone should pay about 20 a day) and 188's 8.4 a day were
both right, about different prices:

- **An unpromoted pad pays about a quarter of its face value.** The reference opening's two
  Refineries bring about 4 credits a day of launch pay (57% of 7.2 a day in run 3): under 3
  credits a Helium-3 against a base value of 10. Speculators and launch saturation hold
  demand near 0.25 to 0.3. A processor on Sell Cloud Compute earns 5 a day, so at that price
  a Refinery line is worth less than a Data Center, and the model said so.
- **Promote is the engine.** With Trade Promotion bought and one processor on the author's
  market program, a full Helium-3 pad pays about 1,300 credits (seed 3404, run 3: 18,367
  credits for 14 shipments, then 21,829 for 16): Promote adds 0.03 demand a step, fades
  0.001 a day and has no ceiling of its own, so one processor pins demand at its cap. Two
  Refineries then pay about 25 a day. Getting there takes the speculators' arrival (their
  pressure passes its first mark only above roughly 7 credits a day of income: one
  processor's 5 a day never gets there), Market Awareness and Trade Promotion (800 science),
  a second processor.
- **What capped 188's planner and the old skilled players was steps, then price.** Both sat
  on one processor for most of a run (the old skilled run 3: one Data Center throughout, so
  4.8 a day is one processor's Cloud Compute less its loads); with one processor the market
  program never runs.
- **Energy is the wall.** A run can hold nine Solar Panels: the tenth costs 231 titanium, and
  the ninth Storage Depot that would hold it costs more regolith than eight depots store. A
  model that ignored it overbuilt, the engine starved the labs first, and the Telescope
  never got its science. No chain may now take the energy spare below zero, and the
  boredom tool's processors are counted (a Humanist's Dream program took the labs' energy:
  one Telescope finished on day 2,415 with 17,000 credits unspent).
- **Fund's steps take every credit** (a Fund step runs whenever its 5 credits are there), so
  with Fund seated nothing else was ever affordable; the same for a project at its cap. Both
  now leave a pending purchase its price.

## The player's career (seed 3404, Nationalist; `trace_career_nationalist_3404.txt`)

- **Run 1** (1,185 days, 10.7 credits a day): quests 1.1 to 1.4 by days 60, 220, 445 and 625;
  Blueprint Archive on day 871, Lunar Cartography on day 1117.
- **Run 2** (1,380 days): Fund's research on day 610, Trade Promotion on day 1240, its first
  launch over 1,000 credits on day 1300, rank 5 on day 1370.
- **Run 3** (2,758 days, 30.0 credits a day, 90% from launches): a pad and a Refinery beside
  the Telescope's makers by day 400; Market Awareness on day 590, Trade Promotion on day
  1060; the Telescope done on day 1675; two pads, two Refineries, two Data Centers and four
  Recreation Domes at the end, 58,891 of 65,531 credits from 49 shipments by day 2,400.

The engine chose the strategy every 150 days from the model's six (an export line or none,
ahead of the goal's baskets or behind them, growth patient or not).

## Where the measure and the goal part

- **The Rationalist's launch share** (0% on every set). Its run 3 ends near day 1,000 to
  1,400: Theorize, its only boredom tool, spends 20 science a step (about five times Dream's
  cost a point of boredom, counted in the energy behind each: not measured), so no run is
  long enough for Promote to pay, and the rollouts say so. With the export line forced (`line=2`, dev seeds 100-107,
  `forced_line_rationalist_100.txt`) launches pay 58% of run 3, but run 3 drops from 8.6 to
  7.3 credits a day and the arc holds on 5 of 8 seeds. The goal (credits, the arc) wins; both
  are reported.
- **The Humanist's launch share** is over half on two of the final three sets (71%, 56%,
  48%). Its Dream program takes two or three processors and 16 to 24 energy a day once
  boredom passes a third of its cap, and on about a third of seeds (9 of 24) no export line
  gets going in time: launches pay under half there. On seed 3492 the rollouts say why: with
  a line the Telescope is not finished (7 of 9 goal steps against 9) until day 900, and
  after it the line's run pays a little less than none (9,100 to 10,100 credits a day x
  1,000 against 10,700) before the run ends near day 2,100. Forcing the line on that set
  (`line=2`, `forced_line_humanist_3492.txt`) drops run 3 from 11.5 to 6.6 credits a day
  (under the reference), launch share to 47% and the arc to 2 of 8: the goal wins here too.
- **Run 2's credits a day are not a bar,** and the strategy score for a run its plan retires
  is the fewest days.

## Tried and taken out

- Weighing exports at the demand Promote would bring before it is open (a `prospect` knob):
  the model still preferred Data Centers, and run 1 lost about 2 credits a day.
- Pausing every maker at its cap to free energy: counted as absent, the chains bought another
  of it (nine Excavators in one run 2). Only the labs pause.
- A 240-day fork scored on credits alone for the purchase: it bought growth the goal paid
  for (the Humanist arc fell to 6 of 8 on dev seeds). The purchase fork plays the run out
  and is scored as the strategy fork is.
- Growth ahead of a step the goal can't move without (`growth_first`): no gain on dev seeds.
- Counting side quests with the main line in a rollout's score: a promoted launch's side
  quest outranked a rank 97% reached, and three Rationalist run 2s gave up their rank. Side
  quests rank under the main goal's progress now.
