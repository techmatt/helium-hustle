# The QA checker

Split from [TESTING.md](TESTING.md) (the e2e browser check and the unit checks).

`npm run qa` (`scripts/qa.mjs`) plays the game as a player would, over seeds, widths and
both themes, and audits the screen at each meaningful moment (a panel, a story text, a new
quest, a launch, the summary, a reload). Hunts' findings: `docs/qa-findings.md`. **Its
checks and `HH_*` settings are the script's header**; the in-page checks themselves (overflow,
overlap, hidden, text, contrast, assets) are `scripts/audit.mjs`'s `AUDIT`, which
an item's own browser script imports too (`evaluate(AUDIT)` returns `[{ kind, what }]`; 252's
`drive.mjs`, `odd.mjs`, `paths.mjs`). A pass is one seed's career, in a
fresh headless browser, played at one width; every moment is also audited and shot at the
other widths, in the theme on screen (a resize, then back: findings there say `at <width>`).
The played width and the theme cycle over seeds: 11 at 1280 light, 12 at 1920 light, 13 at
1920 dark, so the mouse and key probes meet both widths and each width meets both themes.
Per pass:

- **Run 1, Act 1's one run (288):** a first visit, a new game on the seed (its story modal
  probed under real keys and mouse), run 1 at 3x then 10x played from the right column's
  program with every panel, to Friends in High Places (`qa_voice`), where Programming is
  bought with Buy Science (else the debug autopilot's quest step, `window.hhDebug`, plays on
  to it and a grant buys it); then the Programs view and the right column's program edited.
  A Retirement tile or a run summary in Act 1 is a finding.
- **Act 1's end:** the autopilot's quest steps finish the Telescope, which retires the run at
  once into Act 2 (2120, run 2, no run summary); then a Retire in Act 2's first run, the
  summary (keys and a reload under it), the next run.
- **That run** at 10x, a reload, the replay check, the play log replayed by `hh-sim playlog` (a
  release build, or `HH_SIM`: a fresh worktree has none, so build it first; rebuild it after
  a content edit), and on the first pass only a second tab and site data blocked.
- **The live autoplayer** (165, ~20 s): cheats on, every toolbar option taken, On at 10x, a
  60-day jump with it on, Off's checkpoint listed and loaded (the page reloads to its day).
- **The saved debug checkpoints** (204, first pass only, ~25 s): each one in
  `public/checkpoints/index.json` loaded (Set current quest, New game from…) lands on its row's
  quest, run and day, paused, under no earlier popup or scene; Set current quest to the
  chain's last quest refuses a speed and Autoplay On while its scout plays, and Stop ends it.
