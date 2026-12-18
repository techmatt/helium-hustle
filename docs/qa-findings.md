# QA findings

What bug hunts found in the playable game, and what became of each: **fixed** (with the
check that now guards it, where one could), **deferred** to Matt with a recommendation, or
**won't fix** with the reason. Read this before a hunt and never re-report an item on it.
The checker that finds most of these is `web/scripts/qa.mjs` ([web/QA.md](../web/QA.md)).

## Fixed

Rows 1-320 (bug hunts 007 to 381, fixed by 398) are fixed, summarized here by kind so a hunt doesn't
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
  nav, 109); the right column keeps the scrollbar's room and is 30 px wider; bundled 600 bold;
  dots on nav tile corners; note rows and unread edges keep their room.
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
- **Upkeep and building state** (#40, 48, 49, 50, 68, 69, 77; revision 6 and Matt's rulings):
  effects from paid copies, `floor(active × fraction)`, unpaid copies go first, processor
  assignments stay and a short day runs `min(assigned, working)`; "Boredom cap"; pad pause and
  1-based pad errors; Short of inputs only below a full run.
- **Checker flakes** (#76): the e2e theme-layout check compares from the top.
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
- **Rows 171-179 (204):** the live autoplayer and Set current quest past Act 1; Set current
  quest's scout locking the game, Stop; a hand retirement waking the autoplayer; hh-sim
  `strategy` and `checkpoints vs` edges; two checkpoint picks in a row; qa and e2e stopped at
  the Timeline tile; the autopilot's Everything meeting side content.
- **Rows 180-198 (227):** Act 2's gap events in the new run's feed; Continues ignore a click
  0.5 s after the screen moved; Earth Tech's popup under modals; Cortex hints and Next step;
  a scene replay ends where it began; Earth Tech weights, cuts at 1280, card contrast; "0.0
  years" (`span`); qa plays Act 2; a forced retirement into the fall keeps its summary;
  timeline records counted from the reveal; Bulk Orders not earned; eve rates; jumps stop at
  a big beat; the status bar's calendar date; Everything stops after a stall.
- **Rows 199-211 (252):** an `unfinished` wave's replay; the fall drawn over the fallen
  timeline's last day; Earth Tech at 1280 (labels, faked bold, capstone contrast); pads'
  pay with Fringe Dividends; intel's daily change from the engine; a dead Resume mid-wave;
  key-beat banners per timeline; Timeline view labels; the retire preview after Esc; Total
  Mobilization wording; qa's *overlap* check; e2e's Act 3 band.
- **Rows 212-224 (280):** faked bold in the battle summary, SANDBOX tag and Cortex tips; a dead
  Pause/Resume beside a fall's fight; the summary's light-theme colors in the fight's takeover;
  the alert level's units, "Full shipyard output", one decimal; the retire hover and SANDBOX tag
  at 1280; Cortex tip contrast; breakdown label gaps; "1,106 launches"; the Earth Tech popup an
  overlay; orphaned project pictures; Ideology rows nowrap; "a sealed", "around"; "Wave strength".
- **Rows 225-244 (292, 297):** the Cortex plan's "next"; demand as a percent; Earth Tech's
  popup and Timeline pins after 289's trims; Act 2's first run "Act 1–now" and its speed; run-length
  entries a day late; the strip's date and rate; achievements three a row; Earth Tech labels; faked
  italics; a clicked Cortex node taking Space; "Events" in breakdowns; paid credits counted; a
  ship's build days; Act 1's end behind its pages; Stats' internal keys; wording.
- **Rows 245-263 (322):** achievements' by-day windows and Full Roster's carried ships;
  ATLAS's empty actions, fracking days, card rows and "Active" badge; fracked copies shown
  running; `while` line outcomes, ↻ after an edit and tab indents; the battle's strength
  recipe, frozen trails, regrouping and waves after a fall; shown ratios rounded down;
  boredom one format; thresholds never reached by rounding; run-keyed Timeline retire and
  Cortex notes; Projects' ◆ drawn; a help card over a breakdown; `handsfree --timelines 0`;
  docs numbers; qa's Cortex captures and `HH_NEW`; e2e's Programs tile under Cheats; text
  against play (help, lock reasons, refusals, singulars).
- **Rows 264-290 (329):** ATLAS's numbers on a new run's first day; first-draw glyph
  searches (one warm-up); entries settled as a timeline ends; "won 0 arrival waves"; the
  Alert card's parts; the swarm's strength scale in Space and the summary; the Arrival
  card's year; a 33rd variable, ".5"/"1e3" and misplaced names; qa's alert check; Broad
  Front's verb; timeline 1's launches before the first scout; Conscience Vote's carried
  projects; "(was ×0.33)"; wave steps' percent; "the alert level"; nested parentheses in
  record rows; the Cortex hint over RHETORIC; "Circuit Boards" wrapping.
- **Rows 291-313 (341, 381):** the follow camera keeping every craft in frame; "the base
  waits" under a held clock; a beaten wave's summary read from the view as the wave came, and
  closing with its run; "Regrouping" only once a wave has come, its "s" unbroken; program rows
  keeping their height; "An Ark"; no tone on a sentence mixing a gain and a cost; the Strength
  card's combined strengths, at the hull now, against the next wave; Act 2's objective and
  Broadcast Tower's card wording; drafts while paused (no "Queued" note, the setup's notice);
  Ideologies' milestone labels and Space's alert bar at 1280; Text's Apply keeping the typed
  text; a building bought while paused, then Retire, joining `Career.unlocked` (the Programs
  pickers: `career::close_run` calls `career::note_unlocked`); qa's own (the dot-over-name
  and heap checks, Cheats off for run 1, First Contact by its scene id, 360's canonical forms).
- **Rows 314-320 (381, fixed in 398):** the arrival's Continue from the start; a cut nav
  name's title; Earth Tech names broken only at spaces; the left column's compact boredom
  cap; Act 1's first command row; "Career bests (Act 2 runs)"; the action list in IndexedDB.

Guards that cover them: `the_view_fills_every_text_placeholder`, `a_play_log_replays_…`,
`a_partial_pass_building_that_ran_in_full_is_not_starved`, `unpaid_upkeep_withholds_…`,
`forced_retirement_…`, `npm run unit`, e2e, and qa's *text*, *overflow*, *program frame*,
*input*, *card probe*, *story modal*, *contrast*, *second tab*, *assets*, *play log*,
*breakdown*, *hidden*, *unread*, *storage blocked*, *autoplayer*, *ending*, *Act 2* and *overlap* checks, contrast.mjs,
`an_unreadable_prior_action_is_listed_not_fatal`, `an_ideology_from_a_fresh_game_still_builds`,
`every_project_effect_reads_as_a_sentence`, `a_paused_draft_grants_nothing_…`,
`a_retirement_notes_what_the_run_unlocked_since_its_last_day`, qa's `HH_NEW` *battle* and
*rows*, e2e section 8 (Text's Apply), 381's hunt.mjs, 398's `storage_check.mjs`.

New fixed rows go in a table here (the next is 338): `| # | Finding | Fix | Guard |`.

| # | Finding | Fix | Guard |
|---|---|---|---|
| 321 | In Text mode the Library's Load into a tab with an unapplied draft kept the draft on screen; the next speed change or leaving applied it over the loaded lines (398's surface) | The editor drops the draft for the loaded lines and clears the draft flag (`followProgram`, 399) | hunt.mjs D |
| 322 | The Library's Save and Overwrite in Text mode saved the engine's old lines, not the unapplied text on screen (the row flashed as saved); an empty tab with typed text had Save off | The draft is applied first (`flushDraft`), refused with a notice if it won't apply (399) | hunt.mjs D |
| 323 | Leaving Text with an edit that would not apply (paused, under 300 ms) wiped its own "not saved" notice at once (the draft flag's action cleared it) | The flag is told before the notice (399) | none (by hand) |
| 324 | A space typed while running (lines unchanged) set and cleared the draft flag: two recorded actions and two saves a keystroke | The flag reads a parse of the text as it is (399) | hunt.mjs D |
| 325 | Loading saves one after another wrote an autosave of each unplayed copy: five loads rolled the game played before off the autosaves | No autosave of a game loaded from a listed save and unplayed since (`Save.origin`, 399) | `npm run unit` |
| 326 | A double-clicked Load (or Load then Restart) queued a second load behind the first: it failed as "another tab" and put the old game's restart points back | A load, restore or wipe under way ignores another (`leaving`, 399) | `npm run unit` |
| 327 | Opening a second tab: the first tab went on saving while the second read its actions from IndexedDB (async since 398), and the second's claim wrote over that play | A page claims the game (`hh.claim`) once its store opens, before reading the save; the tab playing stands down at once, the newer of two claims wins, and a page back from the bfcache reads it (399) | qa's *second tab* check, hunt.mjs C, G |
| 328 | With the saved game held (IndexedDB not opened), Export everything exported the stand-in game, the Menu blamed "another tab", and Wipe everything left the IndexedDB saves | A stand-in page refuses Save as, Overwrite, Export and Import everything, naming why; Wipe deletes the database it did not open, and an open queued behind that gives up on its own clock (399) | none (by hand) |
| 329 | A save that could not be read nor set aside (storage full) was written over by the new game, the notice saying it was set aside | It downloads as a file, and the notice says so (399) | none (by hand) |
| 330 | A stood-down tab finishing Import everything (a backup its build can't read) wrote its old game over the other tab's | A stood-down tab reloads without writing (399) | none (by hand) |
| 331 | An imported save from a clock ahead kept its time, and every later save sorted and was named after it | An imported time is never ahead of now (399) | `npm run unit` |
| 332 | A long save name was cut in its row with nothing to read it by | The name carries a tip (399) | hunt.mjs A (qa's *overflow*) |
| 333 | Text mode's comments drew a faked italic (IBM Plex Mono italic not bundled; 387) | The italic face bundled (399) | qa's *assets* check, hunt.mjs D |
| 334 | At 1280 the right column cut a Build or Buy Land up-to row's "have 200" to "have …" (388), and the row's hover didn't carry the count | The hover ends "Have N" (399) | qa's *overflow* check |
| 335 | All instructions broke `load talents "<setup>"` after its opening quote at 1280 (387's colored spans) | Each word of a shape kept whole (`codeWords`, 399) | hunt.mjs F (qa's *overflow*) |
| 336 | qa's audit flagged by design: Text mode's colored copy past its clip, a nav name titled as the pointer enters (398), cut text whose hover (`data-tip`, a card's note) carries it | audit.mjs reads those as carried (399) | qa |
| 337 | e2e section 7 compared Program B with 063's old pad forms, which 393 writes back short | e2e maps them first (399) | e2e |

## Deferred (Matt's decisions)

In [qa-deferred.md](qa-deferred.md).

## Won't fix

In [qa-wont-fix.md](qa-wont-fix.md).
