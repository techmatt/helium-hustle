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
npm run game -- --port 5320 --strictPort     # conductor's Run game: the full wasm (~2 min); it and npm install skipped if unchanged (~1 s)
npm run wasm                                 # only rebuild web/src/wasm/, the check build (~10 s after an engine edit, <1 s unchanged)
npm run check                                # typecheck
npm run build                                # wasm + typecheck + static site in web/dist/ (`npx vite build` rebuilds no wasm: an old engine)
npm run preview                              # serve web/dist/
npm run deploy                               # build and publish to GitHub Pages (below; ~2 min warm)
```

- **Deploy** (407): `npm run deploy` (`scripts/deploy_pages.mjs`, options in its header)
  publishes to https://techmatt.github.io/helium-hustle/, only when run. It refuses
  uncommitted changes (`--force` stamps `+dirty`), builds with `HH_DEPLOY=1` (base
  `/helium-hustle/`, a `noindex` meta tag, no play log or files on disk), checks the site (no file over
  100 MB, the total against Pages' 1 GB, no absolute or localhost asset URLs), then
  force-pushes it as the one commit of the `gh-pages` branch, via a fresh repo in
  `out/pages/`. It builds into `out/pages-build/`, never `web/dist`. Saves are the browser's, per origin, as locally; `?dev` works there too.
  Every build's Menu > About shows its stamp: date, time and commit (`vite.config.ts`).

- **A fresh worktree fails `tsc`** (`npm run check`, so `npm test`) until `npm run wasm` has
  built `web/src/wasm/`.
- **On the LAN:** the dev server and preview listen on every interface (`host: true` in
  `vite.config.ts`) and print a Network URL, so another PC on the local network can play.
- **Under a launcher that kills by pid** (conductor's `start`): `npm`/`npx` leave the server
  as a grandchild a tree kill can miss: start `node node_modules/vite/bin/vite.js
  [preview] --port <p> --strictPort`, or kill by port (`netstat -ano`, `taskkill //F //PID`).
