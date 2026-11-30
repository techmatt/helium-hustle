# 177: the Deep Space Telescope as Act 1's capstone

Rules revision 57. The Telescope costs 1,000 credits, 100 titanium, 80 circuits and 300
science, with no `min_days`. Before this it cost 30,000 credits and 5,000 science, with
`min_days` 3,000.

## How the sizing moved

1. **The prompt's at-cap sizing.** Never shipped. At the caps a run would need about 20
   Smelters and 20 Fabricators.
2. **Matt's first answer (177-1).** 70% of the median window: 2,000 credits, 200 titanium,
   150 circuits and 750 science. In-run finishes: 1 of 6 on seeds 9-14 and 2 of 8 on seeds
   21-29 (`sizing2_*`).
3. **Matt's message #5275.** "Shrink the binding costs." 70% of the typical
   (Rationalist-length, about 300-day) window: 1,000 credits, 100 titanium, 100 circuits
   and 400 science. In-run finishes: 3 of 9 on seeds 31-39 (`sizing3_*`). The binding cost
   was credits: the player funded only credits past the next building's price, so none
   moved. After that came science, then circuits.
4. **Circuits 80 and science 300, credits from all on hand.** In-run finishes: 2 of 9 on
   seeds 41-49 (`sizing4_*`). Credits were still the binding cost.
5. **The same costs, credits funded at the cap.** In-run finishes: 1 of 9 on seeds 51-59
   (`sizing_final_costs_51_59.json`, table below). The player's own Fund line was taking
   the credits.
6. **No Fund line while the capstone is open.** In-run finishes: 3 of 9 on seeds 61-69
   (`sizing5_*`), the three Humanists, in 132-151 days. After 1.6 opens, Rationalist runs
   end in about 200-240 days and Nationalist runs in about 50-110.
7. **Final: halved, to 500 credits, 50 titanium, 40 circuits and 150 science.** The fresh
   read is on seeds 71-79 (`fresh_final.json`).

## Sizing (Matt's answer 177-1)

Each cost is about 70% of what a skilled run makes of that resource between 1.6's start
(1.5 completing) and the retirement that ends that run.

The skilled player is the axis skilled oracle, `oracle:profile=4,commit=k,plan=axis_<axis>_skilled`.
The `skilled` plan tier plays only run 1 well. Past run 1 it retires every 300 days.

`produce.py` plays each career with `hh-sim trace`. It then reads the run's `produced`
totals with `trace --at` at 1.6's start and the day before the run ends.

- `sizing_window_output.json`: seeds 9-14, the sizing read.
- `sizing_seeds_final_costs.json`: the same seeds on the final costs.
- `fresh_final.json`: seeds 21-29, the fresh read.

Each seed's axis is the seed mod 3 (0 Nationalist, 1 Humanist, 2 Rationalist).

What the sizing read found:

- **Output after 1.6 opens.** The daily output is about the same on every seed: about
  0.5 titanium, 0.5 circuits, 1.3-2.5 science and 5-7 credits a day.
- **Window length.** The window is what varies, from 122 to 2,215 days.
  - 1.5 completes near the end of run 2 (day 1,100-1,530).
  - Nationalist runs are forced to retire about 120 days later.
  - Humanist runs last 1,000-2,200 days more, because Dream holds boredom down.
  - Rationalist runs last 300-500 days more.
- **Sizing basis.** The costs are 70% of the median window's output (about 445 days),
  rounded.

## Final read (fresh seeds 71-79, final costs and player)

All 9 finish within the run 1.6 opens in.

