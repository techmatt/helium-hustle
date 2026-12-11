# QA findings

What bug hunts found in the playable game, and what became of each: **fixed** (with the
check that now guards it, where one could), **deferred** to Matt with a recommendation, or
**won't fix** with the reason. Read this before a hunt and never re-report an item on it.
The checker that finds most of these is `web/scripts/qa.mjs` ([web/QA.md](../web/QA.md)).

## Fixed

Rows 1-263 (bug hunts 007 to 322) are fixed, summarized here by kind so a hunt doesn't
re-report them; the full rows are in git history (rows 1-77: this file before 032; 78-93:
before 090; 94-116: before 122; 117-125: before 134; 126-145: before 165; 146-170: before 204; 171-179: before 227; 180-198: before 252; 199-211: before 280; 212-224: before 292; 225-244: before 322; 245-263: before 329). A new fixed row continues the table below, and a later prune folds it here.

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

Guards that cover them: `the_view_fills_every_text_placeholder`, `a_play_log_replays_…`,
`a_partial_pass_building_that_ran_in_full_is_not_starved`, `unpaid_upkeep_withholds_…`,
`forced_retirement_…`, `npm run unit`, e2e, and qa's *text*, *overflow*, *program frame*,
*input*, *card probe*, *story modal*, *contrast*, *second tab*, *assets*, *play log*,
*breakdown*, *hidden*, *unread*, *storage blocked*, *autoplayer*, *ending*, *Act 2* and *overlap* checks, contrast.mjs,
`an_unreadable_prior_action_is_listed_not_fatal`, `an_ideology_from_a_fresh_game_still_builds`.

New fixed rows go in a table here (the next is 264): `| # | Finding | Fix | Guard |`.

| # | Finding | Fix | Guard |
|---|---|---|---|
| 264 | ATLAS's card showed the last run's Attention, ask and countdown on a new run's first day (322) | The view recomputes them from the new run's land on day 0 (`card_numbers`, `countdown_at`); state untouched, so no play change | `a_new_runs_first_day_shows_his_numbers_from_its_own_land` |
| 265 | A capped resource a project takes showed "+N/day" at 500/500 (322) | View `to_projects`; the rate cell reads "(to projects)" | `a_capped_resource_feeding_a_project_reads_to_projects` |
| 266 | The fall's backdrop dated the day before the arrival (322) | The status bar and strip show the fall's end day while the fall shows | qa `HH_NEW` *fall* |
| 267 | "Locked" with no reason (322) | View `lock_reason`: "Needs research: X", "Needs Earth Tech: X", "Needs the project X" … | `a_locked_building_names_its_requirement` |
| 268 | The first switch to Blocks took ~440 ms (322); profiled: one forced layout, the system font search for ⇤, the first glyph no bundled font has | One hidden glyph laid out while the engine loads pays the once-a-page search (35 ms after) | qa `HH_NEW` *variables* (over 250 ms a *frame* finding) |
| 269 | Other glyphs Plex lacks may each cost a first-draw search (322) | Timed: the first costs ~420 ms, every later one ~0 (one search a page); row 268's warm-up covers all | `frames.mjs` `HH_ONLY=G` |
| 270 | `hh-sim timelines` stamped an entry earned on a timeline's last wave in the next timeline (321) | Stamped with the reading before the change of timeline | `an_entry_settled_as_a_timeline_ends_is_stamped_with_it` |
| 271 | The summary said "won 0 arrival waves … ×1 (0 waves)", the count twice (324) | "won no arrival waves: its records count ×1." | qa `HH_NEW` *fall* |
| 272 | The Alert card's parts rounded to "0.3" each, not summing to the total (325) | Two places | — |
| 273 | Space's swarm line gave the rank multiplier only; the arrival strength (327's scale) was missing | View `arrival_strength`; "×N at the arrival, its own strength times intel rank R's ×M" | — |
| 274 | The battle summary's swarm math left out its strength scale; an alert past ×100 read "up to ×12195.1" (327) | A "The swarm's own strength" line; "over ×100" | — |
| 275 | The Arrival card read "Wave 1 of 3 beaten in 2200. 2200" | The year only as "Now YYYY." when it differs | — |
| 276 | A header line naming a 33rd variable read fine, then Apply refused it (328) | Red: "at most 32 variables"; Apply sends nothing while a header line is red | `tests/variables.rs` |
| 277 | The Variables panel refused ".5" and "1e3" with a JSON error (328) | `decimalOf` normalizes the typed number | `npm run unit`; qa `HH_NEW` *variables* |
| 278 | An unknown variable before the Fringe Institute named a panel the player can't see (328) | "…(variables open with the Fringe Institute)" | — |
| 279 | `SET x = 3` suggested "(X)", itself refused; a line with two misplaced names showed "?" for one only (328) | Suggest only a valid name; every mark as "?" | `tests/variables.rs` |
| 280 | Text (324-328): Insight's carry "25% of 800" shown boosted; the Telescope's card said its Alert rise twice; the Add tip left out two name rules; "the alert level starts with the timeline" (timeline 1's starts later) | "times its wave bonus"; one line; the full rule; "its alert level hasn't started" | — |
| 281 | qa's Act 2 phase expected the alert level at 10% with the first scout and in 2100 (226's base, gone in 325) | Any share with the first scout; 0% in 2100 | qa itself |
| 282 | Broad Front had no verb (322; its bar 5 rows) | "Reach 4 upgrades on every Earth Tech track by 2150." (Matt, Dec 11: 4 rows; revision 125) | — |
| 283 | Timeline 1's warship launches (banners, Recent Activity) and Ideologies' alert line showed before the first scout (329) | Matt, Dec 11: held until it; the engine logs no launch (`scouts::day`) and the view gives no alert line before `scouts_seen` | `timeline_ones_launches_and_alert_line_wait_for_the_first_scout` |
| 284 | Conscience Vote: two rank-5 projects carried into a super timeline and a third built there earned it (329, 324) | Matt, Dec 11: only completions in the timeline count (`Timeline.projects_carried`, was `ships_carried`; revision 125) | `a_rank_5_project_and_talent_points_spent` |
| 285 | The summary's "was" compared the exact factor: "×0.33 (was ×0.33)" possible (329, 324) | Compares the shown text (and its "no record improved" line) | — |
| 286 | `Math.round(100 * wave_step)`: 0.025 would read "3% more" (329, 324) | One decimal when not whole | `npm run unit` |
| 287 | "Alert level" capitalized mid-sentence in content and help (329) | "the alert level" (the Telescope's line, Ideologies' effect, the Alert and Shipyard help) | — |
| 288 | The summary's record rows nested parentheses: "Credits paid (credits record: Timeline 2, ×1.2 (2 waves))" (329, 324) | Matt, Dec 11: a colon, "Credits paid: credits record Timeline 2, ×1.2 (2 waves)" | — |
| 289 | The Cortex's hint line covered the ring's RHETORIC label at 1280 (329, qa *overlap*) | Beside the wheel, in the margin left of the corona, or under the wheel when that margin is under 160 px | — |
| 290 | "Circuit Boards" wrapped in the Resources column at 1280 (329) | One line, an ellipsis; the whole name in the row's card or tooltip | qa *overflow* |

## Deferred (Matt's decisions)

In [qa-deferred.md](qa-deferred.md).

## Won't fix

In [qa-wont-fix.md](qa-wont-fix.md).
