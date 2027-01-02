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
reload): a UI change a helper reads is fixed there once. **Cheats are on by default** (289) and own no
research (563): a check of program lines or of 50x and 200x calls the driver's `ownKept()`, or starts
from an Act 2 checkpoint, which owns them.

**A summary's Continue plays on at 1x in every lane** (435): `launch()` stores Settings'
"Speed after retirement" as 1x where a script stores none (the page's default is Pause,
which leaves the new run paused); `launch({ afterRetirement: null })` keeps the default.

**When to run them** (light testing per item, CLAUDE.md): a `web/` change runs `npm test`,
the web fast lane (`scripts/test.mjs`: tsc and `npm run unit`'s checks side by side, ~3 s). e2e (~2.5-3.5 min)
runs after a rules change to how programs run or light (the only check that reads the page's
program rows: four of its checks were stale after 430) or to what Act 1's first run is played by
(it plays that opening; docs/rules-changes.md), else it and qa (three passes, ~20-30 min)
run only in a bug hunt or when the prompt asks; an item that changes a helper
they read still fixes it, unrun. One browser at a time on this machine: several exhaust
its memory. No cargo job beside e2e: section 10's checks of a line's dots and bar fail on a page that stalls (553).

**The engine in Node, no browser** (after `npm run wasm`): `scripts/engine.mjs` starts a saved start or a
scenario, acts, plays days, edits the state, writes programs and reads the view; `eve` sets up an arrival. Its header
lists the calls, and `HH_WASM=<folder>` keeps a script on a copy of `src/wasm` while the page's is rebuilt.

## Browser check

`npm run e2e` (`scripts/e2e.mjs`) drives headless Edge or Chrome over the DevTools
protocol (no packages; the harness, shared with qa, is `scripts/cdp.mjs`) against a
served page: `HH_URL`, required (it exits naming `vite preview` when unset; after a rules change
build once `cargo test-all` has rewritten the checkpoints: `dist/` holds its own copies),
`HH_BROWSER` for a browser off the usual paths, `HH_SHOTS=<dir>` to save PNGs (in the
item's `out/<item>/`: CLAUDE.md, *Files and wording*).
About 3 min (187 s in 547, a quiet box; each section prints its time): section 1 ~1:08
(Act 1's opening at 10x, its fastest, through Double Duty, then the Telescope's checkpoint and the
autopilot into Act 2), 3, 6 and 12 ~20 s each, 10 ~14 s, the rest ~1-12 s each. Game time at the
page's speeds is most of it: what is left to cut is in 383's write-up.
**`npm run e2e:parts` runs them all in about 80 s** (669): three browsers at once on the one served page, each
with its own sections (`scripts/e2e-parts.mjs`). A new section goes in one of its parts.
`HH_ONLY=<n>[,<n>...]` runs only those sections (what a skipped one leaves behind is set up
directly): a changed check's own section first. **What each section checks is `scripts/e2e.mjs`'s header**; in short, run in the
order 1, 2, 3, 6 to 12, 5, 4. Quests are named by id in content's order, never by number.
Act 1 is one run (288): where a section needs a new run from an Act 1 scenario, the driver's `endRun()`
completes the main quest by cheat through the Telescope, whose completion retires the run
into Act 2 (as the driver's `toAct2` does from an Act 1 checkpoint).

1. A fresh game through the normal UI only, the opening through Double Duty (a second program
   set up from the right column), no Retirement and no boredom cap; then from the Telescope's checkpoint into Act 2 (2120, run 2, no run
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

- **A line's outcomes** are read over days with `overDays(read, days, until)`: a program lights
  one costed line a day (430), and a redraw can cover two days, so a check never counts redraws.
- **Under load it flakes:** section 6's "guarded line built" outcome check fails beside a cargo
  build (once even with nothing beside it, then passing on a rerun). Section 1's double-click-on-Continue check has flaked once too.

Writing an item's own browser script (routes into Act 2, checkpoints, programs, saves, downloads):
[CHECK-SCRIPTS.md](CHECK-SCRIPTS.md).

`npm run unit` (Node, no page) runs `scripts/unit.mjs`, every part in `scripts/unit/` (a topic each; one runs alone too) over the client's
pure helpers (what each group holds: `grep -n '^// ' web/scripts/unit/*.mjs`; that each picture and content row's
art has its file is hh-core's `tests/art.rs`); then `scripts/contrast.mjs`
the text-on-background pairs in its hand-kept `PAIRS` list, in both themes, at
4.5:1 (7:1 for `pos-text`, the Resources rates' green): a new token needs its pairs there;
then `scripts/css.mjs`: no two top-level rules for one lone selector set the same property
(124's second global `.card-body` restyled every card; a selector list or `@media` passes);
then `scripts/testids.mjs`: every `data-testid` that qa.mjs, qa-long.mjs, e2e.mjs, cdp.mjs and audit.mjs query is
in `web/src` (literal or template; 250's `space-concern` went stale unseen); then `scripts/names.mjs`:
no unused or undefined name in `web/scripts/*.mjs` or `scripts/unit/`, which `tsc`'s own run leaves out.

## QA checker

`npm run qa` (`scripts/qa.mjs`), what it audits, its options and output: [QA.md](QA.md).
