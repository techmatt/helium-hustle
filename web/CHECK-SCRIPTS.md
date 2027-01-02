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
  its card, `.card.building[data-id="<id>"]`. In `writeProgram`'s text a command is its line as the game
  writes it (`sell cloud compute`, not its id; samples: qa.mjs's `GRAMMAR`). The Commands panel puts a verb's
  targets in one card with a list: `pickCommand(id)` picks one.
- **The driver's `hover(sel)`** opens a hover card (`#help-card`): `sel` is the element with the `data-help` or
  `data-tip`, as a row around it is wider and its center can miss.
- **The driver's `speed()` repeats its click** (up to a second) until that speed shows
  pressed: a popup opening as a pause lands refuses it, and `autoStory` reading it resumes
  the speed before it.
- **Timing the page at 200x** (643's `check.mjs speed`): an unread popup holds the clock, so jump past the first days,
  `clearModals()`, `autoStory()`, and check that the days counted are ~200 a second.
- **The late UI for screenshots:** `experiments/results/027_art_in_game/shots.mjs`
  (`pad_loading`, cheats, ~20 s).
- **The first speculator wave:** scenario `speculators_due` (no other scenario has pads that
  load with the speculators unseen; He-3 caps at 20 and propellant at 30 without depots): pick
  He-3 on both pads, launch by hand (three launches at least: 627), grant He-3 and propellant as they run low (116's `check.mjs`).
- **An item's check script** (`experiments/results/<item>/check.mjs`, 116's and 119's are
  short) uses `cdp.mjs`'s `launch` and `driver` (its header lists the helpers: scenarios,
  programs written and saved, real keys; one a second script needs goes there). Start from a scenario's numbers: cheat
  grants refuse negative amounts, so nothing can be lowered. One-offs fire only under real play (the
  autopilot plays past popups): 112's `check_prop.mjs` takes two autopilot quest steps, then
  launches by hand with grants and 4-day jumps. What each scenario reaches is its
  `description` in `scenarios/<name>.json` (the Developer section's hover). Cheat grants clamp at
  the resource's cap (boredom at its cap), so a stock above cap needs a cap building first
  (it then stays over when the cap falls: over-cap stock, docs/rules/economy.md).
  A popup holds the clock, so a check reads it away (`autoStory`) before timing days.
- **A system card** (603): any one-off is listed in Events, its popup a click away, once `editSave` puts its id in
  `g.run.events` (603's `check.mjs`); each one firing for real, after its scene or quest: 594's `check.mjs cards`;
  Your Own Warships and Retirement, on the game's state: 635's `check.mjs`. `heldJump` sets boredom to 0 first, so a
  check about boredom uses `setBoredom`, then `jump(1)`.
- **An arrival wave:** `toArrival({ warships })` from Act 2 with Cheats on opens the battle, unclicked;
  `clearModals()` plays it out by Skip. A won arrival: a few hundred warships, then `heldJump(100)` and `clearModals()` in
  a loop until the timeline's number changes, as the three waves are years apart (~2.5 min; 664's `check.mjs`). Not
  thousands: each ship is in the save, which then overfills the browser's storage ("Autosave failed"). A chosen fleet, hull or intel rank: `eve` in `scripts/engine.mjs`, opened by
  `serveState(state, { id })` (`id` the checkpoint it was built from), then `jump(1)`.
- **A state of your own:** `editSave` changes the game in play, `serveState(state)` opens one built in Node with
  `scripts/engine.mjs` ([TESTING.md](TESTING.md)). `hhDebug.act({ type: 'set_active', building, active })` sends any
  plain action, false when refused.
- **A career at main quest X:** `mainBefore(X)` (`scripts/content.mjs`), added by `editSave` to
  `career.completed_quests` (a sorted list). X opens once its own trigger holds too (Busy Skies waits for a fall). To go
  back to X, also drop the quests from X on, but keep `qfirst_encounter` in a career that has won a wave 1, or the chain
  skips to the quest after it. For a quest that counts only runs begun under it, `run.quest_at_start = X` lets this
  one count (573's `check.mjs`).
- **Act 2 and First Contact:** the driver's routes. `checkpoint(quest)` loads a quest's saved
  checkpoint (Set current quest), throwing on a stale one's `#notice`; `toAct2({ quest })`
  reaches Act 2 paused, a day in (default The Lunar Frontier's checkpoint, 2120; from an Act 1 one, such as
  the Telescope's, its quests are completed by cheat until the Telescope's ends the run); `toFirstContact({ onRetire })` jumps to 2160 with one hand retirement from
  2153; `clearModals({ until, on })` clicks away popups, scenes, summaries and the
  arrival's battle (`on`: a hook per screen, qa's captures). qa's Act 2 phase uses all four.
  These turn Cheats on. The Lunar Frontier's checkpoint and the saved starts (docs/checkpoints.md) own the program language and both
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
- **The driver's `setValue`** fires `change` on a select and `input` on a field: a NumberField commits on `change`,
  so dispatch one after it.
- **A field that acts on focus** (the Reserve panel's numbers): the driver's `typeInto(sel, text)`, a real click, the
  text and Enter. A scripted `el.focus()` fires no focus event headless until the page has had real input (663).
- **Act 2 with ideology ranks** (no cheat sets them): `toAct2`, then the driver's
  `setIdeology({ humanist: 510 })`.
- **Buildings by count:** the driver's `own({ data_center: 5, launch_pad: 2 })`, processors and pads with them; copies
  short of upkeep stop paying the next day, so `grant` it. A loaded pad: `editSave` with
  `g.run.pads[0] = { good: 'he3', paused: false, cargo: '100.000000', cooldown: 0 }`.
- **A ship of the player's, finished** (625's `check.mjs`): the class's Earth Tech row by the cheat below, `own({ storage_depot: 100 })`
  before opening Projects (with no store the titanium cap is 20, and `own` reloads the page), Max on its costs, then 740 days in jumps of 30, a `grant` before each.
- **A program on Tech levels** (438's `check.mjs`): the `mid_act2` checkpoint, then the
  cheat (it owns the program language already) `{ kind: 'earth_tech_row', upgrade: '<row id>' }`, which puts a track's Tech level at that
  row with no points; `hhDebug.program(0)` reads the pointer, outcomes and conditions per day.
  The `cortex` scenario refuses that cheat (it has no timeline).
- **A Cortex talent** is bought and given back by the driver's `clickTalent(id, { part, remove })`; while paused that is a
  draft (376), so play a day before reading `view().processors`. A forced retirement can stop on a story page: to reach the next run,
  retire by hand through `[data-testid="retire"]` (436).
- **The Space screen on a state of your own** (596's `states.mjs` and `page.mjs`): a checkpoint's state edited
  in Node (scouts, warships, keels, alert level), opened by `serveState`. `window.hhDebug.field()` gives what the
  field drew last (labels, each scout's place, each ship's craft). One `evaluate` may wait 30 s at most, so record
  into a `window` variable and poll it; the career's first scout destroyed opens a story page, which holds the clock.
- **Start a check once the preview answers:** wait for its log's `Local:` line; a check begun in the same moment stops at once (658).
- **Scouts from First Contact to the arrival** (608's `check.mjs`): `view().swarm` is null until the career's first scout (or timeline 1's end, 658).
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

`launch({ splash: true })` opens the page as a player's visit does, on the splash screen (632's `check.mjs`: new
games, slots, checkpoints, a backup); every other script's page goes straight into slot 1's game.
A one-off driver feeding the page a file and catching one it offers (396's `saves_check.mjs`, whose controls 632 replaced):
`Page.setInterceptFileChooserDialog`, click the button, then `DOM.setFileInputFiles` on the
hidden `[data-testid="file-input"]`; a download is read by patching `URL.createObjectURL`
through `Page.addScriptToEvaluateOnNewDocument`. A `content/panels.json` id is
`<panel>.<line>` with one dot: a second dot fails only at engine load (the page's "Engine
failed to load: unreachable"), so run `cargo test-fast` after adding rows.
