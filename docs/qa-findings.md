# QA findings

What bug hunts found in the playable game, and what became of each: **fixed** (with the
check that now guards it, where one could), **deferred** to Matt with a recommendation, or
**won't fix** with the reason. Read this before a hunt and never re-report an item on it.
The checker that finds most of these is `web/scripts/qa.mjs` ([web/QA.md](../web/QA.md)).

## Fixed

Rows 1-375 (bug hunts 007 to 446) are fixed, summarized here by kind so a hunt doesn't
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
  text; a building bought while paused, then Retire, joining `Career.unlocked`; qa's own.
- **Rows 314-320 (381, fixed in 398):** the arrival's Continue from the start; a cut nav
  name's title; Earth Tech names broken only at spaces; the left column's compact boredom
  cap; Act 1's first command row; "Career bests (Act 2 runs)"; the action list in IndexedDB.
- **Rows 321-337 (399):** the Library's Load, Save and Overwrite against a Text draft
  (the draft dropped or applied first; its flag, its notice, no action a keystroke); no
  autosave of a loaded, unplayed game; a second Load queued behind the first; two tabs (a
  page claims the game, `hh.claim`, before reading it; a stood-down or held page writes
  nothing); a save that can't be set aside downloads; an imported time never ahead; cut save
  names, "have N" and `load talents "<setup>"` at 1280; Text's italic face; qa's and e2e's own.
- **Rows 338-351 (425):** a project paid in full with no rate set completes (revision 163);
  Ctrl+S from a Blocks box or the Library's Save-as box, and none under a story page; a
  break's notice and a held-back break end when play goes on; a failed `load` line's reason;
  a locked last line's red through the wrap; a tab of only `breakpoint` lines; no card for a
  hidden track; another tab's cut Library name; a speed pressed over a pause owed; a hover
  card through a resize; the grip mark's contrast; e2e's and qa's own.
- **Rows 352-360 (429, 399's and 425's deferred):** a set-aside save's export without its
  actions; Import everything's failed last write; `breakpoint` inside `load {…}` and the `breakpoint`
  card's wording; Space's intel line; Adversaries' order under the pointer; Ctrl+S on Dvorak;
  the hands-off marker at 1280; text against play (322); one `ListRow` for the three lists.
- **Rows 361-375 (446):** a repeat counted by a variable, a waiting `else if`, a `set speed` line
  and a Text draft or undo through an edit, a load or a new career; a load that finds its lines
  there; keys after a checkbox or a list; a loaded save paused; the startup mark by name; MAX;
  Earth Tech's figures; "fired k/10"; "retires tomorrow"; a funded ship's bar; qa's own.

Guards that cover them: `the_view_fills_every_text_placeholder`, `a_play_log_replays_…`,
`a_partial_pass_building_that_ran_in_full_is_not_starved`, `unpaid_upkeep_withholds_…`,
`forced_retirement_…`, `npm run unit`, e2e, and qa's *text*, *overflow*, *program frame*,
*input*, *card probe*, *story modal*, *contrast*, *second tab*, *assets*, *play log*,
*breakdown*, *hidden*, *unread*, *storage blocked*, *autoplayer*, *ending*, *Act 2* and *overlap* checks, contrast.mjs,
`an_unreadable_prior_action_is_listed_not_fatal`, `an_ideology_from_a_fresh_game_still_builds`,
`every_project_effect_reads_as_a_sentence`, `a_paused_draft_grants_nothing_…`,
`a_retirement_notes_what_the_run_unlocked_since_its_last_day`, qa's `HH_NEW` *battle* and
*rows*, e2e section 8 (Text's Apply), 381's hunt.mjs, 398's `storage_check.mjs`, 399's
hunt.mjs A-G (qa's *second tab* check, `npm run unit`), 425's hunt.mjs B, C, F,
`a_project_paid_in_full_with_no_rate_set_completes`, `a_locked_last_line_stays_red_through_the_wrap`.

New fixed rows go in a table here (the next is 401): `| # | Finding | Fix | Guard |`.

| # | Finding | Fix | Guard |
|---|---|---|---|
| 376 | Saving a second talent setup under the suggested name replaced the first | The name offered is a free one | `npm run unit` (`nextNumbered`) |
| 377 | Stats told one completion's reward of a project completed several times | All together | `earth_tech.rs` |
| 378 | At 1280, long Earth Tech names, "seen in" and "Circuit Boards" were cut | Three lines, also broken after a hyphen; two words too wide are left (deferred) | 458's hunt.mjs F |
| 379 | "What carries over" named Programming alone (454) | "Research kept for good" | `metaprogramming.rs` |
| 380 | `until done` ended with a goal unmet after an edit mid-pass above the pointer | The block goes round for it | `skipped_goals.rs`, `until_done_fuzz.rs` |
| 381 | A loop body's last line deleted under the pointer, or its count lowered to the days done, left a loop that should go round | Round to its first line | `skipped_goals.rs` |
| 382 | Paused, 0.3 s of rest while typing over a block line in Text lost the program's place in its body | Held until the line reads, or Apply | `npm run unit`, hunt.mjs G |
| 383 | A copy put in below the running line, or a line typed over above its twin, moved the program to the wrong one | The line it was on | `npm run unit` (`insertedAt`, `matchOrigins`) |
| 384 | A line changed to another command kept the old one's failure and repeat dots; a count changed lost the failed days | Clean; kept | `metaprogramming.rs`, `line_results.rs` |
| 385 | A `research` line for an item kept for good read "failed: locked" for the rest of the career | Done | `metaprogramming.rs`, hunt.mjs G |
| 386 | A respec undone by hand still held later talents to the retirement; the header while paused left out what waits | At once; counted | `cortex.rs`, hunt.mjs G |
| 387 | With Cheats off, the right column's Editor link did nothing before Programming | Drawn once the view opens | none |

Also fixed, rows 388-400 (458): a save refused over a dropped ATLAS figure in its last run; "Can't remove"
over talents an older tree cut off; Enter on a Cortex socket; a saved name respelled in a locked `load`;
a Metaprogramming line's reason; Cortex hints and hovers (Theorems, drafts, splits, respec, permanent
points); `until done` and `fund` help; "Career best rank" after a fall; Conditional Logic's card in Act 1;
Earth Tech's rows the day before a `focus` line; hovers of research kept for good; the startup tag's contrast.
Rows 401-404 (461): the four 458 left deferred (Theorem, half-typed number, two at 1280).

## Deferred (Matt's decisions)

In [qa-deferred.md](qa-deferred.md).

## Won't fix

In [qa-wont-fix.md](qa-wont-fix.md).
