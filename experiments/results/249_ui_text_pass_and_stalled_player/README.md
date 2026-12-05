# 249: the bottom bar's calendar, the autoplayer's settings in Options, a text pass, and the Act 2 stall

## The stall

Matt's career (playlog `2026-12-04_21-44-34_7617d2_seed-0`, the Skilled autoplayer with
Ideology None from day 7) retired runs 5, 6 and 7 by the generalist's stale rule at about
day 800. `hh-sim trace --agents generalist:commit=1,acts=9 --first-seed 0` reproduces it on
rules 84: runs 6, 7 and 8 retire at day 865 with 0 research and 2 shipments.

The state at tick 6300 (run 6, day 694; `trace --at 6300`): one pad full of He-3 (100/100)
that can't launch for want of 20 propellant; He-3 and titanium at their caps of 20;
regolith 0, −1 a day; credits 54; no lab, no science. The main program read
`launch_pads x1, buy_regolith x5, cloud_compute x10, introspect x3`. Two player faults
locked it:

1. **Fuel behind the target's materials.** The target was a Storage Depot (storage for the
   titanium a Solar Panel's price passed). It costs 30 regolith, so the program bought
   regolith first, and every credit Cloud Compute earned went on it. The full pad's
   propellant, also on the short list, came after it and was never bought, so the pad,
   worth about 500 credits a launch, sat full.
2. **Makers burning input into capped goods.** Two Refineries and a Smelter ate the regolith
   as fast as it came (−1 a day net), into He-3 and titanium already at their caps. The
   Depot's 30 regolith never piled up. The starve-nothing step counted their upkeep and
   kept naming regolith the bottleneck, so the run bought Excavators (up to 399 credits)
   rather than a Research Lab. Nothing moved, and after 400 days the stale rule retired the run.

The fix is in the player only (`agents/generalist.rs`):
- **A waiting pad's fuel first.** In the main program's buy list, the fuel for a pad half
  full or more sorts ahead of the target's materials.
- **A glutted maker idles** (`glutted`, `idle_makers`). A building that eats a non-energy
  material is set inactive when every product is at its cap with nowhere to go: no pad with
  room, no owned building's upkeep, no command a seated program runs, no open project's
  funding rate, not the pads' fuel while a pad runs, not science. It runs again at the first
  look where that no longer holds. While idle it eats nothing in the starve-nothing count.

Alone, the fuel rule doubled the launches (2 to 4) but left the runs stale. With both rules
seed 0's Act 2 runs end at boredom's cap with 6 to 8 research and 21 to 33 shipments.

## Reads

[fresh_read.md](fresh_read.md): seeds 3995-4006, skilled and medium, each ideology, fixed vs
main's player. Act 2 runs ending stale went from 373 of 704 to 0 of 578, and every stale end
before had 0 research. Act 2 runs run longer (skilled median 885 to 1,653 days), so a
timeline holds about 8 runs where it held 10 to 11.

Act 1 (`hh-sim generalist --seeds 12 --first-seed 3995`): skilled unchanged (12/12
Telescopes by run 5, median run 4); medium faster (median run 4, career day 4,118, from run
5, day 5,253); casual unchanged (0/12).

## Also moved

- Checkpoints regenerated. Seed 193005 no longer comes due for `run3_telescope` (its
  Telescope now finishes in run 2), so `configs/sim/checkpoints.json` takes 193059, the
  first fit from `--find 193006..193060` (1 of 54 seeds fit).
- Pins: `GENERALIST_PIN` and the ladder's `author` and `casual` rows. Both rows are
  generalist tiers, so they moved with it.

## UI

`check.mjs` (against `vite preview`, cheats on, 2.1's checkpoint) passes. It checks the
bottom bar's single line before the reveal ("Year 1, day 1 · Run 1") and in Act 2
("Timeline 1 · 2120, day 2 · Run 5 · 80.0 years until arrival"), that the left column has no
strip, that the bar keeps only On/Off and Click through, that Options' Autoplayer section
has Player and Ideology, and the new Projects intro.
