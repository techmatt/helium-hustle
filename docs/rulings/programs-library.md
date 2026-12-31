# Rulings: the program library

Split from [programs.md](programs.md) in 397: saved programs (loadouts), saving and what
carries across runs. The Talents library's own rulings: [cortex-setups.md](cortex-setups.md); the Library
panel and its rows: [programs-panels.md](programs-panels.md).

- **Program loadouts (2026-11-20).** Each program has save / load buttons (Matt, Dec 12; 344:
  in the Programs view's Library panel, the right column an Editor link; the library is the
  player's, not a save's, since 396: [ui/programs.md](../ui/programs.md), [ui-options.md](ui-options.md)).
  A saved program goes into a library that persists across retirements (career state), so a player keeps
  programs for different stages and loads one into any program tab. The tabs themselves stay too
  (549, [programs-tabs.md](programs-tabs.md)). **No cap (Matt, Dec 14; 360):** programs (and
  talent setups) save without limit, the list scrolling. *Defaults (035):* a display-name
  length (`loadout_name_max`), loading leaves processors as assigned; the buttons are open from run 1.
- **Saving under a held name overwrites (Matt, Dec 17; 389).** In the program library and
  the Talents library ([cortex-setups.md](cortex-setups.md)) alike, saving under a name already in that
  library replaces that entry in place (its position kept), no duplicate, no confirm dialog.
  Duplicate names already held stay until deleted; a save under that name replaces the first
  one saved.
- **Saves are quiet (Matt, Dec 17; 392; replaces 389's "Replaced <name>" notice).** In both
  libraries a save (new, over a held name, or over a tab's source or a setup by its row) shows no notice; the row it wrote
  flashes briefly in the list, scrolled into view. A refused save (an empty name, say) still
  says why.
- **A rename follows into the lines (Matt, Dec 31; 620).** Renaming a saved program changes the
  `load "<program>" into` lines that load it today, in every saved program and every tab, an open Text
  draft and code in `load {...}` braces included; a talent setup's rename does so for `load talents`. *Why:* a
  rename is not an edit, so nothing that worked should stop: no tab becomes unsaved, no program restarts, no
  variable resets, and a hands-free run goes on. Texts in variables (`NEXT = "PhaseB"`) stay as written, since a
  text may mean anything. A name another entry has is refused; names that differ only in capitals are two.
  *Defaults (620):* a line that doesn't read yet, kept as text, counts by its words only where they read as a
  `load`; a draft's own undo history ends at the rename.
- **A folder on disk holds every saved program (Matt, Dec 31; 621).** One plain text file each, exactly what the
  editor's Text mode shows, in `programs\` beside the play logs. *Why:* a slip in the Library replaced one of his
  programs, and it came back only because a play log happened to hold it. The files keep themselves up to date
  (a save, replace, rename, delete or import, and a page load); one way only, so nothing done to a file changes
  the game. What a file held before it is replaced or deleted is kept for good in `old\`, the date and time in its
  name; a save that changes nothing and a rename make no old copy. Only a delete made in the Library removes a
  file, never a page with an empty or another library, and a browser under automation writes to `out/` instead. A
  write that fails never blocks the save. "Open folder" opens it, never on the public build. How it works:
  [ui/programs.md](../ui/programs.md), *The folder on disk*. *Defaults (621):* a program whose `load` line follows
  a program's or a setup's rename has changed, so its version before goes to `old\`; a delete or rename made while the
  server is down, the page closed before it is back, leaves its old file; restoring a whole backup deletes none.
- **Programs persist (2026-11-22).** A player's programs carry over across runs (a saved
  library); built as the loadout library (*Program loadouts*, above).
