# QA findings

What bug hunts found in the playable game, and what became of each: **fixed** (with the
check that now guards it, where one could), **deferred** to Matt with a recommendation, or
**won't fix** with the reason. Read this before a hunt and never re-report an item on it.
The checker that finds most of these is `web/scripts/qa.mjs` ([web/QA.md](../web/QA.md)).

## Fixed

Rows 1-495 (bug hunts 007 to 493) are fixed, summarized here by kind so a hunt doesn't
re-report them; the full rows are in git history (`git log -p -- docs/qa-findings.md`: each
prune's commit holds the rows it folded). A new fixed row continues the table below, and a
later prune folds it here.

- **Numbers and text** (#3, 13, 20, 32, 44, 45, 47, 53, 54, 64, 70): `num()` rounding and
  separators; signed ideology scores and next-rank targets; one floored `ranPercent`; "had"
  never equal to "need" when short; full pads, cargo and bars never read full early; "1 day";
  decimals under 10; capped and spare-power wording.
- **Content and rules prose** (#1, 17, 21, 22, 58, 59, 66, 67, 71, 74): `{rate}` filled by the view;
  every completed main quest is told, in order;
  content texts and rules pages rewritten to what the game does (no play change); Open Horizons says "in
  one run"; 1-based program numbers in errors.
- **Layout and overflow** (#16, 19, 24, 27, 28, 30, 33, 34, 38, 39, 57, 73, 75): tooltips on cut
  names; one value column; the left column fits at 1280 (horizon shrinks, a two-column icon-and-name
  nav, 109); the right column keeps the scrollbar's room and is 30 px wider; bundled 600 bold; dots on nav tile corners.
- **Input and clock** (#2, 4, 5, 8, 26, 31, 37, 61, 63): a confirm belongs to its run; key
  repeat and modifiers ignored; `setSpeed` settles first; a jump's compute time is forgotten;
  cards don't take focus, ignore clicks 0.5 s after Continue or OK, and are the research button;
  no action behind the run summary; a canceled drag clears.
- **Saves, tabs and the play log** (#6, 7, 9, 10, 11, 18, 23, 25, 36, 60, 62): a second tab
  stands down; failed and blocked saves say so, repeatedly; play log headers, retries, beacons,
  `session_start`, jumps and its folder.
- **Stats, breakdowns, markers** (#12, 14, 15, 29, 35, 41, 42, 43, 46, 51, 52, 55, 56, 65, 72):
  "Recent dumps"; the view's `at_limit` and `retires_next`; no frame without a processor; qa
  audits Projects, Ideologies and scenarios; breakdown rows and cell colors; partial-run notes;
  markers that go when their item hides; live overclocks only.
- **Upkeep and building state** (#40, 48, 49, 50, 68, 69, 77): effects from paid copies, a short
  day's processors; "Boredom cap"; 1-based pad errors; Short of inputs only below a full run.
- **Rows 78-125:** notices over takeovers; Projects' Max then −; verbs with nothing to name;
  rank progress; faked bold (h4, act bands, Plex Mono 600, Rajdhani 400, Plex 700); speed
  buttons, nav tiles and scrollbar room at 1280 and 1920; Esc and Enter under a story modal
  (one page a click, the button focused); clicks 0.5 s after a modal; a modal on its quest's
  day at any speed; Programs number boxes and same-number edits; contrast of toggles, stars
  and scope icons; a held project −/+ from 0; Jump ahead under a popup; `{rate}`, `{days}`
  and 20-day means; qa's and e2e's false findings.
- **Rows 126-170:** the status bar's date slot and the summary's date; popup keys per
  timeline (`runTag`); Sell, Dome, Grant, Arbitrage and Cloud Compute wording; signed ideology
  figures; a Dome's between-days rank; hh-sim `vs-human`/`axes`/`search`/`playlog` edges;
  `prose.py`'s BOM; double-clicks on a sell-out and the summary's Continue; library save
  names; card values; "<0.1" figures; tracker contrast; jumps with the autoplayer on;
  checkpoint Loads; the victory Ending; debug speed clamps; Recent Activity's raw ids.
- **Rows 171-179 (204):** debug tools past Act 1; hh-sim edges.
- **Rows 180-198 (227):** Act 2's gap events in the new run's feed; Continues ignore a click
  0.5 s after the screen moved; Earth Tech's popup under modals; Cortex hints and Next step;
  a scene replay ends where it began; Earth Tech weights, cuts at 1280, card contrast; "0.0
  years" (`span`); qa plays Act 2; a forced retirement into the fall keeps its summary;
  timeline records counted from the reveal; Bulk Orders not earned; eve rates; jumps stop at
  a big beat; the status bar's calendar date; Everything stops after a stall.
- **Rows 199-211 (252):** an `unfinished` wave's replay; the fall drawn over the fallen
  timeline's last day; Earth Tech at 1280 (labels, faked bold, capstone contrast); pads'
  pay with Fringe Dividends; intel's daily change from the engine; a dead Resume mid-wave;
  key-beat banners per timeline; the retire preview after Esc; Total Mobilization wording.
- **Rows 212-224 (280):** faked bold in the battle summary, SANDBOX tag and Cortex tips; a dead
  Pause/Resume beside a fall's fight; the summary's light-theme colors in the fight's takeover;
  the alert level's units, "Full shipyard output", one decimal; the retire hover and SANDBOX tag
  at 1280; Cortex tip contrast; "Wave strength".
- **Rows 225-244 (292, 297):** the Cortex plan's "next"; demand as a percent; Earth Tech's
  popup and Timeline pins after 289's trims; Act 2's first run "Act 1–now" and its speed; run-length
  entries a day late; the strip's date and rate; achievements three a row; Earth Tech labels; a
  clicked Cortex node taking Space; paid credits counted; Act 1's end behind its pages.
- **Rows 245-263 (322):** achievements' by-day windows and Full Roster's carried ships;
  ATLAS's empty actions, fracking days, card rows and "Active" badge; fracked copies shown
  running; `while` line outcomes, ↻ after an edit and tab indents; the battle's strength
  recipe, frozen trails, regrouping and waves after a fall; shown ratios rounded down;
  boredom one format; thresholds never reached by rounding; run-keyed Timeline retire and
  Cortex notes; a help card over a breakdown; text
  against play (help, lock reasons, refusals, singulars).
- **Rows 264-290 (329):** ATLAS's numbers on a new run's first day; first-draw glyph
  searches (one warm-up); entries settled as a timeline ends; "won 0 arrival waves"; the
  Alert card's parts; the swarm's strength scale in Space and the summary; the Arrival
  card's year; a 33rd variable, ".5"/"1e3" and misplaced names; qa's alert check; Broad
  Front's verb; timeline 1's launches before the first scout; Conscience Vote's carried
  projects; "(was ×0.33)"; wave steps' percent; "the alert level".
- **Rows 291-313 (341, 381):** the follow camera keeping every craft in frame; "the base
  waits" under a held clock; a beaten wave's summary read from the view as the wave came, and
  closing with its run; "Regrouping" only once a wave has come, its "s" unbroken; program rows
  keeping their height; "An Ark"; no tone on a sentence mixing a gain and a cost; the Strength
  card's combined strengths, at the hull now, against the next wave; Act 2's objective and
  Broadcast Tower's card wording; drafts while paused (no "Queued" note, the setup's notice);
  Ideologies' milestone labels and Space's alert bar at 1280; Text's Apply keeping the typed
  text; a building bought while paused, then Retire, joining `Career.unlocked`; qa's own.
- **Rows 314-320 (381, fixed in 398):** the arrival's Continue from the start; a cut nav
  name's title; Earth Tech names broken only at spaces; the left column's compact boredom
  cap; Act 1's first command row; "Career bests (Act 2 runs)"; the action list in IndexedDB.
- **Rows 321-337 (399):** the Library's Load, Save and Overwrite against a Text draft
  (the draft dropped or applied first; its flag, its notice, no action a keystroke); no
  autosave of a loaded, unplayed game; a second Load queued behind the first; two tabs (a
  page claims the game, `hh.claim`, before reading it; a stood-down or held page writes
  nothing); a save that can't be set aside downloads; an imported time never ahead.
- **Rows 338-351 (425):** a project paid in full with no rate set completes (revision 163);
  Ctrl+S from a Blocks box or the Library's Save-as box, and none under a story page; a
  break's notice and a held-back break end when play goes on; a failed `load` line's reason;
  a locked last line's red through the wrap; a tab of only `breakpoint` lines; no card for a
  hidden track; another tab's cut Library name; a speed
  pressed over a pause owed; a hover card through a resize.
- **Rows 352-360 (429, 399's and 425's deferred):** a set-aside save's export without its
  actions; Import everything's failed last write; `breakpoint` inside `load {…}` and the `breakpoint`
  card's wording; Space's intel line; Adversaries' order under the pointer; Ctrl+S on Dvorak.
- **Rows 361-375 (446):** a repeat counted by a variable, a waiting `else if`, a `set speed` line
  and a Text draft or undo through an edit, a load or a new career; a load that finds its lines
  there; keys after a checkbox or a list; a loaded save paused; the startup mark by name; MAX;
  Earth Tech's figures; "fired k/10"; a funded ship's bar.
- **Rows 376-404 (458, 461):** a setup saved under the suggested name; Stats' completion
  rewards; Earth Tech names, "seen in" and counts at 1280; "Research kept for good";
  `until done`, loops, copies and counts edited under the pointer (Blocks, Text, a paused
  rest); a changed line's old marks; `research` for an item kept for good; respecs undone by
  hand; Cheats off's Editor link; a save with a dropped ATLAS figure; "Can't remove" on an
  older tree; Enter on a socket; "Career best rank"; Conditional Logic in Act 1; a half-typed number.
- **Rows 405-433 (478, 483):** ATLAS's scene, prices rounded the wrong way; `fund P 0` on a closed project; conditions and `completed` in capitals; a
  new game over a loading one; `up to` lines' reasons; a waiting `fund` or `pick`; "code…" after its code went in.
- **Rows 434-447 (493):** a load over a tab's blank lines; an instruction clicked in at a blank line, or after a
  dragged one; Theorize's and Dream's second decimal; the Treaty's price as paid; carried-over adversaries by name; a
  `research` line short of science; Focus's formula; locked ship and market lines' reasons; the next run's activity dates.

Guards that cover them: hh-core's tests, `npm run unit`, e2e, contrast.mjs, 398's `storage_check.mjs`, qa's checks (its header
lists them; `HH_NEW` adds *battle* and *rows*) and the hunts' `hunt.mjs` scripts ([web/QA-HUNTS.md](../web/QA-HUNTS.md)).

New fixed rows go in a table here (the next is 528): `| # | Finding | Fix | Guard |`.

| # | Finding | Fix | Guard |
|---|---|---|---|
| 496 | With a resource short, a project's last credits took weeks or never came, while its card said days | Shared by rate, at most what is owed (revision 218) | `a_project_on_a_short_stock_finishes_when_its_card_says` |
| 497 | A ship finished by `up to N` took a full day's excess over its most a day | The day's take counts | `the_day_the_last_completes_…` |
| 498 | The Microwave Receiver's card and Stats said 80 for 80 when Buy Power paid more | As paid now | `buy_power_opens_…` |
| 499 | A Mass Driver with no segment working said "Launches today"; one without storage, "needs energy" | Its own states | `no_cargo_stops_…`; 516's hunt.mjs D |
| 500 | A breakdown named a faction rank over bought goods or flat Insight | Only over what it moved | `a_breakdown_names_the_rank_…` |
| 501 | Big Launch's goal left out that speculators count | "after the speculators' cut" | none |
| 502 | Stats' wave size left out a talent; one row for every overclock run | The real size; one row a category | `talents_and_the_dossier_…`, `stats_adds_up_…` |
| 503 | `max` on a closed project gave a rate | Why it has none | `max_on_a_closed_project_…` |
| 512 | The `buy <resource>` card said no room means no buy; Buy Power does buy | "When your storage is full" | none |
| 522 | Earth Tech said the funnel sends science "one for one" while a bonus made it ×1.1, named nowhere there | The page names each bonus | `the_view_names_what_multiplies_…`; 516's hunt.mjs H |
| 523 | A talent taken while paused "starts once a point is free" with points free; its notice stayed after | Says "when you resume", then goes | `a_paused_draft_grants_nothing_…`; hunt.mjs H |
| 524 | "Recalibration" cut off on Earth Tech at 1280 | Tighter letters | hunt.mjs E |
| 525 | Society's Earth Tech a day left out what a talent adds with each Fund | In the rate, by name | `the_fund_talents_earth_tech_…` |
| 513 | A stalled project said "Done in 324M days" over the crumb the buildings' rounding leaves | A take that reads 0% is none | `a_crumb_of_a_stock_…` |

Also fixed, rows 504-511 (516), wording and rare cases: Blocks' typed boxes without their hovers; a brace in a quoted
name inside `load {…}`; a demand cell rounded up to 90%; the alert level's formula; the Rationalist's Earth research
before its bonus; the Mining Charter's rounding; Retirement's "Insight 0", its fade's words and no reason after the
arrival; a side quest's "-4 / 5".

Also fixed, rows 514-521 (516): the short rate's hover (this project's, on the last day); the excess checkbox's split;
Text's hovers on lists in a program with a red line; Recent Activity naming instructions not open yet; Space's output
line; Timeline's "8 years later" near the arrival; a fall's longest run; the rank note over `buy GOOD`; qa's false "Esc doesn't close the Cortex". Rows 526-527: the Timeline chart's label over its scale; Space's clock dark under the pointer.

Also fixed, rows 448-495 (493), rare cases and wording: a held-back load's hover; Apply after a block line; completion
after a name; colors of `NAME%`, `2X`; `COUNT = GOOD DEMAND`; a variable named `POWER`; an empty block's body line; a
"code…" box over another line; `assign processors` with none free; a project done the day a run ends; "Made by"; locked
demand, wave and pads lines' reasons; variables carried over; ideology from the arrival; plurals, speculator, demand, summary and hands-off wording; qa's false "cells touch".

## Deferred (Matt's decisions)

In [qa-deferred.md](qa-deferred.md).

## Won't fix

In [qa-wont-fix.md](qa-wont-fix.md).
