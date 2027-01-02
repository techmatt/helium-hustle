# Rulings: the startup program

Part of Matt's standing rulings ([index](../rulings-programs.md): what **locked** and **default**
mean). Split from [programs.md](programs.md) in 374, since that part was at the size margin.
The lines as implemented: [rules/programs-verbs.md](../rules/programs-verbs.md).

- **The startup program and its lines (Matt, 2026-12-07; 293).** All open for good with the
  Metaprogramming research (452, [programs.md](programs.md), *Three researches*; before, with a
  project at Fringe row 4). **The startup program** is one saved program the player marks,
  loaded into the first tab at the start of every run (after a retirement, a fall or a won
  timeline alike) unless that tab has unsaved edits (549, below), costing its processor like any program, no free runs. The **readings** run
  number (in the timeline) and timeline number, and on these and run day only `%` (`if
  timeline % 4 = 1`; after `%` a number or, 328, a variable). `focus <track>[, <track>...]`
  (Matt, Dec 20; 420: ticks exactly the named Earth Tech
  tracks and unticks the rest; done when the ticked set matches; fails with no timeline or
  if any named track is locked; commas are the written form, `+` reads as a comma and is
  written back with commas; one track behaves as before; Blocks' Focus line has a
  multi-select to match. *Default (420):* the tracks are written back in their own order, a
  track named twice once; the multi-select is a row of toggles, never the last one off). `pick
  <option>` (takes that part of a "Pick one" row; a row not reached does nothing and the
  program moves on; a row already picked, either part, is done; a pick still holds for the
  timeline; skipped by an `if`, it holds an `until done:` until then, 592). `send science <N>%` (the funnel in the slider's steps; the slider stays). The
  startup program replaced the Meta panel and its reset plan. *Defaults (293):* `pick` names the
  part by name or id, the row inferred; the startup program is a library slot (renaming it
  keeps the mark, deleting it clears it).
- **The startup program never replaces unsaved work (Matt, Dec 28; 549).** While Program A has unsaved
  edits (395's definition, a draft included) at a new run's start, it does not load: A keeps the
  player's version and runs it, and A's light goes yellow with "Program A has unsaved edits", as for
  a held-back `load` (441). With none marked, A runs what it holds. No setting, no warning on the
  Retirement panel. *Defaults (549):* the light stays yellow until A has no unsaved edits (red while
  every run fails); it doesn't pause the page as 441's break does; A holding the startup program's own lines unsaved
  (no draft over them) is not held back, as for `load`.
- **The page says so when the startup program didn't load (Matt, Jan 1; 667).** As a run starts without it, because Program A has unsaved
  edits (549) or for any other reason, a red notice comes up at the top of the page, in the same place and form as "Checkpoint 2 loaded", with its
  ×, and Program A's tab flashes red briefly. It names the program and the reason: "Your startup program, Mine, didn't load: Program A has unsaved
  edits." It stays until closed or until Program A is no longer held, one notice however many runs it happens in; the flash comes at each such
  run's start. Red is for this alone among those notices, and never by color only. The tab's yellow light stays as 549 has it. Nothing shows with
  no startup program marked, or when Program A already holds it. *(defaults, 667)* Closed, it comes back at the next run that starts so; the flash waits
  until the ended run's summary and popups are closed; the other reason reads "Program A couldn't take its lines."; nothing shows under the autopilot.
- **The startup mark belongs to the Program library, not the save (Matt, Dec 21; 435).**
  The latest-chosen startup program stays the startup program across every load (another slot's
  game, a checkpoint, "New game from…"). In a loaded
  game without Metaprogramming, the mark is kept and inert until it is researched.
  Renaming and deleting slots treat the mark as before; retirements, falls and timeline
  ends keep it. The client keeps the mark beside its library copy and re-applies it with
  `set_startup` after a load; the engine's rule is untouched
  ([rules/programs-startup.md](../rules/programs-startup.md)). *Defaults
  (435):* the mark travels with the Export libraries file, as its program's name, and on
  Import moves only onto a program the import added or overwrote; a backup carries it; a
  waiting mark shows on its Library row (the tag muted, its tooltip naming Metaprogramming) and
  "…" still offers Unmark; the live autoplayer's own `set_startup` is copied back like its
  library saves; a browser with no mark stored yet takes the first loaded game's that
  has Metaprogramming; no slot reorder exists to carry it through.
- **"New game from…" starts with the startup program in Program A (Matt, Dec 23; 476).** Act 2
  start, Mid-Act 2 (Timeline 4) and Act 3 start (664) load it as they open, before the first day, replacing whatever the
  tab held, as the Library's Load does (the tab counts as saved); the game
  still lands paused. With none marked, Program
  A stays as the start has it. Only these: a checkpoint,
  a backup and Set current quest keep the Program A they hold. **The saved Act 2 starts own the three
  program researches and both fast speeds (Matt, Dec 29; 563)**, for good: Act 2 start, Mid-Act 2, Act 3 start and
  Set current quest's The Lunar Frontier (the same moment as Act 2 start), so Metaprogramming's lines run on them from
  the first day. Granted on the saved game only; the generalist, its career, an Act 1 quest's
  checkpoint (it owns what its player bought) and `telescope_run` don't change. *Defaults (476):* the grant is a cheat
  action, `kept_research`; the developer's Telescope run loads no startup program.
