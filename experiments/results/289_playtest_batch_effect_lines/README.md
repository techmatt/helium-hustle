# 289: effect lines, browser check

`browser_check.mjs` against `vite preview` (port 60821), from the `qexperiments_service`
checkpoint (Act 2, timeline 1). Its output: `browser_check.log`. It writes its profiles and
screenshots beside itself; run it from `out/` (as 289 did) to keep them out of the tree.

What it read:

- **Meditation Garden** (Society R2 reached by 500-day jumps, the Garden picked, one built):
  "Dream upgrade (per garden): −0.4 Boredom", the flavor line above it (`garden.png`).
- **Research**: "Opens buildings: Regolith Excavator, Smelter, …", "Overclock commands: +100%
  Bonus at most", "Opens: Programs view".
- **Projects**: "Land: −15% Land price", "Every run starts with: 2 Regolith Excavator, …".
- **Earth Tech rows**: Electrochemistry's parts "Opens building: Fuel Cell Array" and
  "Income: +5% Every credit earned"; Grid Recalibration "Opens research: Grid Recalibration";
  the Society Axiom "Cortex: +1 Serenity Axiom" with its add-on.
- **Cortex talents** (hover tips): "Boredom: +1,000 Cap", "Fund Humanists upgrade: +20%
  Humanist gain", "Dream upgrade: −30% Energy cost" (`cortex.png`).
- **Cheats off**: three tracks, no Fringe text anywhere in the view (`et-cheats-off.png`),
  28 nodes "??", ideology slots past rank 5 "??".
- **Cheats on**: four tracks, Fringe dimmed and tagged, every designed row named
  (`et-cheats-on.png`); every designed ideology slot named, ranks 15 and 20 "??"
  (`ideologies-cheats-on.png`).
- No page errors.

Not read in the browser: Dream's own card (Dream Protocols wasn't offered in that state);
the engine test `tests::effect_lines::dreams_card_counts_the_gardens` covers its total.
