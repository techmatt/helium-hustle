# 614: a program's `energy` reads what the Resources panel shows

(618: every "Insight made" and "Insight kept" here reads low from timeline 2 on, by the Insight the timeline began with; `scripts/farm_pair.py` is fixed.)

Revision 275 against main 6e59e13f (274). The rule: `docs/rules/programs-readings.md`, *Energy*. A readout: nothing was tuned.

## The paired read

Seeds 8687-8734, `timelines --timelines 2 --ideology nationalist`, skilled, medium and casual.

**No tier moved: every career is byte for byte the same.** These players' code reads energy between days, where the
program's reading and the panel's always agreed, and it writes no program line with a condition on energy.

| Both sides | Credits k, t1 / t2 | Launches, t1 / t2 | Strength, t1 / t2 |
|---|---|---|---|
| skilled | 792 / 1,205 | 683 / 776 | 104 / 230 |
| medium | 757 / 1,158 | 654 / 788 | 104 / 201 |
| casual | 370 / 576 | 385 / 464 | 88.4 / 135 |

## The hands-free set

`configs/sim/handsfree/`, `handsfree --timelines 8`, seeds 8687-8710. Each career's mean over timelines 1 to 8; the
difference from before, its SE in brackets. "Floor 0" is the new rule with `--vars ENERGY_FLOOR=0`, a diagnostic that
changed only that.

| Measure | Before | After | After, floor 0 |
|---|---|---|---|
| credits k | 320 | -47.1 (5.24) | +1.77 (2.08) |
| net credits k | 248 | -42.6 (3.87) | +3.35 (1.71) |
| command credits k | 11.3 | -2.03 (0.26) | +0.37 (0.22) |
| launches | 255 | -8.19 (5.16) | +8.38 (1.00) |
| first launch day | 283 | +369 (19.1) | +47.6 (12.8) |
| strength | 85.3 | -3.13 (2.11) | +1.37 (0.76) |
| Insight made | 5,172 | -3,143 (60.5) | -864 (47.5) |
| alert % | 76.4 | -2.97 (0.64) | +0.09 (0.20) |
| days a building was short | 6,514 | -1,319 (121) | -284 (61.6) |

In timeline 1 alone launches fell by 49.9 (13.7), from 213. The other measures past 3 SE: mix %, Insight kept, Introspect
processors, talent points at the peak. The set wins no timeline on either side.

**The cause is `ENERGY_FLOOR = 30` in `earn.txt`.** Compute is sold and Introspect run only at `energy > 30`. Before, the
morning's solar output counted toward the 30; now 30 must be left over from the day before, so the lines run on fewer
days, and the opening waits longest for its credits. With the floor at 0 the lost credits, launches and strength come back.

## The other thresholds, re-read and left

- `ENERGY_FLOOR = 30`: its comment gives the reason as "at 0 energy nothing can be built", a stock to keep, not solar output.
- `energy > 60%` in `economy.txt`; `energy < 50%`, `< 60%` and `INTRO` (25, 40 or 60%) in `configs/sim/achievements/`: shares
  of the cap, none set around the panels.

## Files

`check.mjs`: the browser check (its header says how to run it).