| Seed | Axis | 1.6 opens (run 2 day) | Run 2 ends (day) | Telescope done | Days from 1.6 to done | Days left in the run when 1.6 opened |
|---|---|---|---|---|---|---|
| 71 | Rationalist | 1,107 | 1,350 | run 2 day 1,255 | 148 | 241 |
| 72 | Nationalist | 1,739 | 1,790 | run 2 day 1,789 | 50 | 49 |
| 73 | Humanist | 1,282 | 1,324 | run 2 day 1,307 | 25 | 40 |
| 74 | Rationalist | 1,108 | 1,351 | run 2 day 1,256 | 148 | 241 |
| 75 | Nationalist | 1,213 | 1,272 | run 2 day 1,271 | 58 | 57 |
| 76 | Humanist | 1,151 | 1,286 | run 2 day 1,249 | 98 | 133 |
| 77 | Rationalist | 1,111 | 1,339 | run 2 day 1,264 | 153 | 226 |
| 78 | Nationalist | 1,177 | 1,237 | run 2 day 1,234 | 57 | 58 |
| 79 | Humanist | 1,289 | 3,172 | run 2 day 1,795 | 506 | 1,881 |

On the Nationalist seeds and seed 73 the run ends one to three days after the Telescope
finishes. While the Telescope is being funded, the player doesn't retire as stale. Once it
is done, the stale retirement that had been held off fires. So on those seeds the funding
lengthened the run by up to about 60 days, and "within the run" holds partly because of the
player's own guard. Before the guard, Nationalist runs were forced to retire about 125 days
after 1.6 opened (day 1,302), and these Telescopes finished 50-58 days after 1.6, inside
that.

## Read at 1,000 credits, 100 titanium, 80 circuits and 300 science (seeds 51-59, before the Fund fix)

| Seed | Axis | 1.6 opens (run 2 day) | Run 2 ends (day) | Telescope done | Days from 1.6 to done |
|---|---|---|---|---|---|
| 51 | Nationalist | 1,189 | 1,302 | run 3 day 457 | 570 |
| 52 | Humanist | 1,309 | 1,710 | run 2 day 1,707 | 398 |
| 53 | Rationalist | 1,107 | 1,406 | run 3 day 333 | 632 |
| 54 | Nationalist | 1,176 | 1,302 | run 3 day 482 | 608 |
| 55 | Humanist | 1,281 | 3,605 | run 3 day 441 | 2,765 |
| 56 | Rationalist | 1,107 | 1,406 | run 3 day 335 | 634 |
| 57 | Nationalist | 1,177 | 1,302 | run 3 day 481 | 606 |
| 58 | Humanist | 1,528 | 3,467 | run 3 day 273 | 2,212 |
| 59 | Rationalist | 1,111 | 1,409 | run 3 day 387 | 685 |

Seed 52 alone finishes within the run 1.6 opens in. The other eight finish early in run 3,
on day 273-482.

Credits are what hold it back. On seed 55, late in run 2, the Telescope had its titanium
and science but only 2 of its 1,000 credits. The credits rate was at the cap. Programs run
at step 6 of the day, before projects drain at step 8, and the player's Fund and Buy Science
lines spend every credit first, so the drain finds none. The Telescope then finishes in run 3
only because a new run's programs spend less at first.

## Sim player changes (agent code, no rules)

- **Funding order.** The author never funded the Telescope. Conditional Logic came first
  in `PROJECTS`, and its credits were never funded: a non-pushed project gets a tenth of
  the credits past twice the target's price.
- **Capstones.** `CAPSTONES` now lists act capstones with their quests. While the quest is
  open, the capstone takes the non-`run` slot. Each cost is funded at a tenth of what is on
  hand a day, except credits, which are funded at the cap. That way each day's drain takes
  the day's income before the next look's purchases. Two earlier rules failed:
  - Funding only the credits past the target's price left zero credits progress on every
    short run.
  - Funding a tenth of the credits on hand also failed (seeds 41-49, `sizing4_*`): a look
    buys buildings first, so after one, 2 credits of 1,000 had been paid by day 3,500.
- **No stale retirement.** While the capstone is the project being funded, the run does not
  retire as stale. Before this, funding the Telescope stopped building, and a 300-day stale
  retirement ended every such run.
- **Rejected approaches.**
  - Funding at the caps from day 0 starved the run's economy: it never built.
  - Taking capped resources only once they were half full never took circuits, because the
    Research Labs use them.
