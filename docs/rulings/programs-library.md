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
  one listed.
- **Saves are quiet (Matt, Dec 17; 392; replaces 389's "Replaced <name>" notice).** In both
  libraries a save (new, over a held name, or a row's Save) shows no notice; the row it wrote
  flashes briefly in the list, scrolled into view. A refused save (an empty name, say) still
  says why.
- **Programs persist (2026-11-22).** A player's programs carry over across runs (a saved
  library); built as the loadout library (*Program loadouts*, above).
