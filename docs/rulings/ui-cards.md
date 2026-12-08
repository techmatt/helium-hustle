# Rulings: cards and effect lines

Part of Matt's standing rulings ([index](../rulings.md): what **locked** and **default** mean).
Split from [ui.md](ui.md) in 289. The rest of the UI rulings are there.

- **Effect lines (Matt, 2026-12-07; 289).** Any card whose effect changes a command, a building
  or a system (a building, research, a project, an Earth Tech row or pick, a Cortex talent)
  shows it as lines: a target ("Dream upgrade (per garden)", "Fabricator upgrade", "New power
  plants", "Opens command") and then items of an icon and a number ("−0.4 Boredom", "+50%
  Circuit Boards", "+2,000 Credits each", "Buy Power"). The lines are generated from the
  content's effect data by one shared renderer (the engine's `view/effects.rs` builds them,
  `web/src/ui/effectLines.tsx` draws them), never typed into a description; an effect kind
  the renderer can't draw fails a check (the test `every_effect_in_content_renders`). A
  description the lines make redundant goes. Prose stays only for what lines can't say: conditions and story (the cards still carrying
  it are listed in 289's report). A building's per-copy item is its current value, bonuses
  in, with the math on hover; the target's own card shows its total with every upgrade in,
  each source on hover (Dream's relief counts the Gardens built).
- **Building lines (2026-11-25; 289).** No building description by default: the stat and
  effect lines say it. *Since 289* prose stays only for flavor no line carries (the Mass
  Driver's "no pads", the Meditation Garden's); the Arbitrage Engine's and Microwave
  Receiver's mechanics are effect lines. An empty `description` shows no line.
- **Building card values (Matt, 2026-11-28; 145).** Effect lines show what one copy gives
  this run, every lasting modifier in (research, achievements, projects, quests, Earth Tech,
  its axis's rank): an Excavator's regolith line includes Regolith Processing's bonus once
  bought. A modified line carries a small ▲, raised or lowered (no ▼; Matt, 165), and its
  hover gives the base, one line per modifier naming its source, then the result. Transient
  states stay out of the number: stalls and shortages keep their chips, and an overclock (a
  few days) is left out (*default*, 145). A price's hover breaks it down too: base, × per
  copy bought, ÷ its axis, + a research surcharge (Grid Recalibration's, 289). The engine's
  view computes it all (`BuildingView::lines`, `cost_math`, `effects`).
