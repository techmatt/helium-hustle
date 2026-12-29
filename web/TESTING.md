# web: browser checks

The client's checks: the e2e browser check, the unit checks and the QA checker. Building
and serving the page: [README.md](README.md). e2e and qa share the DevTools harness
`scripts/cdp.mjs`, whose `driver()` holds the page helpers both use (`panel`, a panel or a
takeover by `TAKEOVER_TILES`; `runOnly`, `pickCommand`, `debugMenu`: the Menu's Developer
section (`panel('menu')` lands on its Settings tab; `menuTab('saves')` for Saves), drawn only behind `?dev`, which `pageUrl` adds to `HH_URL`; 372; a one-off driver
handing `driver(b, { url })` its own `url` passes `pageUrl()`'s or adds `?dev` itself (`load`
opens `url` as given), or `debugMenu` and `cheats` find no section; `driver()` returns page
helpers only: `evaluate` and `send` are on `launch()`'s object; `checkpoint(quest)` loads a quest's saved checkpoint and
`namedCheckpoint(id)` a New game from… one, `[data-checkpoint="<id>"]`, each waiting out the
reload): a UI change a helper reads is fixed there once. **Cheats are on by default** (289) and own every programming
unlock from day 0 (293): a check of those unlocks calls the driver's `setCheats(false)`
before starting its game.

**A summary's Continue plays on at 1x in every lane** (435): `launch()` stores Settings'
"Speed after retirement" as 1x where a script stores none (the page's default is Pause,
which leaves the new run paused); `launch({ afterRetirement: null })` keeps the default.

**When to run them** (light testing per item, CLAUDE.md): a `web/` change runs `npm test`,
the web fast lane (`npm run check` then `npm run unit`, ~6 s: tsc ~2 s, `unit/pageLoads.mjs` ~2.5 s). e2e (~2.5-3.5 min)
runs after a rules change to how programs run or light (the only check that reads the page's
program rows: four of its checks were stale after 430) or to what Act 1's first run is played by
(it plays that opening; docs/rules-changes.md), else it and qa (three passes, ~20-30 min)
run only in a bug hunt or when the prompt asks; an item that changes a helper
they read still fixes it, unrun. One browser at a time on this machine: several exhaust
its memory.

**The engine in Node, no browser**: import `src/wasm/hh_wasm.js` and initialize it with the
bytes, `await m.default({ module_or_path: readFileSync('src/wasm/hh_wasm_bg.wasm') })` (after
`npm run wasm`); e.g. `experiments/results/209_space_battle_fleet_and_core/parity.mjs`.

## Browser check

