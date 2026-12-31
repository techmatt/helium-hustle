# web: an item's own browser script

Recipes for a one-off check on `scripts/cdp.mjs`'s `launch` and `driver`. The usual order (launch,
load, a checkpoint, story modals away, then the steps) and the list of helpers are in that file's
header. The repo's own checks, when each runs, and the driver's ground rules: [TESTING.md](TESTING.md).

- **What the game tells the player, as text:** `HH_URL=… node web/scripts/panels.mjs [START]` (~25 s)
  writes each open panel's text and every hover card in it to `out/panels/<START>/<panel>.txt`
  (START a named checkpoint, a quest id or a scenario; `mid_act2` by default). An audit or a
  text pass starts from these, not from the sources.
- **The page's handles:** a nav tile is `.nav-tile[data-nav="<panel id>"]` (`panel(id)`); `runOnly`
  and `pickCommand` take a content command id (`cloud_compute`); a building is bought by clicking
  its card, `.card.building[data-id="<id>"]`.
- **The driver's `speed()` repeats its click** (up to a second) until that speed shows
  pressed: a popup opening as a pause lands refuses it, and `autoStory` reading it resumes
  the speed before it.
- **The late UI for screenshots:** `experiments/results/027_art_in_game/shots.mjs`
  (`pad_loading`, cheats, ~20 s).
