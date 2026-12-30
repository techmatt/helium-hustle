# The QA checker

Split from [TESTING.md](TESTING.md) (the e2e browser check and the unit checks). The bug hunts'
own scripts, one row each: [QA-HUNTS.md](QA-HUNTS.md).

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
  release build, else the test lanes' `target/debug` one, or `HH_SIM`; rebuild it after a
  content edit), and on the first pass only a second tab and site data blocked.
- **The live autoplayer** (165, ~20 s): cheats on, every toolbar option taken, On at 10x, a
  60-day jump with it on, Off's checkpoint listed and loaded (the page reloads to its day).
- **The saved debug checkpoints** (204, first pass only, ~25 s): each one in
  `public/checkpoints/index.json` loaded (Set current quest, New game from…) lands on its row's
  quest, run and day, paused, under no earlier popup or scene; Set current quest to the
  chain's last quest refuses a speed and Autoplay On while its scout plays, and Stop ends it.
- **Act 2** (227, every pass, ~2 min): from The Lunar Frontier's checkpoint (2120; 234),
  the calendar jumped (boredom held at 0, one hand retirement) through First Contact, the
  arrival's battle and the fall to timeline 2 in 2100: every panel and takeover audited at
  the start, after First Contact and in timeline 2; each scene, story page, run summary, the
  battle and the timeline summary shot; Earth Tech's funnel stepped up and back; the alert
  level a share 0-100% with the first scout and 0% in 2100 (325's start; 329); the Cortex in timeline 2; the ended wave's
  battle summary (280, 528: how the wave looked in its form, each column adding up to its total, a reason and what would help
  exactly on a loss).
  `HH_ACT2=only` plays this phase alone (each pass a fresh page, in its theme), ~1:45 a pass.
  What it doesn't reach (no play, only jumps): Earth Tech past its first rows, keels and
  launches, a won wave, picks and capstones: the hunts' scripts drive those
  ([QA-HUNTS.md](QA-HUNTS.md)).
- **306-328** (322, 329; opt-in: `HH_NEW=1` after the Act 2 phase, `HH_NEW=only` alone, a fresh
  page a pass, ~2.5 min), each from The Lunar Frontier's checkpoint with cheats on, each sub-step timed out
  into a finding: ATLAS met by land bought (his slides, his Adversaries card Active once
  noticed, ~360 days in 30-day jumps, then his next actions by the card's countdown: no
  zero-sized Recent Activity line, an action's line and the card agreeing on its size and days on
  its day; reads in `<pass>/new-atlas.json`); two `while` programs in Text mode (no red line,
  unchanged through Blocks and back); the arrival battle with 30 warships (frame gaps over
  ~5 s past its first 500 ms, whose worst is tagged known; a resize to the other width and
  back; its end by Skip); variables (329: ".5" and "1e3" added in the panel, a program with
  the panel's names in Text with no red line, unchanged through Blocks
  and back, the first switch to Blocks over 250 ms a *frame* finding); the fall (329: the
  status bar's year the arrival's, the summary's wave line never "0 waves"); 341: program
  rows (*rows*: each Blocks and right-column row's height sampled as build lines flip "have
  N" / "needs …", any change an *overflow* finding), the battle's follow camera (over 2% of
  the craft off the canvas, read from `hhDebug.flock()`, a *hidden* finding), a fall's line
  beside Skip ("the base waits"), and Skip's one-step frame read apart, tagged known.
  `HH_URL=… HH_NEW=only HH_SEEDS=11 HH_WIDTHS=1280 npm run qa`.
- **At run 1's end and in every debug scenario** (each played, its panels audited): every
  breakdown opened; scenario-specific probes (`late_unlocks`: a pad's good switched, Recent
  Activity's unread count, an Events popup; `everything`: the takeovers, a program of
  common text-grammar forms, project funding steps under a held +; `speculator_crowd`: one good a
  pad, 10-day jumps to the next speculator wave, its line, the card against the tracker and
  Launch Pads' Markets, ~15 s). A career short of Friends in High Places is played
  on by the autopilot's quest step; after the scenarios its *end* (`window.hhDebug`) plays
  on until Earth's Armada (~30 s; the autopilot's fleets don't reach its strength, so it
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