`npm run e2e` (`scripts/e2e.mjs`) drives headless Edge or Chrome over the DevTools
protocol (no packages; the harness, shared with qa, is `scripts/cdp.mjs`) against a
served page: `HH_URL`, required (it exits naming `vite preview` when unset; after a rules change
build once `cargo test-all` has rewritten the checkpoints: `dist/` holds its own copies),
`HH_BROWSER` for a browser off the usual paths, `HH_SHOTS=<dir>` to save PNGs (in the
item's `out/<item>/`: CLAUDE.md, *Files and wording*).
About 2:30 (148 s in 383, a quiet box; each section prints its time): section 1 ~1:08
(Act 1's opening at 10x, its fastest, to Full Load, then the Telescope's checkpoint and the
autopilot into Act 2), 3 and 6 ~19 s each, 10 ~10 s, the rest ~1-6 s each. Game time at the
page's speeds is most of it: what is left to cut is in 383's write-up.
`HH_ONLY=<n>[,<n>...]` runs only those sections (what a skipped one leaves behind is set up
directly): a changed check's own section first. **What each section checks is `scripts/e2e.mjs`'s header**; in short, run in the
order 1, 2, 3, 6 to 12, 5, 4. Quests are named by id in content's order, never by number.
Act 1 is one run (288): where a section needs a new run from an Act 1 scenario, `endRun()`
completes the main quest by cheat through the Telescope, whose completion retires the run
into Act 2 (as the driver's `toAct2` does from an Act 1 checkpoint).

1. A fresh game through the normal UI only, the opening through Full Load, no Retirement and
   no boredom cap; then from the Telescope's checkpoint into Act 2 (2120, run 2, no run
   summary), and at Act 2's boredom cap the forced retirement's summary and the next run.
2. Every panel (`late_unlocks`), the cheats and the replay check.
3. Speeds, click-to-buy, a reload keeping the save, another revision's save loaded as it is (290).
4. The theme: the toggles move no element's box; a reload keeps it.
5. Readability: capped rates, Resources' groups, affordable cards, a pad's states, Events.
6. Program instructions (`programLogic`): an `if` / `build` program through the editor,
   verb lines (Pause and Resume a Smelter: Pause names only buildings with upkeep, 269), a
   loadout in the next run.
7. Programs, Text mode: a pasted program with red and amber lines, round-tripped.
8. `else` (`programElse`): text and blocks agree, each pass runs its branch.
9. The All instructions panel (`instructionPanel`).
10. The Programs view's Blocks mode (`programsBlocks`).
11. Story and Achievements (`storyView`), played by the autopilot to Friends in High Places (`qa_voice`).
12. Blank lines, colons and indents in Text mode (`textLayout`).

Any uncaught page error fails the run. Run it against `vite preview` (CLAUDE.md).
`panel()` closes the Developer section; `grant()` and the other cheats go through `window.hhDebug`
and need no menu open.
In Act 2, `#day` shows the calendar year ("2134"; the full date is in the line's hover; also
`[data-testid="calendar-year"]`). A run that ends during a jump retires into a gap of
calendar years the screen never shows. A jump stops at a big beat's moment (any scene trigger's:
its year, a fall, a scout wave, the career's first scout kill, ATLAS met; 234,
`timeline::beats_met`), so its slides show on their day. A jump plays no actions, so its runs
earn nothing: screenshots that need real figures play on with the live autoplayer at 200x
(`#autoplay-toggle`, `#autoplay-click-through`; 243's `check.mjs`). Hovers go through
`launch()`'s `send` (`Input.dispatchMouseEvent`).
A story modal refuses every action and speed until read: `readStory()` reads one through
(the driver's), `autoStory()` clicks every later one away until the page is left.

- **What the game tells the player, as text:** `HH_URL=… node web/scripts/panels.mjs [START]` (~25 s)
  writes each open panel's text and every hover card in it to `out/panels/<START>/<panel>.txt`
  (START a named checkpoint, a quest id or a scenario; `mid_act2` by default). An audit or a
  text pass starts from these, not from the sources.
- **The page's handles:** a nav tile is `.nav-tile[data-nav="<panel id>"]` (`panel(id)`); `runOnly`
  and `pickCommand` take a content command id (`cloud_compute`); a building is bought by clicking
  its card, `.card.building[data-id="<id>"]`.
- **A line's outcomes** are read over days with `overDays(read, days, until)`: a program lights
  one costed line a day (430), and a redraw can cover two days, so a check never counts redraws.
- **Under load it flakes:** section 6's "guarded line built" outcome check fails beside a cargo
  build (once even with nothing beside it, then passing on a rerun). Section 1's double-click-on-Continue check has flaked once too.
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
- **An arrival wave by cheats** (273's `check.mjs`): `warships` (opens Space), `to_arrival`,
  then a year's scene can stop the jump: read it away, jump a day until `arrival-battle`.
- **Act 2 and First Contact:** the driver's routes. `checkpoint(quest)` loads a quest's saved
  checkpoint (Set current quest), throwing on a stale one's `#notice`; `toAct2({ quest })`
  reaches Act 2 paused, a day in (default 2.1's checkpoint, 2120; from an Act 1 one, such as
  the Telescope's, its quests are completed by cheat until the Telescope's ends the run); `toFirstContact({ onRetire })` jumps to 2160 with one hand retirement from
  2153; `clearModals({ until, on })` clicks away popups, scenes, summaries and the
  arrival's battle (`on`: a hook per screen, qa's captures). qa's Act 2 phase uses all four.
  These turn Cheats on, which grants the programming unlocks for good; `toAct2Plain({ inAct1 })`
  keeps them off (new-player checks).
  A scenario's top-level `projects` are completed, not opened (docs/scenarios.md); a project
  the first retirement opens (the Blueprint Archive, Foundation Grant) is fundable only once
  a run has retired, as in every state `toAct2()` reaches.
- **Act 2 with ideology ranks** (no cheat sets them): `toAct2`, then the driver's
  `setIdeology({ humanist: 510 })`; anything else in the state, its `editSave`.
- **A program on Tech levels** (438's `check.mjs`): the `mid_act2` checkpoint, then the
  cheats `{ kind: 'programming_unlocks' }` (Conditional Logic, Metaprogramming's `focus`) and
  `{ kind: 'earth_tech_row', upgrade: '<row id>' }`, which puts a track's Tech level at that
  row with no points; `hhDebug.program(0)` reads the pointer, outcomes and conditions per day.
- **A programming unlock on a named checkpoint** (431): the *New game from…* starts draw only
  with Cheats on, and Cheats own every unlock. Load the checkpoint, then switch Cheats off
  from the reload on (`Page.addScriptToEvaluateOnNewDocument` setting `hh.cheats` to '0',
  registered after the first load).
- **A Cortex talent bought while paused is a draft** (376): play a day before reading
  `view().processors`. A forced retirement can stop on a story page: to reach the next run,
  retire by hand through `[data-testid="retire"]` (436).
- **The Space screen's card dropdowns** are `<details data-testid="space-more-<id>">`: a
  check script opens one by setting its `open`.
- Edge needs an **absolute** `--user-data-dir` (the script resolves it).
- Leaving a page fires `pagehide`, then `visibilitychange`; the page saves on both, so a
  test editing the save does it after both, or edits `localStorage` then sets
  `Storage.prototype.setItem = () => {}` before reloading (104's and 117's `check.mjs`),
  or edits it, then dispatches `new StorageEvent('storage', { key: 'hh.save' })` in the
  page: it stands down as if another tab took the career and writes nothing more, so the
  reload reads the patch (155's `check.mjs`).

`npm run unit` (Node, no page) runs `scripts/unit.mjs`, every part in `scripts/unit/` (a topic each; one runs alone too) over the client's
pure helpers (what each group holds: `grep -n '^// ' web/scripts/unit/*.mjs`; that each picture and content row's
art has its file is hh-core's `tests/art.rs`); then `scripts/contrast.mjs`
the text-on-background pairs in its hand-kept `PAIRS` list, in both themes, at
4.5:1 (7:1 for `pos-text`, the Resources rates' green): a new token needs its pairs there;
then `scripts/css.mjs`: no two top-level rules for one lone selector set the same property
(124's second global `.card-body` restyled every card; a selector list or `@media` passes);
then `scripts/testids.mjs`: every `data-testid` that qa.mjs, e2e.mjs, cdp.mjs and audit.mjs query is
in `web/src` (literal or template; 250's `space-concern` went stale unseen); then `scripts/names.mjs`:
no unused or undefined name in `web/scripts/*.mjs` or `scripts/unit/`, which `tsc`'s own run leaves out.

## Driving Act 2 by hand (a one-off script)

299's play-through (`experiments/results/299_ships_quests_excess_prose/`, `play.mjs`) on
`driver()`: call `load()` before `toAct2()` (its `checkpoint()` needs the page up); a side
quest gives no popup when it opens, only a right-column entry (`[data-side-quest]`, a click
shows it); `hhDebug.swarm()` is null until `scouts_seen` (a `warships` cheat sets it); the
Cortex's panel has no `data-panel` (wait on `[data-testid="cortex"]`, not `panel('cortex')`);
a timeline-1 arrival can run to the battle's time limit, so `clearModals` clicks the battle's
Skip (`battle-skip`, 338). An arrival wave holds no clock: `hhDebug.screens()` reads what
holds or shows. `complete_quest` meets only the main quest; a
goal already met (Armada's fleet share after a `warships` cheat) completes on the next day.

A one-off driver feeding the page a file and catching one it offers (396's
`experiments/results/396_menu_saves_restart_points_global_libraries/saves_check.mjs`):
`Page.setInterceptFileChooserDialog`, click the button, then `DOM.setFileInputFiles` on the
hidden `[data-testid="file-input"]`; a download is read by patching `URL.createObjectURL`
through `Page.addScriptToEvaluateOnNewDocument`. A `content/panels.json` id is
`<panel>.<line>` with one dot: a second dot fails only at engine load (the page's "Engine
failed to load: unreachable"), so run `cargo test-fast` after adding rows.

## QA checker

`npm run qa` (`scripts/qa.mjs`), what it audits, its options and output: [QA.md](QA.md).
