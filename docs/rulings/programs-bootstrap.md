# Rulings: Bootstrap and the startup program

Part of Matt's standing rulings ([index](../rulings-programs.md): what **locked** and **default**
mean). Split from [programs.md](programs.md) in 374, since that part was at the size margin.
The lines as implemented: [rules/programs-verbs.md](../rules/programs-verbs.md).

- **Bootstrap (Matt, 2026-12-07; 293; placeholder name).** A `forever` project at Fringe row
  4 since 295 ([earth-tech-grid.md](earth-tech-grid.md)) unlocks for the career: **the startup
  program**, one saved program the player marks, loaded into the first tab at the start of
  every run (after a retirement, a fall or a won timeline alike), costing its processor like
  any program, no free runs; the **readings** run day, run number (in the timeline) and
  timeline number, and on these three only `%` (`if timeline % 4 = 1`; after `%` a number
  or, 328, a variable); `focus <track>[, <track>...]` (Matt, Dec 20; 420: ticks exactly the named Earth Tech
  tracks and unticks the rest; done when the ticked set matches; fails with no timeline or
  if any named track is locked; commas are the written form, `+` reads as an alias and is
  written back with commas; one track behaves as before; Blocks' Focus line has a
  multi-select to match. *Default (420):* the tracks are written back in their own order, a
  track named twice once; the multi-select is a row of toggles, never the last one off); `pick
  <option>` (takes that part of a "Pick one" row; a row not reached does nothing and the
  program moves on; a row already picked, either part, is done; a pick still holds for the
  timeline); `send science <N>%` (the funnel in the slider's steps; the slider stays); `load
  cortex <saved program>` became 360's `load talents "<setup>"`, a Metaprogramming line from
  the Talents library, no Bootstrap ([programs-meta.md](programs-meta.md), *Metaprogramming lines*). Before Bootstrap these
  are locked lines as today: kept, amber, skipped free. The startup program replaces the
  Meta panel and its reset plan, deleted. *Defaults (293):* run day is not Bootstrap's
  (Conditional Logic's since 295), Bootstrap adds run number, timeline and `%` on all three; `pick` names the
  part by name or id, the row inferred; the startup program is a library slot (renaming it
  keeps the mark, deleting it clears it); Bootstrap costs half row 9's project.
- **The startup mark belongs to the Program library, not the save (Matt, Dec 21; 435).**
  The latest-chosen startup program stays the startup program across every load (a named
  save, an autosave, a restart point, "New game from…", a one-save import). In a loaded
  game where Bootstrap is not built, the mark is kept and inert until Bootstrap holds.
  Renaming and deleting slots treat the mark as before; retirements, falls and timeline
  ends keep it. The client keeps the mark beside its library copy and re-applies it with
  `set_startup` after a load; the engine's rule is untouched
  ([rules/programs-verbs.md](../rules/programs-verbs.md), *Startup program*). *Defaults
  (435):* the mark travels with the Export libraries file, as its program's name, and on
  Import moves only onto a program the import added or overwrote; a backup carries it; a
  waiting mark shows on its Library row (the tag muted, its tooltip naming Bootstrap) and
  "…" still offers Unmark; the live autoplayer's own `set_startup` is copied back like its
  library saves; a browser with no mark stored yet takes the first loaded game's that
  has Bootstrap; no slot reorder exists to carry it through.