- **Act 2** (227, every pass, ~2 min): from 2.1's checkpoint (2120; 234),
  the calendar jumped (boredom held at 0, one hand retirement) through First Contact, the
  arrival's battle and the fall to timeline 2 in 2100: every panel and takeover audited at
  the start, after First Contact and in timeline 2; each scene, story page, run summary, the
  battle and the timeline summary shot; Earth Tech's funnel stepped up and back; the alert
  level a share 0-100% with the first scout and 0% in 2100 (325's start; 329); the Cortex in timeline 2; the ended wave's
  battle summary (280: its odds' form, a cause and what to build exactly on a loss).
  `HH_ACT2=only` plays this phase alone (each pass a fresh page, in its theme), ~1:45 a pass.
  What it doesn't reach (no play, only jumps): Earth Tech past its first rows, keels and
  launches, a won wave, picks and capstones. The scripts in
  `experiments/results/280_bug_hunt/` (252's, their route into Act 2 the driver's `toAct2`)
  drive those: `drive.mjs` (the live autoplayer at 200x through three timelines, ~12 min),
  `odd.mjs` (reloads mid-fight and mid-fall, the summary in the fight's takeover, ~1 min),
  `paths.mjs` (Earth Tech maxed by a grant, ~1 min a width), `battle.mjs` (a lost wave and a
  near-even one, the summary read, a reload, ~2 min), `round2.mjs` (Sandbox, over-cap cards,
  every Cortex tip, ~1 min). Each takes `HH_WIDTH`; `battle.mjs`, `paths.mjs` and
  `round2.mjs` `HH_THEME` too. 252's own copies no longer reach Act 2. 292's
  `experiments/results/292_bug_hunt/hunt.mjs` (`HH_WIDTH`, `HH_THEME`, `HH_ONLY` steps A-E,
  ~2 min) drives what 288-290 added: Act 1's end from the Telescope's checkpoint and the
  Timeline view's run 2, Earth Tech's popup on a row reached by cheat, the Cortex (talents, a
  saved setup, respec, load, a retirement, a reload, every tip), Ideologies and Achievements
  with cheats on and off, and the new program readings in Text mode. 322's
  `experiments/results/322_bug_hunt/hunt.mjs` (same settings, steps A-E, ~4 min) drives
  299-321: ATLAS from his notice through a retirement, `while` programs (Text, Blocks and
  back), the arrival battle's frame times through a resize and a reload, Act 2's panels after
  60 days, the Achievements grid in both acts; it logs page errors and the heap a step.
- **306-328** (322, 329; opt-in: `HH_NEW=1` after the Act 2 phase, `HH_NEW=only` alone, a fresh
  page a pass, ~2.5 min), each from 2.1's checkpoint with cheats on, each sub-step timed out
  into a finding: ATLAS met by land bought (his slides, his Adversaries card Active once
  noticed, ~360 days in 30-day jumps, then his next actions by the card's countdown: no
  zero-sized Recent Activity line, an action's line and the card agreeing on its size and days on
  its day; reads in `<pass>/new-atlas.json`); two `while` programs in Text mode (no red line,
  unchanged through Blocks and back); the arrival battle with 30 warships (frame gaps over
  ~5 s past its first 500 ms, whose worst is tagged known; a resize to the other width and
  back; its end at 4x); variables (329: ".5" and "1e3" added in the panel, a program with
  the panel's names in Text with no red line, unchanged through Blocks
  and back, the first switch to Blocks over 250 ms a *frame* finding); the fall (329: the
  status bar's year the arrival's, the summary's wave line never "0 waves"); 341: program
  rows (*rows*: each Blocks and right-column row's height sampled as build lines flip "have
  N" / "needs …", any change an *overflow* finding), the battle's follow camera (over 2% of
  the craft off the canvas, read from `hhDebug.flock()`, a *hidden* finding), a fall's line
  beside Skip ("the base waits"), and Skip's one-step frame read apart, tagged known.
  `HH_URL=… HH_NEW=only HH_SEEDS=11 HH_WIDTHS=1280 npm run qa`. Two one-off scripts beside
  it, kept in `experiments/results/329_bug_hunt/`: `hunt.mjs` (the fall, the Alert card,
  variables, 322's deferred rows, shots per width and theme) and `frames.mjs` (a slow frame's
  long-animation-frame breakdown; `HH_ONLY=G` times each glyph's first draw). 341's
  `experiments/results/341_bug_hunt/hunt.mjs` (`HH_WIDTH`, `HH_THEME`, `HH_ONLY` A-D, ~2.5
  min) drives 330-340: a fall's wave as flocks (the camera's framing, frames, a resize and a
  reload mid-wave, Skip mashed), timeline 2's waves 1 and 2 won and the hull carried between
  them, Programs' rows through their statuses in both lists and the instruction filter, and
  the project cards with the Ships group. 381's `experiments/results/381_bug_hunt/hunt.mjs`
  (same settings, `HH_ONLY` A-G, ~2 min a width) drives 342-378: the Cortex draft (ranks
  taken and taken back while paused, a reload, Resume, a retirement and a jump with one
  open; reads `hhDebug.view()`), the career-wide pickers (Act 2's run 2: grayed options in
  the Build card, Blocks and Text, a grayed line run), Restart (Text and Blocks, dirty,
  mashed, an empty program), every tile audited, Space's overlay (the countdown clear of the
  alert bar), and the page without `?dev` (the Menu, New game from…, Autoplay Off, Space pausing
  a Cortex edit into a draft), and Text Apply against the Variables panel. 399's
  `experiments/results/399_bug_hunt/hunt.mjs` (same settings, `HH_ONLY` A-G, ~3 min) drives
  the Menu and storage (381-398): the three tabs with many saves (long names, a row's "…"
  menu, the delete and wipe confirmations, audited), odd input on loads (a double-clicked
  Load, Load then Restart, a save made at 10x, Enter and keys in the name box), reloads at
  10x and a second tab against the action count and fingerprint, a `hh.save` whose stored
  actions are gone, Wipe everything against what IndexedDB and localStorage still hold, the
  Library's Load and Save against a Text draft, the three files' imports twice over (A-E);
  Text mode's colors and gutter against the text scrolled four ways, Tab, Shift+Tab and Ctrl+Z
  over selected lines, a keystroke's draw time, every pad form, Blocks and back (F); two tabs
  opened at once on a playing game (G). 425's
  `experiments/results/425_bug_hunt/hunt.mjs` (same settings, `HH_ONLY` A-F, ~4 min) drives
  401-424 from Act 2's timeline-4 checkpoint: line results (each kind's grip and hover
  against the view, an edit, no processors, Restart, a reload), breaks (at 10x, under the
  Menu, alone, in a `while`, two tabs, a jump, a Text draft, a failed load once per line,
  the notice gone on resume), the tab row with long names, Ctrl+S in the Save-as box and a
  count box, every All instructions hover card inside the window, Ideologies' tally against
  the scores, every panel's header row, and odd input (− / + and Space mashed, a resize
  under a card, a break beside a retirement). 446's
  `experiments/results/446_bug_hunt/hunt.mjs` (same settings, `HH_ONLY` A-H, ~4 min) drives
  426-445 against each other: a save from before 444, loaded and restarted (A; the engine refuses it since 464); Clear and its
  undo against the Library, loads, a reload and a retirement (B); held back and failed loads
  in `else if` and at 200x (C); several processors (D); Earth Tech's figures against the
  tracks' day and gap (E); the planner, Ideologies' breakdown, Uptime (F); every panel at both
  widths (G); keys after a checkbox or a list, a half-typed count, `set speed` (H). 458's
  `experiments/results/458_bug_hunt/hunt.mjs` (same settings, `HH_ONLY` A-G, ~2.5 min) drives
  447-456: the Cortex's two-way lines, drafts and old setups (A); the three researches, Cheats
  off (B); `until done` on two tabs, edited and loaded over (C); Earth Tech's grants (D);
  Boomtown (E); every panel and its cut names (F); edits under the pointer in Text, a respec
  while paused (G). 478's
  `experiments/results/478_bug_hunt/hunt.mjs` (same settings, `HH_ONLY` A-D, ~3 min) drives
  461-477: ATLAS's card, price, effects and retirement, and every panel naming them (A); Pause on
  a scene, two at once, a summary, a fall, a reload (B); "New game from…" with a startup program
  (C); every new program line in Text and Blocks, its pickers changed (D). 493's
  `experiments/results/493_bug_hunt/hunt.mjs` (`HH_ONLY` A-G, ~2.5 min) drives 480-492: typed
  variables and blank lines (A), programs changing each other (B), Act 1's market (C), the shown
  numbers against what they give (D), Earth Tech's hovers (E), random typing (F), "code…" (G). Four fuzz tests run without a browser: `tests/program_fuzz.rs` (random
  programs edited as they run), `until_done_fuzz.rs` (blocks against a second reading of the
  rule), `cortex_fuzz.rs` (random talent play keeps a legal tree) and `npm run unit`'s block edits.
