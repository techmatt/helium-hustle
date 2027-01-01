# The splash screen and the Menu

As built (632; the Menu since 396). The rulings: [rulings/ui-options.md](../rulings/ui-options.md).
The slots, the checkpoints, the files and where each is kept: [saves.md](saves.md).

## The splash screen

What a visit opens on (`ui/Splash.tsx`; `ui/Root.tsx` picks it or the game): HELIUM HUSTLE at the
upper left over one painting, then **Continue** (the game last played, "Programmer · Timeline 2, 2164 ·
Run 5"), the three slots, Settings, About and **Skip splash screen**. A slot shows its mode, how
far its game is and when it was last played, with Play and Delete (which asks first); an empty
one, New game. In Act 1 its line gives the year and the run, never a timeline.

- **The game loads behind it** (`store.ts` `start`); its session and its clock start only when the
  player goes in (`enterGame`), so no game day passes and none is owed. Another slot's Play reloads the
  page to that game.
- **The page goes straight into the game** after a refresh or any reload the page does itself (a load, an import,
  another slot), and on every visit with Skip splash screen on (off by default; also in
  Settings; `hh-skip-splash`). With no game to go into, or one that can't be read, the splash shows and says why.
- **The browser scripts skip it:** `cdp.mjs` `launch` sets `window.hhStraight`, and a page with no
  game then starts one in slot 1. `launch({ splash: true })` opens as a player's visit does.
- **The background** (637; `ui/SplashBackground.tsx`) is one painting, darkened in CSS where the text sits,
  with small pieces over it. `ui/splashScene.ts` holds the painting, the pieces' places (in percent of it,
  which hold at every window size) and `MOTION`, every speed, brightness range and interval. Another
  painting is another `SplashScene`.
  - **Lights:** a patch over each window group and lamp, the painting there with its glow turned down, fades in and
    out. So a light is at its brightest as painted, and all start there.
  - **The excavator** travels, digs, then stands still, over and over; a shuttle due crosses only while
    it stands (`ui/splashMotion.ts`, arithmetic alone, which `web/scripts/unit/splashMotion.mjs` runs for an hour of its
    clock). It fades out while the title's or the page's box covers its ground (About in most windows;
    any page in a very wide, low one). A tall window crops the painting's left, and the excavator's ground with it.
  - **One timer** moves them, by opacity and transform. It stops in a hidden tab, with the splash, and under the
    reduced-motion setting, where the lights are as painted, the excavator parked and the sky empty.
  - **Checks:** `experiments/results/637_splash_background_and_motion/check.mjs`; `window.hhSplashSpeed`, set before
    the page loads, runs the splash's clock faster.
- **Settings and About** are the Menu's own, less what needs a game (Cheats, the Developer section).

**The mode view** opens from New game: four cards, Relaxed, Hands-On, Programmer and Ultraviolet
(`panels.json` `mode.*`). Programmer is chosen and the only one to choose; the others are faded. Start
begins the career in that slot, which records its mode (`Save.mode`); nothing reads it but the
splash screen's lines.

## The Menu

The left nav's last tile. Three tabs (`ui/Menu.tsx`), the one last open staying open while the page
lives, and beside them **Title screen**, which saves the game and reloads the page to the splash screen.

- **Saves** (`ui/Saves.tsx`): the slot's checkpoints, the space the site uses, "New game from…"
  (with Cheats on: a saved start loaded into the slot in play, the present autosaved first) and the
  files: [saves.md](saves.md). A row is the Programs Library's own (429: `ui/ListRow.tsx`, the
  Talents library's too): "…" closes on a press outside the row, on Esc, or when focus
  leaves the row; a row keeps to one line, only its name cut (624). Rename's box, and Keep's, takes the whole row
  (620: none of its buttons shows), the name selected; Enter or a press
  elsewhere keeps the name, Esc cancels, a blank one changes nothing.
- **Settings** (`ui/Settings.tsx`): what Options held (the theme, Hide popups for events
  you've seen, Cheats, the Developer section behind `?dev`), Skip splash screen, Break on
  load failure (416), Speed after retirement (below), the saves set aside
  when there are any, and **Wipe everything**, behind a confirmation. A
  set-aside save's **Export** (429: `save.ts` `asideFile`) writes its stored actions inline,
  read back from IndexedDB; chunks missing leave a file named "-partial" listing the gaps in
  `actionsMissing` (positions `[from, to)`), named again beside the row. With no IndexedDB on
  the visit it exports as stored, and the row says its stored actions could not be read.
- **About**: the engine's version, the rules revision, the build stamp (407: when the page
  was built, local date and time, and the short commit), and the keyboard shortcuts the page
  has (Space, 1 to 5, Esc, Enter, Tab (which also takes Text's gray completion) and Shift+Tab, Ctrl+S and Ctrl+Z in the Programs
  view, the keys on a Cortex talent). A new shortcut adds its row to `content/panels.json` (`menu.key_<id>`) and
  its entry to `Menu.tsx`'s `KEYS`.

## Libraries

The Programs Library and the Talents library are the player's, shared by every slot. The engine
still holds them in the career's state (a program's `load` line reads them there, so replay
stays exact); the page keeps the player's copy in browser storage and lays it over every game
as it loads, by one `import_library` and one `import_talents` action (`store.ts` `layLibraries`).
So loading a checkpoint, another slot's game or a "New game from…" start never changes them, and each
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
