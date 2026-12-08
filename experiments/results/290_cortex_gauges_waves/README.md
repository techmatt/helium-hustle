# 290: browser check of the done-when bars

`browser_check.mjs`, against `vite preview` of the commit's build (Dec 8, 12:13am): 21/21
checks pass. Screenshots went to `out/290_cortex_gauges_waves/shots/` (not kept here).

From the `qexperiments_service` checkpoint (Act 2, early timeline 1), cheats on:

- **Unlock.** No Cortex tile before 2.2. The tile shows after quest 2.2 completes (by cheat).
  It has the same width as Buildings and carries an icon. Visible tiles, in order: buildings,
  research, commands, launch_pads, projects, adversaries, ideologies, timeline, earth_lab,
  cortex, retirement, achievements, story, stats, options (Programs and Space hidden at this
  checkpoint). The green dot shows. The Cortex reads 1 point free of 1, at 0 Insight.
- **Setup.** Spending the point takes the dot away. With 7,000 Insight granted, four talents
  are taken by hand. Saved into a program loadout, the dropdown reads "(4 talents)".
- **Telemetry.** Process Telemetry is bought. Conditional Logic is completed by cheating its
  cost down, because it was not done at this checkpoint and `if` is otherwise locked. Then
  `if years to the arrival > 0` / `research cheapest` reads clean in Text mode. Over 3 days it
  buys research: 6 items open before, 5 after.
- **Waves.** With cheats off before the arrival, the wave achievements read "??". With cheats
  on, they are named. 400 warships come by cheat, and the calendar goes to the arrival. All
  three waves are won and the timeline ends, its summary saying "Wave achievements earned:
  First Wave Broken, Second Wave Broken, The Resonator". In timeline 2's first run the stock
  is 1,000 credits. The check reads it on day 31, not day 0, so it does not prove the 1,000
  came at the run's start. The exact +1,000 at that run's start is pinned by
  `tests/arrival.rs`.
- **Load.** In timeline 2 (350 Insight carried, so 1 point), loading the 4-talent setup takes
  its first talent, and the plan chip reads "Plan: 3 to take". 2,500 Insight and a day later,
  the second talent in the saved order is taken by itself ("Plan: 2 to take").

Run from `web/`: `HH_URL=http://127.0.0.1:50975/ node ../experiments/results/290_cortex_gauges_waves/browser_check.mjs`.