- **At run 1's end and in every debug scenario** (each played, its panels audited): every
  breakdown opened; scenario-specific probes (`late_unlocks`: a pad's good switched, Recent
  Activity's unread count, an Events popup; `everything`: the takeovers, a program in every
  text-grammar form, project funding steps under a held +; `speculator_crowd`: one good a
  pad, 10-day jumps to the next speculator wave, its line, the card against the tracker and
  Launch Pads' Markets, ~15 s). A career short of Friends in High Places is played
  on by the autopilot's quest step; after the scenarios its *end* (`window.hhDebug`) plays
  on until 2.4 Earth's Armada (~30 s; the autopilot's fleets don't reach its strength, so it
  is stopped there: `ended: "wall"`) and every later-act panel is audited. The late panels again in the other theme; every
  building's card (`?all-cards`) in both. Cards with placeholder art are not findings.

Exit 1 on any finding, but known won't-fix slow frames (`docs/qa-wont-fix.md`) print tagged
`[known: won't fix]`. A pass that never reaches the ending is an `ending` finding (NEVER
REACHED THE ENDING; `report.json` keeps `ended` per pass), and `scripts/warning_checks.py`
warns (kind `qa`) while the tree's last report has one.

```sh
npm run build && npx vite preview --port 0          # a static build: dev-server reloads break a pass
HH_URL=http://localhost:<port>/ npm run qa           # required, as for e2e; ~6.5-10 min a pass, ~20-30 min in all (run 1 at 10x)
HH_SEEDS=11 HH_WIDTHS=1280 npm run qa                # one pass at one width: ~6 min
HH_LONG=12 HH_AUTOPLAY=skilled HH_WIDTHS=1280 npm run qa   # the autoplayer's long run: heap, frames, checkpoint storage
```

Progress lines carry the pass's elapsed time (m:ss) at each quest and phase; its summary
line, the time spent in captures (at the played width and at the others). Where a pass's
time goes (291, one width, on a loaded box: 8:14 in all): run 1 to Act 1's end ~3:55,
Act 2's retirement, run 3, the late panels and Act 2 ~2:15, the debug scenarios ~1:30,
*Everything* ~0:20, every card ~0:15; inside those, captures took 63 s at the one width.
Switch the theme with the page's `setTheme` (`theme.ts`): setting `<html>`'s `data-theme`
alone recolors the page but leaves the saved choice and the Settings toggle behind.

Output (`HH_QA_OUT`, default `out/qa`, wiped): a PNG per moment in
`<out>/<seed>-<width>-<theme>/`, contact sheets per seed and width (100 shots each), and `report.json`
(a pass's other widths under `also`, its `seconds`).