- **The wasm build:** `scripts/build-wasm.mjs` builds `crates/hh-wasm` into `web/src/wasm/`
  (git-ignored), skipped when its inputs' hash matches `web/src/wasm/.inputs` (inputs and
  options: the script's header). Two builds, the same game to the bit: the **check build**
  (the default; cargo's `fast` profile, no `wasm-opt`: 12 MB, a 15-40% slower engine), and the
  **full build** (`HH_WASM_PROFILE=release`; 7 MB), which `npm run game` and `npm run deploy`
  make and a check takes when it is there. Time the page's speed on a full build only. It
  reads a relative `CARGO_TARGET_DIR` from the repo root.
- **While the dev server runs**, editing `crates/hh-core`, `hh-sim` or `hh-wasm`, `content/`,
  `scenarios/`, `configs/sim/` or `configs/battle.json` rebuilds the wasm and reloads the
  page; a `configs/baseline.json` or `web/src` edit reloads it at once. One change, or one
  landing, is one reload, held until a running wasm build ends; a file rewritten unchanged is
  none, nor is an engine edit that leaves the wasm the same. After a failed rebuild the
  page keeps the last good engine and doesn't reload, for `web/src` either, until a build
  succeeds (`devReload.ts`).
- **Why did the page reload?** The dev server adds a line for each reload to `out/reloads.log`
  (git-ignored): the local time, and the file that changed, a lost connection, the page's own
  reload and why, or unknown. Two open tabs write a line each.

## Checks

`npm run e2e` (the browser check) and `npm run qa` (the QA checker) against `vite preview`,
`npm run unit` in Node: [TESTING.md](TESTING.md). An item's own check script:
[CHECK-SCRIPTS.md](CHECK-SCRIPTS.md).

## The screen

Three columns (left: nav, speed, resources, ideology, adversaries; middle: the active panel;
right: the main quest, programs, events), a status bar, takeover views, modals that hold the
clock, number and date formats and the "new" markers, each with its source file:
[SCREEN.md](SCREEN.md).

## Theme

Earthrise, light (the default) or dark, picked in the Menu's Settings,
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

- **Speed:** Pause, 1x to 10x, and 50x once Accelerated Scheduling is bought and 200x once
  Priority Scheduling is (a pick or save past the fastest open drops to it); at 1x a day a
  second. Each timer wake (100 ms) runs the ticks owed since the last, so a throttled tab
  catches up (stopping at a retirement, fall, wave or beat); a closed page is paused. Keys: space
  pauses or resumes, 1 to 5 pick 1x to 200x (the battle's Pause, 1x and 3x while a wave is on screen, 612); a card reached with Tab buys on Enter.
- **Actions** apply between ticks, stamped with the current tick; an illegal one shows the
  engine's reason in the notice line.
- **The splash screen, three slots, checkpoints** (632; [docs/ui/menu.md](../docs/ui/menu.md),
  [docs/ui/saves.md](../docs/ui/saves.md)): a visit opens on the splash screen, a refresh in the game. A script's page
  skips it (`launch`). `src/store.ts` `start` decides; `src/ui/Root.tsx` draws.
- **The game in play:** `localStorage` `hh.save` (slot 1; `hh.save.2`, `hh.save.3`), written at most once a second while
  ticking, on every action and speed change, and when the page is hidden or closed: the
  state, the record and the speed (one not open reloads as the fastest that is, a speed the game no longer has as 1x), tagged with the
  rules revision and config hash. One from another revision or config is tried as it is; one
  the engine can't read is set aside with a notice (290). Its action list (398,
  `src/gameActions.ts`) is in IndexedDB's `actions` store, in chunks of 1,000 under a key per
  game: `hh.save` keeps `actionsKey`, `actionsStored` (in the store for certain) and
  `actionsTail` (the rest, so a page close loses nothing); with no IndexedDB, `actions`
  inline as before. A paged save on a visit whose IndexedDB does not open is left as it is
  (the page writes nothing and says to reload); a set-aside save's chunks are never swept.
  A script reading the action list reads it from both.
- **The Menu's checkpoints** (`src/savedb.ts`, `src/saves.ts`): in IndexedDB, a state each; every load reloads the page
  to the loaded game, paused, after autosaving the game in play. The Programs and Talents libraries are the player's,
  laid over every game as it loads. Files: the libraries, one save, everything. In the
  view, a run's first day is `day === 0`; `saga.timeline` is null through Act 1, and every
  timeline's `day` starts at `act2_year`'s first calendar day.
- **Storage keys:** every localStorage key is declared in `src/storageKeys.ts`, with the
  list of those that are no setting (`NOT_SETTINGS`: a backup's settings are every other
  `hh*` key), and the three sessionStorage keys (`hh.opening`, 632; `hh.tab_slot`, 638; `hh.leaving`, 465). index.html and the browser scripts name theirs as plain strings.
- **One tab at a time:** a page claims the save when it loads; a tab already playing it
  sees the change (`storage` event), stops and says to reload.
- **The Menu's Settings tab** (372, Matt: only what he asked for or needs for play): the
  theme, Skip splash screen (632), Hide popups for events you've seen, Break on load failure (416), Speed after retirement
  (435: docs/ui/menu.md), the saves set aside (when there are
  any, 401), Wipe everything; then **Cheats** (on
  by default for now, 289; `hh.cheats` '0' switches them off): with it on, the Saves tab's
  **New game from…** starts (Act 2 start, Mid-Act 2 (Timeline 4), Act 3 start: docs/checkpoints.md), **Set current quest** (docs/rulings/sim-debug.md), Play scene and the autoplayer's Player and Ideology, plus the Earth Tech and
  Ideologies views' reveal of what's hidden (display only).
- **Developer section** (behind the developer switch: `?dev` in the URL, `src/dev.ts`; the
  browser scripts' `pageUrl` adds it): a scenario (`scenarios/`) or a new game from a seed (a slot's new game takes `?seed=N` from the address);
  *Check replay* replays the record in wasm and compares fingerprints; the debug info line
  (`#debug-info`); the play log's line; and with Cheats on the debug
  timeline (+40 warships, To the arrival), Insight grants, the autoplayer's saved checkpoints
  and the developer-only New game from… start (Telescope run). The **cheat building** (hh-core
  `cheat.rs`) has no card since 337: scripts take it through `window.hhDebug.cheat`. Cheats are engine actions:
  replay stays exact; any cheat marks the save cheated (debug info only), the autopilot
  ACCELERATED too. Grant, set boredom, complete research, jump ahead and the autopilot
  ([simulator-measuring.md](../docs/simulator-measuring.md#accelerators)) have no controls (213): scripts use
  `window.hhDebug` (`src/debugHook.ts`, wrapped by `cdp.mjs`'s `driver`; its
  `clickTalent` buys and removes a Cortex talent). Planner mode (432) is `#cortex-planner`; a
  planned node's number is its `.cx-plan-num` badge's `data-plan-number`. An Axiom mark that
  glows (434) has `data-lit="1"`, a capstone `data-axiom-glow="1"`.
- **The autoplayer** (docs/rulings/sim-debug.md; `hh_sim::live`, wasm `Autoplayer`): Settings'
  Cheats has a select per `autoplayer_info` parameter. `runTicks` stops at its
  looks, applying its actions by `applyNow` (`act`'s path); a modal holding the clock holds
  it too, unless Click through. **Off keeps a save** behind `?dev` only (the 10 newest in
  `hh.checkpoints`, in the Developer section with Load and Delete): Load closes the career's log and
  reloads the page to it under a new log, header `human_from_tick`. It and the autopilot
  never play at once.

## Play logs

Every career recorded as played, where the logs land and what reads them: [PLAYLOGS.md](PLAYLOGS.md).

## Source

`src/store.ts` holds the game in play (actions, ticking, saves, "new" markers, the run
summary; its header indexes its sections), `src/autoplay.ts` the autopilot and the live
autoplayer, `src/slots.ts` the save slots and what a page opens on, `src/breaks.ts` the pause at a
program's line (each handed the store's internals by its `init...`), `src/story.ts` what the story modal tells
(pure), `src/libraryFolder.ts` the saved programs' and talents' files on disk (621: sends to `/__libraries`, `libraryFolder.ts`), `src/playlog.ts` the play log's client half (the queue, sends to `/__playlog`,
career ids), `src/ui/` the panels; each file's header says the rest. The config is
`configs/baseline.json`, imported at build time. The page redraws when the store emits: a component calls `useStore()`,
which subscribes in an effect and compares `store.version`, so a change made before that effect ran still draws.

- **A new popup kind:** a `StoryPage` builder in `story.ts` (as `eventPages`,
  `projectPages`), its loop in `tellPages`, and, to list it under Events, a line kind in
  `events.ts` `eventLines`. The flow: `tell` queues `tellPages`' pages, `openStory` shows
  them, `ui/StoryModal.tsx` renders them. Quest text comes in two view types,
  `StoryView` (`v.story`, completed and chain quests) and `SideQuestView`
  (`v.side_quests`, open ones): a text change reaches both.
- **A system card's picture** (603, `ui/CardPicture.tsx`): drawn from the event's `shows`
  (docs/rules/events-display.md, *Cards*) with the game's own classes and pieces, `inert`. A new
  adversary's needs no code; a page of another kind adds its piece to `pagePiece` (635: `ShipsPiece`, `CarriesPiece`). The blur and the fade are
  `.cardpic`'s two variables in `style.css`. Checks:
  `experiments/results/603_system_cards_show_where/check.mjs`, and 635's beside it for the Ships and Retirement cards.
- **Events' data path:** the view's `event_texts` (every one fired this
  run), with `project_done`, → `events.ts` `eventLines` (one keyed line each) →
  `eventItems` (the keys, for unread counts) → `ui/Right.tsx`.
- **Debug actions** go through `act()`, which refuses every action while a popup, the run
  summary or the autopilot is up; a refused cheat sets the notice line (jump ahead too).
