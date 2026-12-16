# QA findings

What bug hunts found in the playable game, and what became of each: **fixed** (with the
check that now guards it, where one could), **deferred** to Matt with a recommendation, or
**won't fix** with the reason. Read this before a hunt and never re-report an item on it.
The checker that finds most of these is `web/scripts/qa.mjs` ([web/QA.md](../web/QA.md)).

## Fixed

Rows 1-290 (bug hunts 007 to 329) are fixed, summarized here by kind so a hunt doesn't
re-report them; the full rows are in git history (rows 1-77: this file before 032; 78-93:
before 090; 94-116: before 122; 117-125: before 134; 126-145: before 165; 146-170: before 204; 171-179: before 227; 180-198: before 252; 199-211: before 280; 212-224: before 292; 225-244: before 322; 245-263: before 329; 264-290: before 341). A new fixed row continues the table below, and a later prune folds it here.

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

Guards that cover them: `the_view_fills_every_text_placeholder`, `a_play_log_replays_…`,
`a_partial_pass_building_that_ran_in_full_is_not_starved`, `unpaid_upkeep_withholds_…`,
`forced_retirement_…`, `npm run unit`, e2e, and qa's *text*, *overflow*, *program frame*,
*input*, *card probe*, *story modal*, *contrast*, *second tab*, *assets*, *play log*,
*breakdown*, *hidden*, *unread*, *storage blocked*, *autoplayer*, *ending*, *Act 2* and *overlap* checks, contrast.mjs,
`an_unreadable_prior_action_is_listed_not_fatal`, `an_ideology_from_a_fresh_game_still_builds`.

New fixed rows go in a table here (the next is 291): `| # | Finding | Fix | Guard |`.

| # | Finding | Fix | Guard |
|---|---|---|---|
| 291 | The follow camera left up to 75% of a wave warping in off the canvas for ~1.5 s; a big sprite at the frame's edge was cut (338-339) | Never closer than keeps every craft, its sprite and a margin inside | qa `HH_NEW` *battle* (`hhDebug.flock()`) |
| 292 | A fall's (or the Resonator's) battle said "the base works on" with the clock held (338) | "…the base waits." (`arrival.fights_alone_fall`) | qa `HH_NEW` *battle* |
| 293 | A beaten wave's summary read its built-the-fleet lines (output, alert level, ship tech parts) from the live view, days on (338) | The swarm view kept as the wave came (`waveBehind`) | — |
| 294 | Right-column program rows grew as "have 1" turned "needs 9" (33 to 55 px), against 340's ruling | The slot keeps 3.5em and grows into what the editors leave | qa `HH_NEW` *rows* |
| 295 | A beaten wave open as its run ended replayed from its start after the run summary (338) | It closes with the run | — |
| 296 | "A Ark joins Earth's fleet." (and "A AEGIS") on the instruction list's project card (334) | "An" before a vowel | `every_project_effect_reads_as_a_sentence` |
| 297 | AI Consciousness Act's merged sentence was all red, its boredom relief too (334) | A group mixing a gain and a cost takes no tone | `npm run unit` |
| 298 | "Regrouping · back in 4 s" wrapped its "s" alone at 1280 | A no-break space | — |
| 299 | qa: the dot-over-name check counted text cut by the tile's ellipsis (Achievements at 1280); the heap check read the collector's peaks as growth (3.6 to 44 MB and back) | Clipped to the name's box; the heap's late floor against its early one | qa itself |
| 300 | Every arrival wave opened on "Regrouping · back in 0 s" (its lead-in), and stayed so while a story page held it (253, shown at 338's watch speed) | Only once a wave has come | hunt.mjs E |
| 301 | The battle strip's Strength card read per-ship multipliers "×1 vs ×3.3" beside a fleet ahead 3.4× (341; Matt's call, 344) | The combined strengths, as the summary's "1,142 vs 334" | — |
| 302 | Space's Strength matchup counted the fleet at full hull and named "Wave 1 ≈" after wave 1 was beaten (341; Matt's call, 344) | The fleet at its hull now; the next wave to come | — |
| 303 | Act 2's objective said a Proving Grounds turns spare science into progress; it runs on energy (334, 341; Matt's call, 344) | "turns your spare energy into progress" | — |
| 304 | Broadcast Tower's card: "demand grows 0.002 a day", a unit the panel never shows (341; Matt's call, 344) | "rises 0.2 points a day, up to Promote's limit" | — |
| 305 | A talent drafted while paused also showed "Queued for your next retirement" beside the Draft chip's "take effect when you resume" (376) | The view's `pending` counts only what waits past the commit: a removal or switch, or a change made before the draft | `a_paused_draft_grants_nothing_…`, `a_draft_removal_…` |
| 306 | Ideologies' milestone labels drew over each other at 1280 ("Lunar Power Exchange" over "Shipyard output ×1.2"; 349) | A label is as wide as the room to its nearest milestone (≤ 96 px); the track's sides 24 px, room for three lines | 381's hunt.mjs D (qa's *overlap*) |
| 307 | Loading a talent setup while paused said its talents "are taken in order as points come": it is a draft, nothing taken until Resume (376) | "Drafted …: committed when you resume, then …" | — |
| 308 | At 1280 Space's alert bar sat over the countdown ("31.9 years until arriva" under "Alert 100%…"; 355) | Under 820 px of Earth view the bar and both panels go under the countdown, on the left | 381's hunt.mjs E, qa's *overlap* |
| 309 | qa: run 1 played nothing since Cheats became on by default with every programming unlock (293): its loop ends when the Programs tile shows, on day 0 | Cheats off before the pass's new game | qa itself |
| 310 | qa (and 280's drive.mjs): First Contact found by its slide's "nobody built", which 357 rewrote: Act 2's battle, fall and timeline-2 checks never ran ("no First Contact by 2166") | Found by the scene's id (`data-scene="scouts_first"`, cdp.mjs) | qa itself |
| 311 | qa: the grammar program's `assign processors program B all` and `load qa program into program B` no longer read back as written (360's canonical `B`, `"qa program"`) | The forms as 360 writes them | qa itself |
| 312 | Programs Text: Apply rewrote the player's text to the engine's at once (`ELSE` as `else`): 328's resync compared the text, not only the entries and the variable table (e2e red since) | Resync only when the entries or the table moved; Apply keeps the typed text unless its lines or header values differ from the engine's (a panel change since); the engine's text on reopen | e2e section 8; hunt.mjs G |
| 313 | A building unlocked by research bought while paused, then Retire at once, never joined the career's unlocked set (Programs pickers): it was noted each day only (376; code read, 381) | `career::close_run` notes the set too (386, a rules bump) | `a_retirement_notes_what_the_run_unlocked_since_its_last_day` |

## Deferred (Matt's decisions)

In [qa-deferred.md](qa-deferred.md).

## Won't fix

In [qa-wont-fix.md](qa-wont-fix.md).