- **The first speculator wave:** scenario `speculators_due` (no other scenario has pads that
  load with the speculators unseen; He-3 caps at 20 and propellant at 30 without depots): pick
  He-3 on both pads, launch by hand, grant He-3 and propellant as they run low (116's `check.mjs`).
- **An item's check script** (`experiments/results/<item>/check.mjs`, 116's and 119's are
  short) uses `cdp.mjs`'s `launch` and `driver` (its header lists the helpers: scenarios,
  programs written and saved, real keys; `toArrival({ warships })` reaches the arrival battle; one a second script needs goes there). Start from a scenario's numbers: cheat
  grants refuse negative amounts, so nothing can be lowered. One-offs fire only under real play (the
  autopilot plays past popups): 112's `check_prop.mjs` takes two autopilot quest steps, then
  launches by hand with grants and 4-day jumps. What each scenario reaches is its
  `description` in `scenarios/<name>.json` (the Developer section's hover). Cheat grants clamp at
  the resource's cap (boredom at its cap), so a stock above cap needs a cap building first
  (it then stays over when the cap falls: over-cap stock, docs/rules/economy.md).
  A popup holds the clock, so a check reads it away (`autoStory`) before timing days.
- **A system card** (603): any one-off is listed in Events, its popup a click away, once `editSave` puts its id in
  `g.run.events` (603's `check.mjs`); each one firing for real, after its scene or quest: 594's `check.mjs cards`.
- **An arrival wave by cheats** (273's `check.mjs`): `warships` (opens Space), `to_arrival`,
  then a year's scene can stop the jump: read it away, jump a day until `arrival-battle`.
- **Act 2 and First Contact:** the driver's routes. `checkpoint(quest)` loads a quest's saved
  checkpoint (Set current quest), throwing on a stale one's `#notice`; `toAct2({ quest })`
  reaches Act 2 paused, a day in (default The Lunar Frontier's checkpoint, 2120; from an Act 1 one, such as
  the Telescope's, its quests are completed by cheat until the Telescope's ends the run); `toFirstContact({ onRetire })` jumps to 2160 with one hand retirement from
  2153; `clearModals({ until, on })` clicks away popups, scenes, summaries and the
  arrival's battle (`on`: a hook per screen, qa's captures). qa's Act 2 phase uses all four.
  These turn Cheats on. The Lunar Frontier's checkpoint and the two Act 2 starts own the program language and both
  fast speeds (563); an Act 1 checkpoint and a new game own none: the driver's `ownKept()` grants all
  five (`kept_research`), `toAct2Plain({ inAct1 })` reaches Act 2 without them. A run's own research (Geopolitical
  Intelligence, which `fund <ideology>` waits on) stays locked under that cheat: `completeResearch()` opens it.
  A scenario's top-level `projects` are completed, not opened (docs/scenarios.md); a project
  the first retirement opens (the Blueprint Archive, Foundation Grant) is fundable only once
  a run has retired, as in every state `toAct2()` reaches.
- **Several starts in one browser profile share the Library** (563): saving a second program under a
  held name asks to overwrite, and marking it again unmarks it, so use a profile a start. A running
  `set speed` line overrides a speed key: clear the program before testing the keys.
- **e2e's `partialDay` leaves Programs in Text mode:** a check added after it clicks
  `[data-testid="mode-blocks"]` first.
- **Lines added in Blocks** (607's `check.mjs`): click `[data-testid="instructions"] [data-shape="<label>"]`, the label whole
  (`build <building> [up to N]`); a row's fields are inside `.block-lines .line[data-line="N"]`.
- **The driver's `setValue` fires only `input`:** a NumberField commits on `change`, so dispatch one after it.
- **Act 2 with ideology ranks** (no cheat sets them): `toAct2`, then the driver's
  `setIdeology({ humanist: 510 })`; anything else in the state, its `editSave`. That writes the state as given: data
  centers added there run no programs until `run.resources.processors` is raised too.
- **A program on Tech levels** (438's `check.mjs`): the `mid_act2` checkpoint, then the
  cheat (it owns the program language already) `{ kind: 'earth_tech_row', upgrade: '<row id>' }`, which puts a track's Tech level at that
  row with no points; `hhDebug.program(0)` reads the pointer, outcomes and conditions per day.
  The `cortex` scenario refuses that cheat (it has no timeline). `completeResearch` also grants the
  hidden Modular Construction, a price growth cut: read prices before it (577).
- **A Cortex talent bought while paused is a draft** (376): play a day before reading
  `view().processors`. Click the shape drawn at the node's center: the `[data-node]` group itself takes no clicks (577). A forced retirement can stop on a story page: to reach the next run,
  retire by hand through `[data-testid="retire"]` (436).
- **The Space screen on a state of your own** (596's `states.mjs` and `page.mjs`): a checkpoint's state edited
  in Node (scouts, warships, keels, alert level) and served as `mid_act2`. `window.hhDebug.field()` gives what the
  field drew last (labels, each scout's place, each ship's craft). One `evaluate` may wait 30 s at most, so record
  into a `window` variable and poll it; the career's first scout destroyed opens a story page, which holds the clock.
- **Scouts from First Contact to the arrival** (608's `check.mjs`): `view().swarm` is null until the career's first scout.
  To pile scouts up, empty `swarm.ships` and `building` by `editSave` before each jump, with the `boost` cheat's boredom at 0,
  or a forced retirement's gap skips eight years. A rules change that renames a param needs `hh-sim checkpoints make` first.
- **The Space screen's card dropdowns** are `<details data-testid="space-more-<id>">`: a
  check script opens one by setting its `open`.
- Edge needs an **absolute** `--user-data-dir` (the script resolves it).
- Leaving a page fires `pagehide`, then `visibilitychange`; the page saves on both, so a
  test editing the save does it after both, or edits `localStorage` then sets
  `Storage.prototype.setItem = () => {}` before reloading (104's and 117's `check.mjs`),
  or edits it, then dispatches `new StorageEvent('storage', { key: 'hh.save' })` in the
  page: it stands down as if another tab took the career and writes nothing more, so the
  reload reads the patch (155's `check.mjs`).

- **A row dragged for real** (578's `check.mjs`, `dragRow`): `Input.setInterceptDrags`, then
  `Input.dispatchDragEvent`; plain mouse events start the drag but a headless browser never drops it. The browser scrolls a list held at its edge.

## Driving Act 2 by hand (a one-off script)

299's play-through (`experiments/results/299_ships_quests_excess_prose/`, `play.mjs`) on
`driver()`: call `load()` before `toAct2()` (its `checkpoint()` needs the page up); a side
quest gives no popup when it opens, only a cell in the side quests' block (`[data-side-quest]`, a click
shows it); `hhDebug.swarm()` is null until `scouts_seen` (a `warships` cheat sets it); the
Cortex's panel has no `data-panel` (wait on `[data-testid="cortex"]`, not `panel('cortex')`);
a timeline-1 arrival can play for minutes with a strong fleet, so `clearModals` clicks the battle's
Skip (`battle-skip`, 338). While a wave is on screen the speed bar is the battle's (`speed-bar`, `data-for="battle"`:
0, 1 and 3 only, 612), so press the game's speeds before or after it. An arrival wave holds no clock: `hhDebug.screens()` reads what
holds or shows. `complete_quest` meets only the main quest; a
goal already met (Busy Skies' fleet share after a `warships` cheat) completes on the next day.
A card shortens a number from 10,000 up ("82.6K"), so read an exact cost from `hhDebug.view().projects` (600).

A one-off driver feeding the page a file and catching one it offers (396's
`experiments/results/396_menu_saves_restart_points_global_libraries/saves_check.mjs`):
`Page.setInterceptFileChooserDialog`, click the button, then `DOM.setFileInputFiles` on the
hidden `[data-testid="file-input"]`; a download is read by patching `URL.createObjectURL`
through `Page.addScriptToEvaluateOnNewDocument`. A `content/panels.json` id is
`<panel>.<line>` with one dot: a second dot fails only at engine load (the page's "Engine
failed to load: unreachable"), so run `cargo test-fast` after adding rows.
