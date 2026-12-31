# 612: timeline 1's reinforcements grow, and no battle ends by a clock

The rule: [rules/arrival.md](../../../docs/rules/arrival.md). Rules revision 273.

- `sweep.mjs t1`: 605's staged fights (its fleets, mixes, hulls, intel ranks and seeds: 2,448) plus 24 with fleets of
  80 and 150 ships, through the page's wasm.
- `sweep.mjs later <folder>`: 1,008 fights of waves 1 to 3 in a later timeline, against main's wasm in `<folder>`.
- `check.mjs t1` and `check.mjs won` (`HH_URL`, a `vite preview`; ~40 s each): the card, the summary and the speed bar.

## Timeline 1

2,472 fights. Every one ends with Earth's fleet gone, none near the 6,000 s cap. "Over the wave" is the fleet's
strength over the first group's.

| Fleet over the wave | Fights | Groups after the first: median | most | Seconds: median | longest | Swarm's total below the fleet's |
|---|---|---|---|---|---|---|
| 0 to 0.8 | 1420 | 0 | 1 | 13 | 40 | 0 |
| 0.8 to 1 | 112 | 0 | 1 | 25 | 46 | 0 |
| 1 to 1.25 | 144 | 1 | 2 | 40 | 59 | 22 |
| 1.25 to 1.5 | 100 | 2 | 3 | 53 | 75 | 0 |
| 1.5 to 2 | 128 | 3 | 4 | 66 | 84 | 0 |
| 2 to 3 | 170 | 4 | 6 | 87 | 116 | 0 |
| 3 to 5 | 174 | 6 | 8 | 115 | 143 | 0 |
| 5 to 10 | 152 | 9 | 11 | 143 | 182 | 0 |
| 10 to 20 | 60 | 11 | 13 | 177 | 199 | 0 |
| 20 up | 12 | 14 | 19 | 199 | 246 | 0 |
| all | 2472 | 0 | 19 | 17 | 246 | 22 |

605's fleets reach 23.6 times the wave; the 150-ship ones 88.9 times.

**The swarm's total read below the fleet's in 22 fights** (0.9%). In all 22 the first group won while the fleet was
up to 1.25 times as strong; after the wave had come again it never did.

## Everything else

- **Later timelines:** 1,008 fights (650 lost, 358 won), the same as main's in every one, state fingerprints
  included. None stalled; the longest took 40 s.
- **The calendar game:** `hh-sim timelines --timelines 2` on seeds 9001 and 9002 gives main's output exactly, wall time aside.

## In the browser

- **A timeline 1 fight, 24 light ships.** The wave came again three times. The card read 100, 125, 156, 195, with
  "(100 × 1.25 stronger)", then 1.56 and 1.95. The summary's Reinforcements row read 476 = 125 + 156 + 195.
- **Pause**, sampled six times over 5 s mid-fight and over 3 s in the countdown: no pixel of the picture
  changed, the battle's time and Earth's turn stood still, and Resume went on from there. (On the GPU about 400 pixels
  come out a faint shade different at each redraw, so the check draws the canvas off it.)
- **3x** played the same won wave in 3.2 s against 10.2 s at 1x, to the same ending and result fingerprint.
- **The cap,** tried once on a throwaway build with `max_ticks` 30: the game paused before the arrival and its notice gave
  the engine's message; no battle or result showed.
- **After Continue** the bar had the game's speeds back with 10x on, as before the battle, and the days went by at that rate.
