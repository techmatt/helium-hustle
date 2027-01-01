# The generalist's programs and prices

The program lines the generalist ([generalist.md](generalist.md)) writes at a look, and what it
prices goods, inputs and boredom at. Numbers are strategy, not rules (docs/rulings/sim.md); each
knob in one line: [rulings/sim-knobs.md](rulings/sim-knobs.md) (`launch_first`:
[rulings/sim-knobs-act2.md](rulings/sim-knobs-act2.md)).

- **Programs** (plain lines, no loadout; 433 read an `if` on the fuel buy, the
  target's `build` lines and tighter pad lines no better, so none is written): loads for the goods on hand (each good's room on its pads over a Load, as one Load fills one pad: 513) with a launch on
  each side (406, `launch_first`: the first on the day's energy, before the loads spend it;
  with no loads, one launch); buys of what the target is short
  (a waiting pad's fuel first; with `shipper` in Act 2 a launch's fuel whenever a pad
  holds cargo; science last); the best credit command. A line runs once per processor on its tab
  a day and its count is days (430), so a count in units (loads, a buy's units) and the
  earner's 10 runs are divided by main's processors, rounded up (science down). While looks come sooner
  than a pass ends, each look edits the lines in place (the pointer stays on its line);
  else it rewrites them when their commands change or the pointer is on the last line. With **`energy_hold`**, in Act 2, while the target costs more energy than
  is on hand (within the cap), the lines that eat energy pause (loads, Promote, Introspect,
  Fund, buys but the fuel's and the target's own, an energy-eating credit command; the
  boredom tool's seat runs on), so its energy gathers; (405) the same pause, any act, before
  Launch Pads opens while a pad's launch waits on its energy. For a rank, Fund takes `fund_share` percent of the processors, paused while it
  saves for a processor; for Act 2's own rank and `alert`'s its line is `fund <axis> up to rank K`
  (`rank_line`). Introspect's processors
  ([generalist-insight.md](generalist-insight.md)), Warn Earth's ([generalist-plans.md](generalist-plans.md)) and the boredom tool share a tab, a day for each processor of theirs in turn.
  The boredom tool runs from `tool_at`% of boredom's
  cap on seats past main's, Fund's, Warn Earth's and Introspect's, whatever the objective. It is Dream for every axis
  (`dream_tool`; 657): processors for the day's growth, at most two (`tool_procs`), and a buyable Meditation Garden before
  a Dome. One Dream a day leaves runs short; a third costs the run more energy and work than the days it adds
  earn, and so does starting at 15% of the cap. Starting at 60%, or retiring by hand at 75%, loses whole days of a
  grown base ([657's write-up](../experiments/results/657_sim_players_dream_and_current_rules/README.md)). The Rationalist's own Theorize runs for its science: as
  the boredom tool it eased too little (runs half as long, a third less fleet, 498).
- **Under `grow` (Act 2, 484):** the loads name their goods while the next building waits on one a
  pad would take; every active pad's fuel is kept (and the Fuel Cells' burn), once the run has
  launched or a pad is half full; once Buy Energy is open it fills the store whenever
  credits pass what is held, a last run where most of it fits (513), and with `grid` (519) a tab of its own, slot 3, buys the day's
  shortfall every day beside it; a tab (slot 4) runs a Promote for each good
  shipped in turn, on one processor, or for skilled (`quay`, 519) on three, with a launch and the loads between Promotes: the
  main tab's pass takes a month, and each pad flew once in it; and Introspect waits while the run is too poor to launch.
- **Prices:** a pad good's price is what the engine pays for a unit launched now
  (`shipments::pay`), read at every look. A credit command's step is the engine's figure
  now (its card's). A unit of energy is 2 credits wherever one is priced (`ENERGY_PRICE`, 601): about what Buy Energy asks, its
  step with it. Read against 1 and 1.5 credits it left the largest fleet, and at 3 most careers stuck in Act 1.
- **Buy or make:** an input whose cheapest maker's next copy is worth more than
  `BUY_DAYS` of buying what it makes (the buy's credits plus a step of the credit command) is
  bought, not made: the main program buys its shortfall over the next days (the Ice
  Extractor's ×1.6).
- **Boredom has a price in Act 2:** a point is worth the run's credits a day so far
  over the day's boredom at the run's end (growth in the phase boredom reaches its cap in, at
  today's modifiers, from the config's phases, 430; plus what commands added a day this run),
  since it brings the forced retirement and its years-long gap nearer. The credit command is
  the one whose step is worth most after its boredom at that price (Idle's 1 credit, no
  boredom, when no sale beats it); `boredom_value` scales that price. Dream's seats don't ask it: priced
  so, a Nationalist ran two to three Dreams a day with no Garden and starved its buildings of energy (657). With `dream_procs`, while the tool runs, it buys processors up to that
  many (ahead of the boredom cap's building), so the tool's seats come on top of main's and
  Fund's. Act 1 is a tutorial and not a balance target: no price there.
