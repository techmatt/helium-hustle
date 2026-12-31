# The Menu: saves, restart points, files

The left nav's last tile (396; Options before it), as built. Its rulings:
[rulings/ui-options.md](../rulings/ui-options.md). Three tabs (`ui/Menu.tsx`); the tab last
open stays open while the page lives.

- **Saves** (`ui/Saves.tsx`): named saves, autosaves, the two restart points, "New game
  from…" and the files, below.
- **Settings** (`ui/Settings.tsx`): what Options held (the theme, Hide popups for events
  you've seen, Skip intro, Cheats, the Developer section behind `?dev`), Break on
  load failure (416), Speed after retirement (below), the saves set aside
  when there are any, and **Wipe everything**, behind a confirmation: every save, both
  libraries, the settings and the game in play go, and the page reloads as a first visit. A
  set-aside save's **Export** (429: `save.ts` `asideFile`) writes its stored actions inline,
  read back from IndexedDB; chunks missing leave a file named "-partial" listing the gaps in
  `actionsMissing` (positions `[from, to)`), named again beside the row. With no IndexedDB on
  the visit it exports as stored, and the row says its stored actions could not be read.
- **About**: the engine's version, the rules revision, the build stamp (407: when the page
  was built, local date and time, and the short commit), and the keyboard shortcuts the page
  has (Space, 1 to 5, Esc, Enter, Tab (which also takes Text's gray completion) and Shift+Tab, Ctrl+S and Ctrl+Z in the Programs
  view, the keys on a Cortex talent). A new shortcut adds its row to `content/panels.json` (`menu.key_<id>`) and
  its entry to `Menu.tsx`'s `KEYS`.

No rules are involved: the engine is unchanged, and a save is the engine's state JSON with
what the page keeps beside it (`save.ts`'s `Save`).

## Where things are kept

| What | Store | Why there |
|---|---|---|
| The game in play (`hh.save`) | localStorage | It is written as the page closes, which only a synchronous store can do. |
| Its action list (398, `gameActions.ts`) | IndexedDB, store `actions`, in chunks; `hh.save` keeps the actions not yet stored there | The list only grows (~1.5 M characters at a sim player's Timeline 4); with no IndexedDB it stays in `hh.save`. |
| The page that last opened the game (`hh.claim`, 399) | localStorage, written once the page's IndexedDB opens, before it reads the save | The tab playing stands down at once, so its last save is the one read; the newer of two claims wins. |
| Settings (theme, cheats, folds, …) | localStorage, keys starting `hh` | Small, read at boot. |
| The two libraries (`hh.library`, `hh.talents`) and the startup mark (`hh.library.startup`, 435) | localStorage | As since 344 and 360. |
| Named saves, autosaves, the restart points | IndexedDB, database `helium-hustle` (`savedb.ts`) | A save runs to megabytes; localStorage holds about 5 MB in all. |

A save is as large as its game's state plus its action list (the record that replays it),
so it grows with the career; a restart point is a state alone. Measured sizes and the room
they leave: the item's write-up,
[396](../../experiments/results/396_menu_saves_restart_points_global_libraries/README.md).
A browser that gives no IndexedDB still plays: the saves and restart points then live in
memory until the page reloads, which a load or a restart does itself (the loaded game
arrives, the list and the points are gone), and the Saves tab says so.

The ways IndexedDB fails that the page must survive, each found in a review and handled in
`savedb.ts` `openIndexedDb` and `save.ts` (a change there keeps every one):

- **No IndexedDB at all**: plays from memory, as above.
- **The open fails or never answers** (an error, or one queued behind a pending delete, 399):
  after `2 × BLOCKED_MS` the page goes on without the store.
- **The open blocked** by an older tab's connection that never closes (398): after
  `BLOCKED_MS` the same; a connection that opens later is closed at once, and this page's own
  connection closes on another tab's upgrade or wipe (`onversionchange`).
- **A paged save whose IndexedDB did not open on this visit** (398): `save.ts` returns
  `unavailable` and leaves the save as it is (reload to play it), never treats it as broken;
  a save missing its action chunks is set aside, its chunks kept (docs/rulings/engine.md).

## Saves

- **Named saves** are rows in the Programs Library's layout: a "Save game as
  [name] Save" box, then per row **Rename** (not on an autosave), **Load** and **Overwrite**, and under "…"
  **Export** and **Delete**. Saving under a name already held replaces that save, and a
  rename to a name another save holds is refused. Overwrite and Save show no notice (the
  row flashes); Delete asks first. The row is the Library's own (429: `ui/ListRow.tsx`, the
  Talents library's too): "…" closes on a press outside the row, on Esc, or when focus
  leaves the row; a row keeps to one line, only its name cut (624); Rename's box takes the whole row (620: none of its buttons shows), the name selected; Enter or a press
  elsewhere keeps the new name, Esc cancels, a blank or unchanged one changes nothing.
- **Autosaves** are their own list, the newest few (`saves.ts` `MAX_AUTOSAVES`): one every
  few minutes of play (`AUTOSAVE_MS`), and one of the game in play just before anything
  replaces it (a load, a restart, a new game, a backup). None is written while the newest
  save already holds the same moment (the same state fingerprint and action count), nor
  before a load while the game in play is a save it was loaded from, unplayed since and still
  listed (399: `Save.origin`), so looking through saves never rolls the game played before
  off. An autosave is never written over a named save, and only autosaves roll off.
- **Loading anything lands paused.** Every load (a save, an autosave, a restart point, a
  "New game from…" start, a backup) goes through `saves.ts` `leaveTo`: the game in play is
  autosaved, the loaded game's restart points are written, `hh.save` is replaced and the page
  reloads to it at speed 0, under a new play log whose header carries its actions. A second
  load, restore or wipe asked while one lands (a double click) is ignored (399).
- **Older saves.** A save from another rules revision or config is tried as it is on this
  build's config (the engine's `rebase_config`, as the game in play has been since 290). One
  the engine cannot read is marked "older version", its Load off; nothing converts it.

## Restart points

The game keeps exactly two points, each the state on a run's first day: the start of the
current run and the start of the current timeline. "Restart this run" and "Restart this
timeline" load them, paused; nothing is charged or recorded against the game. A new run
replaces the run's point; a new timeline (a fall, or Act 2 opening timeline 1) replaces both
(`store.ts` `capturePoints`, called where `refresh` sees the run or timeline change); nothing
older is kept. Before Act 2 there is no timeline: the timeline's point is the game's first
day, and the tab shows only "Restart this run" (Act 1 never mentions timelines). A run whose
first day the page never held (the autopilot played past it between redraws) has no point,
and the older run's is dropped.

Each save carries the two points of its own game, so a loaded save restarts to its own run
and timeline. A game that arrives without them (the autoplayer's
debug checkpoints) gets the points its own state gives: a point for the run only if it
stands on the run's first day, and for the timeline only if that run is the timeline's
first. Otherwise the row is off and says the game did not keep that first day, until the
next run starts.

## Libraries

The Programs Library and the Talents library are the player's, not a save's. The engine
still holds them in the career's state (a program's `load` line reads them there, so replay
stays exact); the page keeps the player's copy in browser storage and lays it over every game
as it loads, by one `import_library` and one `import_talents` action (`store.ts` `layLibraries`).
So loading a save, a restart point or a "New game from…" start never changes them, and each
change made in play is copied back at once. The startup mark is the Programs Library's
too (435): the page keeps the marked slot beside the library and puts it back on every
game it loads, waiting while the game has no Metaprogramming
([programs-startup.md](../rules/programs-startup.md)). A "New game from…"
start also opens with that program in Program A (476); every other load keeps its own.

## Speed after retirement

A Settings row (435; `store.ts` `newRunSpeed`, key `hh-speed-after-retirement`): **Pause**
(the default), **Keep previous**, or one of the speeds the speed bar offers now. It is the
speed every new run starts at. The run summary still holds the clock; its Continue (after
a retirement by hand, a forced one or a program's `retire` line), the timeline summary's
Continue (a fall or a won timeline) and the last page of Act 1's end scene take the
setting, where they played 1x before. The new run then stands on its first day, the
startup program loaded (unless Program A has unsaved edits, 549) and no line run.

- **Keep previous** is the speed set before the summary held the clock (after a fall, the one before the battle, 612); a pause stays one
  (a `breakpoint` on the run's last day does not count as one).
- **A chosen speed not offered now** (50x or 200x before its research) plays at
  the fastest that is, and stays listed in the row.
- **Under Pause**, Resume goes back to the last speed played.
- **A Pause button beside those Continues** (475; not shown when the new run would start paused
  anyway) starts that run paused, the setting unchanged; Resume as above.
- **The live autoplayer on:** the setting is skipped; Continue resumes the speed before,
  by hand or by Click through.
- A program's `set speed` line and the drop to 1x at the first scouts (355) work as before. A break
  still standing from the ended run is dropped at Continue.
- The browser lanes run at 1x: `cdp.mjs` `launch` stores it where a script stores none.

## Files

- **Export libraries / Import libraries:** one file, `hh-libraries/1`, with every saved
  program and talent setup. Import merges by name: a new name is added at the end; if any
  name is already held the page lists them once and asks **Overwrite them** or **Skip them**
  for the lot. A line the engine no longer reads is kept as an `unparsed` line of its
  words, which the editor shows as any bad line; a program or setup the engine refuses even
  so (its name) is left out, and the notice line counts them. The startup mark travels
  with the file (435: `startup`, its program's name): on import it moves only onto a
  program the import added or wrote over; skipped, or a file with none, the mark stays.
- **Export everything / Import everything:** one backup file, `hh-backup/1`: the game in
  play, every named save and autosave, both libraries (435: with the startup mark,
  `libraries.startup`; one with none takes its game's own mark)
  and the settings. Import is a restore:
  after a confirmation it replaces what the browser holds, in one IndexedDB transaction (all
  of it lands or none), and reloads to the backup's game, paused; the game it replaces joins
  the autosaves. A backup whose own game this build cannot read restores the rest and keeps
  the game in play (the confirmation says which); so does one whose game storage will not
  take (429): the page reloads to the game in play, paused, and says so after the reload
  (`hh.reloadNotice`, sessionStorage), never playing on, since that game's old libraries
  would be copied back over the backup's.
- **Export** on a save's row writes that save (`hh-save/1`); **Import save…** adds a save
  file to the named saves, under "name (2)" if the name is taken.

The browser check of all of this, through the page's own controls:
`experiments/results/396_menu_saves_restart_points_global_libraries/saves_check.mjs`.
