# web: the Helium Hustle client

The playable browser game on `hh-wasm`: Vite + TypeScript + Preact. It renders the
engine's view and sends actions; every price, rate, cap and unlock comes from the engine ([../docs/architecture.md](../docs/architecture.md), *The view*). Desktop, 1280
to 2560 px wide, in the Earthrise theme (light or dark, *Theme* below).

## Build and run

Needs the root README's *Toolchain*.

```sh
cd web
npm ci                                       # once per worktree (~10 s)
npm run dev                                  # builds the wasm, then serves http://localhost:5173/
npm run game -- --port 5320 --strictPort     # conductor's Run game: npm install and wasm skipped if unchanged (~1 s)
npm run wasm                                 # only rebuild web/src/wasm/ (~80 s cold, ~5 s warm, <1 s unchanged)
npm run check                                # typecheck
npm run build                                # wasm + typecheck + static site in web/dist/
npm run preview                              # serve web/dist/
```

- **A fresh worktree fails `tsc`** (`npm run check`, so `npm test`) until `npm run wasm` has
  built `web/src/wasm/`.
- **On the LAN:** the dev server and preview listen on every interface (`host: true` in
  `vite.config.ts`) and print a Network URL, so another PC on the local network can play.
- **Under a launcher that kills by pid** (conductor's `start`): `npm`/`npx` leave the server
  as a grandchild a tree kill can miss: start `node node_modules/vite/bin/vite.js
  [preview] --port <p> --strictPort`, or kill by port (`netstat -ano`, `taskkill //F //PID`).
- **The wasm build:** `scripts/build-wasm.mjs` runs `wasm-pack build crates/hh-wasm
  --target web --release` into `web/src/wasm/` (git-ignored), skipped when its inputs' hash
  matches `web/src/wasm/.inputs` (inputs and options: the script's header). It reads a
  relative `CARGO_TARGET_DIR` from the repo root.
- **While the dev server runs**, editing `crates/hh-core`, `hh-sim` or `hh-wasm`, `content/`,
  `scenarios/`, `configs/sim/` or `configs/battle.json` rebuilds the wasm and reloads the
  page; a
  `configs/baseline.json` edit reloads it. A failed rebuild keeps the last good engine.

## Flock battle prototype

`flock.html` (336) is a separate page that tries out a flocking look for the space battle
before the game takes it. Under Run game it's at <http://localhost:5320/flock.html>.
`npm run flock` starts the dev server and opens it. It replays real arrival waves
(`src/flock/fights.json`, recorded by a skilled career and picked by
`experiments/results/336_flock_battle_prototype/pick_fights.py`) through `engine.battleSession`.
Each flock follows its unit, its craft count follows the unit's hull, and the outcome is the
engine's; the status line says whether the replay still matches the record. Flock motion,
launches and effects are only drawn (`src/flock/world.ts`). The scout fight scene is
choreographed: scout fights have no tick battle in the rules. You can set the scene and any
slider from the address, e.g. `?scene=f0w3&speed=0.5&inertia=2`.

## Checks

`npm run e2e` (the browser check) and `npm run qa` (the QA checker) against `vite preview`,
`npm run unit` in Node: [TESTING.md](TESTING.md).

## The screen

Three columns, a status bar:

- **Left** (`Left.tsx`): the title, the nav grid (`content/nav.json`, by `navSlots.ts`; a dot marks a tile new this run or
  its panel holding something new; Launch Pads' green while a pad is ready, red while one
  has No cargo, yellow while one is full but short of propellant), the speed buttons, Resources (amount / cap and the rate a day; "+9 CAP"
  muted, "−7 SHORT" red; a click opens the last day's sources and sinks), the ideology
  ranks once Ideologies is unlocked, then the Adversaries tracker (`adversaries.tsx`).
- **Middle:** a starry sky, then the active panel. Buildings (`Buildings.tsx`): the Land bar,
  then the categories' sections packed into rows by fit (`sectionPack.ts`), one fold per
  row. A click on an affordable card (outlined in green) builds one (Shift: up to ten;
  ignored for 0.5 s after a popup closes); any other says why it can't. Lines and prices
  hover their math.
  Research cards work the same way (no outline). Commands: a card per verb, a target
  dropdown. Pad cards tint their head: green Ready, yellow Paused or No cargo, red full but
  short of fuel. Stats: a Boredom section (by source, then per day), then every other resource's
  breakdown. Story (`Story.tsx`): the quest archive, a spine of main-story beats under
  painted act bands, side quests off it (docs/rulings/story-ui.md, *Story cards*);
  Achievements: the grid (282), rows of six with each entry's progress and each row's reward. Acts 3 and 4 (`Saga.tsx`, DRAFT; `docs/arc.md`):
  Vault, Dyson (the outcome, once won).
- **Right** (`Right.tsx`): the main quest in its own top slot; program tabs A to E (each
  the engine's status light, and a ⚙ count with processors: "B ⚙1") with processors −/+,
  Reset, Save / Load (`Library.tsx`, the loadout library); a line per
  instruction (`ProgramLines.tsx`, row editors in `ProgramLogic.tsx`), dragged to reorder,
  tinted by today's outcome, the next line framed. Above 10x a redraw covers several days:
  each line shows its outcome over them (`advance_run`'s `lines`). Below the program:
  Events (each one-off and project completion this run, `store.ts` `eventLines`, a click
  reopening its popup), Side Quests and Recent Activity, each fold with an unread count or
  progress (docs/rulings/story-ui.md, *Right panel*); at the foot the quest picture (else
  the horizon), Recent Activity filling the height above it (Show all).
- **Bottom:** the calendar line ("Timeline 1 · 2125, day 354 · Run 5"; before the reveal date
  and run; years until arrival only in Space and the Timeline view, 258), Boredom and Energy with their rates
  (in Act 1 boredom is a plain number with its daily rate; from Act 2 a bar against its cap,
  "cap tomorrow" the day before a forced retirement); with Cheats on, the autoplayer's
  On/Off and Click through (`ui/Autoplay.tsx`, below).
- **Takeover views** (`Takeover.tsx`, listed in `ui/App.tsx`): a large view over the middle
  and right columns, under a slim strip with the day, key resources and
  pause; the game runs on behind it. Esc or a nav tile closes one. Users: the Cortex
  (`Cortex.tsx`; layout, decoration, CSS: `cortex*.ts`; its nav tile, with the green point
  dot, shows once quest 2.2 Artificial Cognition is done), Earth Tech (`EarthTechView.tsx`, its nav tile), the
  Timeline (`TimelineView.tsx`, its nav tile), the Space screen (`SpaceView.tsx`, its nav
  tile; arrival waves in `ArrivalBattle.tsx`), the battle mock (`BattleView.tsx`, from
  Cheats; pauses the game) and
  **Programs** (`Programs.tsx`):
  Text (`TextEditor.tsx`) and Blocks, the gutter (`Gutter.tsx`) and All instructions
  (`Instructions.tsx`: one entry per shape, the filter in `instructionRows.ts`, the hover
  placed by `helpPlace.ts`; docs/ui/programs.md).
- **Modals**, each holding the clock: the run summary (the ended run's last state behind
  it, saved with it); the story modal (`story.ts` `tellPages`, unit-checked) at a main-quest
  change, a side quest's or project's completion and each one-off event, the new task last
  (a new game: the first quest's; the autopilot: none; a load: a saved chain's unread pages;
  after a summary, once closed).

Rates are per day; dates read "Year 4, day 112" (`format.ts`; durations stay in days), Act
2's status bar "2134, day 40"; resource lists on cards follow the Resources
panel's order (`ui/resourceOrder.ts`); numbers past 10,000 use K/M/B/T. **"New" markers** are the UI's own, not
state: what is visible when a run starts (or the page loads) is the baseline; anything
revealed later in the run gets an accent edge (cards, rows) or dot (nav tiles) until
hovered or opened.

## Theme

Earthrise, light (the default) or dark, picked in Options or the debug menu,
remembered in `localStorage` `hh.theme` (`index.html` applies it before the first paint).
The two share markup, layout and art; only the color tokens atop `src/style.css` differ,
so switching moves nothing (e2e-checked). Chips (resources, axes, adversaries) keep their true
colors in both; an ideology axis drawn as text uses its `axis-<id>` class, which has a
readable variant per theme. `src/style.css` is one global namespace, so a view's classes
carry its prefix (`space-`, `bt-`, `et-`, `kbeat-`): 250's `.beat-*` hit the Story view's.

**Art** (each loader's header names the files and the write-up that made them): card
pictures for buildings, projects and ideology, `src/ui/cardArt.ts` over
`src/assets/{buildings,projects,ideology}/`; chips (research ones too: a `"BG"` fill takes
the chip's category color), nav icons and the horizon, `src/ui/icons.tsx` (a nav `<id>.svg`
stands in for an unpainted `<id>.webp`); act bands, quest pictures and the sky,
`src/ui/art.tsx`. The sky (`.sky`) is home for a later live base view: replace what it draws,
keep its box.

## Using it

- **Speed:** Pause, 1x to 10x, and 50x and 200x once Accelerated Scheduling is bought
  (or Cheats' All speeds; else a pick or save drops to 10x); at 1x a day a
  second. Each timer wake (100 ms) runs the ticks owed since the last, so a throttled tab
  catches up (stopping at a retirement, fall, wave or beat); a closed page is paused. Keys: space
  pauses or resumes, 1 to 5 pick 1x to 200x; a card reached with Tab buys on Enter.
- **Actions** apply between ticks, stamped with the current tick; an illegal one shows the
  engine's reason in the notice line.
- **Autosave:** `localStorage` `hh.save`, at most once a second while ticking, on every
  action and speed change, and when the page is hidden or closed: the state, the record
  and the speed (a speed no longer offered reloads as 1x), tagged with the rules revision and config
  hash. A save from another revision or config, or one the engine can't read, is
  discarded with a notice.
- **One tab at a time:** a page claims the save when it loads; a tab already playing it
  sees the change (`storage` event), stops and says to reload.
- **Debug menu** (Options → Debug): the theme, a scenario (`scenarios/`) or a new game from
  a seed; *Check replay* replays the record in wasm and compares fingerprints; the debug info line
  (`#debug-info`). **Cheats** (on by default for now, 289; `hh.cheats` '0' switches them off):
  the Earth Tech and Ideologies views' reveal of what's hidden (display only), **Set current quest** (docs/rulings/sim.md), the mock views,
  the space battle, the checkpoints, the autoplayer (the **cheat building**, hh-core `cheat.rs`, has no
  card since 337: scripts take it through `window.hhDebug.cheat`). Engine actions:
  replay stays exact; any cheat marks the save cheated (debug info only), the autopilot
  ACCELERATED too. Grant, set boredom, complete research, jump ahead and the autopilot
  ([simulator.md](../docs/simulator.md#accelerators)) have no controls (213): scripts use
  `window.hhDebug` (`src/debugHook.ts`, wrapped by `cdp.mjs`'s `driver`).
- **The autoplayer** (docs/rulings/sim.md; `hh_sim::live`, wasm `Autoplayer`): Options'
  Autoplayer section has a select per `autoplayer_info` parameter. `runTicks` stops at its
  looks, applying its actions by `applyNow` (`act`'s path); a modal holding the clock holds
  it too, unless Click through. **Off saves a named checkpoint** (the 10 newest in
  `hh.checkpoints`, under Cheats with Load and Delete): Load closes the career's log and
  reloads the page to it under a new log, header `human_from_tick`. It and the autopilot
  never play at once.

## Play logs

Every career recorded as played, where the logs land and what reads them: [PLAYLOGS.md](PLAYLOGS.md).

## Source

`src/store.ts` holds the game in play (actions, ticking, saves, "new" markers, the run
summary; its header indexes its sections), `src/autoplay.ts` the autopilot and the live
autoplayer (handed the store's internals by `initAutoplay`), `src/story.ts` what the story modal tells
(pure), `src/playlog.ts` the play log's client half (the queue, sends to `/__playlog`,
career ids), `src/ui/` the panels; each file's header says the rest. The config is
`configs/baseline.json`, imported at build time.

- **A new popup kind:** a `StoryPage` builder in `story.ts` (as `eventPages`,
  `projectPages`), its loop in `tellPages`, and, to list it under Events, a line kind in
  `store.ts` `eventLines`. The flow: `tell` queues `tellPages`' pages, `openStory` shows
  them, `ui/App.tsx` `StoryModal` renders them. Quest text comes in two view types,
  `StoryView` (`v.story`, completed and chain quests) and `SideQuestView`
  (`v.side_quests`, open ones): a text change reaches both.
- **Events' data path:** the view's `event_texts` → `store.ts` `listedEvents` (every
  one fired this run), with `project_done`, → `eventLines` (one keyed line each) →
  `eventItems` (the keys, for unread counts) → `ui/Right.tsx`.
- **Debug actions** go through `act()`, which refuses every action while a popup, the run
  summary or the autopilot is up; a refused cheat sets the notice line (jump ahead too).
