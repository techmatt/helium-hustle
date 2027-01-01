# Slots, checkpoints, files

What the page keeps, and where (632; 396 and its storage before it). Split from
[menu.md](menu.md) (the splash screen, the Menu, the libraries). The rulings:
[rulings/ui-options.md](../rulings/ui-options.md).

No rules are involved: a game is the engine's state JSON with what the page keeps beside it
(`save.ts`'s `Save`).

## Three slots

A slot is one career: its game in play, its checkpoints, its mode. `hh.slot` names the one last
played; the page holds its own (`activeSlot()`), and going to another slot's game reloads the
page. A slot is empty while it holds no game; a new game starts only in an empty one, and clears what
checkpoints an unreadable game left there, but for the kept ones. The Cheats and Developer tools (Set current
quest, "New game from…", a scenario or seed) are the exception: they replace the game in the slot in play,
autosaving it first, and leave its checkpoints. Deleting a slot
(on the splash screen, confirmed) takes its game, its action list and its checkpoints. The two
libraries, the startup mark and the settings are shared by every slot and none of this touches
them.

## Where things are kept

| What | Store | Why there |
|---|---|---|
| Each slot's game (`hh.save`, `hh.save.2`, `hh.save.3`) | localStorage | It is written as the page closes, which only a synchronous store can do. |
| Its action list (398, `gameActions.ts`) | IndexedDB, store `actions`, in chunks; the game's key keeps the actions not yet stored there | The list only grows (~1.5 M characters at a sim player's Timeline 4); with no IndexedDB it stays in the game's key. |
| The slot last played (`hh.slot`) | localStorage | Read at boot. |
| The slot this tab plays (`hh.tab_slot`, 638) | sessionStorage | A refresh stays in it, though another tab has played another slot since. |
| The page that last opened a game (`hh.claim`, 399), any slot's | localStorage, written once the page's IndexedDB opens, before it reads the game | The tab playing stands down at once, so its last save is the one read; the newer of two claims wins. |
| Settings (theme, cheats, folds, …) | localStorage, keys starting `hh` | Small, read at boot. |
| The two libraries (`hh.library`, `hh.talents`) and the startup mark (`hh.library.startup`, 435) | localStorage | As since 344 and 360. |
| Saves set aside (`hh.save.aside`, the newest 3; exported from Settings) and, behind `?dev`, the autoplayer's saves (`hh.checkpoints`, the newest 10) | localStorage | Each of the autoplayer's holds a whole save, the oldest going first when storage is full; a set-aside one's stored actions stay in IndexedDB, read back on export. |
| Slots deleted while IndexedDB was closed (`hh.uncleared`) | localStorage | Their checkpoints go on the next visit that opens it. |
| The checkpoints, every slot's | IndexedDB, database `helium-hustle` (`savedb.ts`) | One late in a career is ~250 KB; localStorage holds about 5 MB in all. |
| What the page opens on after a reload of its own (`hh.opening`) | sessionStorage | The splash screen, or a new game in a slot; read once. |

A browser that gives no IndexedDB still plays: the checkpoints then live in memory until the
page reloads, which a load does itself, and the Saves tab says so. A slot deleted on such a visit loses its stored
checkpoints on the next one that opens the database (`hh.uncleared`). Import everything replaces nothing on
such a visit, and says so (638).

The ways IndexedDB fails that the page must survive, each found in a review and handled in
`savedb.ts` `openIndexedDb` and `save.ts` (a change there keeps every one):

- **No IndexedDB at all**: plays from memory, as above.
- **The open fails or never answers** (an error, or one queued behind a pending delete, 399):
  after `2 × BLOCKED_MS` the page goes on without the store.
- **The open blocked** by an older tab's connection that never closes (398): after
  `BLOCKED_MS` the same; a connection that opens later is closed at once, and this page's own
  connection closes on another tab's upgrade or wipe (`onversionchange`).
- **A paged game whose IndexedDB did not open on this visit** (398): `save.ts` returns
  `unavailable` and leaves the game as it is; the splash screen shows and says to reload. One
  missing its action chunks is set aside, its chunks kept (docs/rulings/engine.md), and its slot
  is empty.

## Checkpoints

The Saves tab (`ui/Saves.tsx`, `saves.ts`) lists the slot's, in four kinds:

- **Kept:** the ones the player kept, by name. **Keep this moment** at the top keeps the game
  as it stands, and **Keep** on any other row copies that checkpoint here under a name (the box
  opens on the row's own). A kept one never rolls off; a name already held becomes "name (2)".
  Rename is on its row, Export and Delete (which asks first) under "…".
- **Latest:** autosaves, the newest few (`MAX_AUTOSAVES`): one every few minutes of play
  (`AUTOSAVE_MS`), and one of the game in play just before a load or Import
  everything replaces it. None is written while an autosave or a kept one already holds the same
  moment (the same state fingerprint), nor before a load while the game in play is a
  checkpoint it was loaded from, unplayed since and still listed (399: `Save.origin`), so
  looking through the list never rolls the game played before off.
- **Quests:** the moment each main quest opened, all of them, the latest first.
- **Timelines:** the first day of runs, a timeline's folded under it: every run of the current
  timeline and the previous one, and the first run alone of the three before those
  (`MAX_TIMELINES`). Act 1's one run is a plain "Act 1" row at the foot, not one of the five. A career that has never reached Act 2 has no Timelines section: its
  "Run 1" stands under the quests.

A quest's or a run's row is made as `refresh` in `store.ts` sees the quest or the run change (`captureQuest`,
`captureRun`), with nothing open over the game (no summary, no story page). Its id is the slot
and the quest, or the timeline and the run, so reaching the same one again replaces it; until then
the checkpoints later than one jumped to stay, later timelines' included. A day the page never
drew (the autopilot played past it) has no row. A game loaded partway through a career ("New
game from…") has those from there on, and its own moment if it stands on one.

**Loading any row lands paused.** Every load goes through `saves.ts` `leaveTo`: the game in play is autosaved, the slot's game
is replaced and the page reloads to it at speed 0, under a new play log. A second load, restore or wipe asked while one lands
(a double click) is ignored (399). One from another rules revision or config is tried as it is
on this build's config (the engine's `rebase_config`); one the engine cannot read is marked "older version", its Load
off (checked as the tab opens); nothing converts it.

### What a checkpoint holds

The state alone, not the action list that led to it, which is most of a save (`Moment`). It
notes how long the list was and its hash. A load takes the list from the game in play when that
game's begins with the same actions, as after any jump back; otherwise (a jump forward, onto
another branch, or from a file) the loaded game's list starts at the checkpoint (`Save.actionsFrom`).
Such a game plays the same in every way, but the Developer section's *Check replay* has nothing to
check it from, and its play log does not replay from the seed (its header says from which tick,
`actions_from_tick`).

### Space

Measured in [632's write-up](../../experiments/results/632_splash_slots_modes_checkpoints/README.md). The
Saves tab shows what the site uses. When the browser refuses a write for want of room, the
oldest runs of any slot go, one at a time, then the first runs of timelines no longer their slot's latest
(`firstToGo`): never a quest, a kept one, an autosave or the current timeline's own start. With none of
those left, the write fails and the notice line says so, for the game's own checkpoints too (638).

## Files

- **Export libraries / Import libraries:** one file, `hh-libraries/1`, with every saved
  program and talent setup. Import merges by name: a new name is added at the end; if any
  name is already held the page lists them once and asks **Overwrite them** or **Skip them**
  for the lot. A line the engine no longer reads is kept as an `unparsed` line of its
  words, which the editor shows as any bad line; a program or setup the engine refuses even
  so (its name) is left out, and the notice line counts them. The startup mark travels
  with the file (435: `startup`, its program's name): on import it moves only onto a
  program the import added or wrote over; skipped, or a file with none, the mark stays.
- **Export everything / Import everything:** one backup file, `hh-backup/2`: every slot's game
  with its whole action list, every checkpoint, both libraries (435: with the startup mark,
  `libraries.startup`; one with none takes its game's own mark) and the settings. Import is a
  restore: after a confirmation it replaces what the browser holds and reloads to the slot that was in play,
  paused; the game it replaces is that slot's newest autosave, under Latest. All of the games and checkpoints
  land or none does (429: storage may not take them), and then the game plays on; its autosave is written first. A game this
  build cannot read is left out with its checkpoints (the confirmation says so); with none
  readable nothing is replaced.
- **Export** on a checkpoint writes it (`hh-save/2`); **Import save…** adds one to the slot's
  kept checkpoints.
- **Wipe everything** (Settings) clears every slot, both libraries and the settings, and the page
  reloads as a first visit.

The browser check of all of this, through the page's own controls:
`experiments/results/632_splash_slots_modes_checkpoints/check.mjs`.
