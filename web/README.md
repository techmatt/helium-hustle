# web: the Helium Hustle client

The playable browser game on `hh-wasm`: Vite + TypeScript + Preact. It renders the
engine's view and sends actions; every price, rate, cap, unlock and "affordable" comes from
the engine ([../docs/architecture.md](../docs/architecture.md), *The view*). Desktop, 1280
to 2560 px wide, in the Earthrise theme (light or dark, *Theme* below).

## Build and run

Needs the root README's *Toolchain*.

```sh
cd web
npm ci                                       # once per worktree (~10 s)
npm run dev                                  # builds the wasm, then serves http://localhost:5173/
npm run game -- --port 5320 --strictPort     # conductor's Run game: npm install, wasm, vite, each skipped if unchanged (~1 s)
npm run wasm                                 # only rebuild web/src/wasm/ (~80 s cold, ~5 s warm, <1 s unchanged)
npm run check                                # typecheck (needs web/src/wasm/: npm run wasm first)
npm run build                                # wasm + typecheck + static site in web/dist/
npm run preview                              # serve web/dist/
```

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
  `scenarios/` or `configs/sim/` rebuilds the wasm and reloads the page; a
  `configs/baseline.json` edit reloads it. A failed rebuild keeps the last good engine; the error is in the dev server's terminal.

## Checks

`npm run e2e` (the browser check) and `npm run qa` (the QA checker) against `vite preview`,
`npm run unit` in Node: [TESTING.md](TESTING.md).

## The screen

Three columns and a status bar:

- **Left** (`Left.tsx`): the title, the calendar strip once the swarm is revealed, the nav
  grid (`content/nav.json`, laid out by `navSlots.ts`; a dot marks a tile new this run or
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
  Achievements: badges by category. Acts 2 and 3 (`Saga.tsx`, DRAFT; `docs/arc.md`):
  Timeline, Earth Lab, Meta-Controller, Vault, Dyson (the outcome, once won).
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
- **Bottom:** day and run, Boredom and Energy bars with their rates
  (capped as in Resources; "cap tomorrow" the day before a forced retirement); with Cheats
  on, the **autoplayer** toolbar (`ui/Autoplay.tsx`, below).
- **Takeover views** (`Takeover.tsx`, listed in `ui/App.tsx`): a large view over the middle
  and right columns, the left staying, under a slim strip with the day, key resources and
  pause; the game runs on behind it. Esc or a nav tile closes one. Users: the Cortex mock
  (below), the Timeline and Earth Tech mocks (`mockViews.tsx`; nav tiles, cheats only), the
  space battle mock (`BattleView.tsx`, from Cheats; pauses the game) and
  **Programs** (`Programs.tsx`):
  Text (`TextEditor.tsx`) and Blocks, the gutter (`Gutter.tsx`) and All instructions
  (`Instructions.tsx`).
- **Modals**, each holding the clock: the run summary (the ended run's last state behind
  it, saved with it); the story modal (`story.ts` `tellPages`, unit-checked) at a main-quest
  change, a side quest's or project's completion and each one-off event, the new task last
  (a new game: the first quest's; the autopilot: none; a load: a saved chain's unread pages;
  after a summary, once closed).

Rates are per day; dates read "Year 4, day 112" (`format.ts` `dateText`, the view's
`days_per_year`; durations stay in days); resource lists on cards follow the Resources
panel's order (`ui/resourceOrder.ts`); numbers past 10,000 use K/M/B/T. **"New" markers** are the UI's own, not
state: what is visible when a run starts (or the page loads) is the baseline; anything
revealed later in the run gets an accent edge (cards, rows) or dot (nav tiles) until
hovered or opened.

## Theme

Earthrise, light (the default) or dark, picked in Options or the debug menu,
remembered in `localStorage` `hh.theme` (`index.html` applies it before the first paint).
The two share markup, layout and art; only the color tokens atop `src/style.css` differ,
so switching moves nothing (e2e-checked). Chips (resources, axes, rivals) keep their true
colors in both; an ideology axis drawn as text uses its `axis-<id>` class, which has a
readable variant per theme. Fonts are bundled (`@fontsource`, named in `src/style.css`).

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
  catches up (stopping at a forced retirement); a closed page is paused. Keys: space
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
  (`#debug-info`); *Cortex mock in the left
  column* (a UI-only talent-tree mock, `src/ui/CortexMock.tsx`). **Cheats** (off by
  default, `hh.cheats`): **Set current quest** (docs/rulings/sim.md), the mock views,
  the space battle, the checkpoints, the **cheat building** (a *Cheat Fountain* card on
  Buildings; hh-core `cheat.rs`), the autoplayer's toolbar. Engine actions:
  replay stays exact; any cheat marks the save cheated (debug info only), the autopilot
  ACCELERATED too. Grant, set boredom, complete research, jump ahead and the autopilot
  ([simulator.md](../docs/simulator.md#accelerators)) have no controls (213): scripts use
  `window.hhDebug` (`src/debugHook.ts`, wrapped by `cdp.mjs`'s `driver`).
- **The autoplayer** (docs/rulings/sim.md; `hh_sim::live`, the wasm `Autoplayer`): one
  select per parameter `autoplayer_info` lists. `runTicks` stops at each of its looks and
  applies its actions through `applyNow` (the path `act` takes); a modal holding the clock
  holds it too, unless Click through presses on. **Off saves a named checkpoint** (the 10 newest in
  `hh.checkpoints`, under Cheats with Load and Delete): Load closes the career's log and
  reloads the page to it under a new log, header `human_from_tick`. It and the autopilot
  never play at once.

## Play logs

Every career is recorded as played, one JSON-lines file per career, so a human's play can
be replayed exactly and set against the sim players (`hh-sim playlog`, `hh-sim vs-human`,
[../docs/simulator.md](../docs/simulator.md)).

- **Where:** the dev server (and `vite preview`) takes the page's lines at `POST
  /__playlog` (`vite.config.ts`) and appends them to `<dir>/<career>.jsonl`: `dir` is
  `HH_PLAYLOG_DIR`, else `C:\Code\gdrive-sync\helium-hustle\playlogs\` when that folder's
  parent exists, else `out/playlogs/`. A browser under automation (`webdriver`) gets a
  `bot_` career, kept out of the synced folder. The page sends every 2 s, when
  hidden, and in a beacon when closed. With no server nothing is recorded (Options says
  so); a server that can't write answers 500 and the page keeps the lines and retries.
- **One file per career:** `<local start time>_<random tag>_seed-<seed>.jsonl`. A new game
  or a discarded save closes the old file with a `career_end` line and starts a new one.
- **Lines:** a header, then one line per happening, each with a unique `id` (a resent line
  is read once) and a `kind`; `src/playlog.ts`'s header has the format, `grep "log('"` the
  kinds. A `checkpoint` (the fingerprint) comes every 10 s of play, at retirements
  and on hiding or closing. **Pacing** (the human model): every
  line's `t` and `speed`; `speed` lines (a pause is speed 0), `hidden`/`visible`, `panel`;
  and on the player's `action` lines `gap_min` and `look_min`, real minutes since their
  last action and panel opened (147).

- **The play record** (Matt, 2026-11-27; `hh_sim::playrecord`, the wasm `Recorder`): lines
  written as the game plays, so a log stays readable after the rules change (nothing is
  recomputed later): `record_start`, a `snapshot` about every 10 run days (resources,
  buildings, ranks, boredom, credits earned), a `landmark` the first time each milestone,
  project completion and this-run rank 5 is met, an `event` per happening (147: the
  kinds are `Seen` in `playrecord.rs`), and a `run_end` (credits a day, `reason` forced or chosen, a `summary`).
  The store feeds the recorder every state it reaches: `runTicks` (`recorder.advance_run`),
  `act` and the autopilot (`step_recorded`). A recorder that throws is turned off, never
  the game. It is saved with the game; a save from before records starts one `resumed`.

`hh-sim playlog <file>` replays the logged actions on the header's config, seed and
scenario and checks the last fingerprint. An autopilot's actions
are logged as any others, its days closed by `jump_end` as a jump's. The autoplayer's
`action` lines carry `by: "autoplayer"` (no pacing fields), and `autoplay` lines mark it
on (player, ideology, spec) and off; `vs-human --skilled` reads the human from its last move.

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
- **Events' data path:** the view's `event_texts` → `store.ts` `listedEvents` (drops
  superseded ones), with `project_done`, → `eventLines` (one keyed line each) →
  `eventItems` (the keys, for unread counts) → `ui/Right.tsx`.
- **Debug actions** go through `act()`, which refuses every action while a popup, the run
  summary or the autopilot is up; a refused cheat sets the notice line (jump ahead too).
