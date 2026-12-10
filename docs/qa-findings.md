# QA findings

What bug hunts found in the playable game, and what became of each: **fixed** (with the
check that now guards it, where one could), **deferred** to Matt with a recommendation, or
**won't fix** with the reason. Read this before a hunt and never re-report an item on it.
The checker that finds most of these is `web/scripts/qa.mjs` ([web/QA.md](../web/QA.md)).

## Fixed

Rows 1-244 (bug hunts 007 to 292, and fixes to 297) are fixed, summarized here by kind so a hunt doesn't
re-report them; the full rows are in git history (rows 1-77: this file before 032; 78-93:
before 090; 94-116: before 122; 117-125: before 134; 126-145: before 165; 146-170: before 204; 171-179: before 227; 180-198: before 252; 199-211: before 280; 212-224: before 292; 225-244: before 322). A new fixed row continues the table below, and a later prune folds it here.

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

Guards that cover them: `the_view_fills_every_text_placeholder`, `a_play_log_replays_…`,
`a_partial_pass_building_that_ran_in_full_is_not_starved`, `unpaid_upkeep_withholds_…`,
`forced_retirement_…`, `npm run unit`, e2e, and qa's *text*, *overflow*, *program frame*,
*input*, *card probe*, *story modal*, *contrast*, *second tab*, *assets*, *play log*,
*breakdown*, *hidden*, *unread*, *storage blocked*, *autoplayer*, *ending*, *Act 2* and *overlap* checks, contrast.mjs,
`an_unreadable_prior_action_is_listed_not_fatal`, `an_ideology_from_a_fresh_game_still_builds`.

New fixed rows go in a table here (the next is 264): `| # | Finding | Fix | Guard |`.

| # | Finding | Fix | Guard |
|---|---|---|---|
| 245 | Achievements' "by day N" stayed open through the run's day N + 1 as shown; Full Roster counted a super timeline's carried ships (321) | `run.day < by_day`; carried ships recorded at the super timeline's start (revision 118) | `the_run_counts_settle_their_entries`, `full_roster_needs_every_open_class_built` |
| 246 | ATLAS: an action that changed nothing still wrote "0 Solar Panel copies off for 3,000 days", "costs 0 more"; the fracking line's days were the base (3,000) while his card read ×3 (9,001); the card's rows counted copies at landing, not held now; "Attention N (of S)" mixed day-start and live strength; "Active" before he noticed you | No effect, no line; the line's days at the day's slowing; copies held now; the day's strength; Active / Away (revision 118) | `an_empty_action_lands_nothing_…`, qa *new* |
| 247 | A fracked building's card read 1/1 and producing with nothing to say why | Running / owned; "N held off by ATLAS (Lunar fracking)" (view `fracked`) | none |
| 248 | `while` (311): its line read "not run" while its body looped all day ("fired 0/10"); the tab's ↻ kept a pre-edit line (named the wrong `while`); a false `while`'s lines said "Skipped by its if"; the panel's `else` with tab indents went to the outer `if` | Each check of a `while` sets its outcome; the mark moves with its line; "its block"; indents by width | `a_while_checked_again_…`, `the_loop_mark_follows_…`, `text.rs` |
| 249 | The battle (319): the strength recipe ("counters and pairs ignored") missed each type's worth and the wave's threat; trails and engine glow froze on screen once a fight settled; an endless wave's regroup read "0 of 41 left · Fighting…"; "2 waves to come" after Earth fell | Worth and threat named; trails fade once ticks stop; "Regrouping · back in N s"; "Earth fell on wave N of M" | none |
| 250 | A ratio of 2.496 read "ahead 2.50×" but missed Overwhelming Force (2.5) | Shown ratios round down | none |
| 251 | Boredom read three ways at once (left 19.2, 0/day; status bar 19.3, +0.02/day); Stats said "Nothing moved it" while it grew; the status bar's energy rounded up past the Resources panel's; a forced retirement's backdrop said "cap tomorrow" | One boredom format (2-place rate); energy floored; "at the cap" | none |
| 252 | Progress read "7,000 / 7,000" unearned (achievements, quests); a condition's readout and Earth Tech's "0 points to go" rounded up to a threshold not reached; the alert level whole in one place and to a decimal in the product beside it (Space, battle summary); "(now 0%)" through ATLAS's fade; "0 years until arrival" | Floors where a figure meets a threshold; one alert-level format; days under a year | none |
| 253 | The Timeline view's "Yes, retire" carried into the next run (one click retired it); the Cortex's "…at your next retirement" outlived it; "fired k/10" counted the last run's days when the startup program reloaded the same lines | Keyed to the run (and timeline) | none |
| 254 | Retirement's run length a day short of its date; Act 1's Achievements pointed at "the row above" (none); each badge's hover only said "Not earned yet" over the next card; '0/−39' beside '0/39' | Today counts; "open from Act 2"; no hover; the sign as shown | none |
| 255 | Wording: "locked this run: … isn't unlocked this run"; "Placeholder price." on four research cards; Foundation Grant's "2 Solar Panel"; the Vault's raw refusal text; a failed line's note cut at its label; a "0" land chip | Reason only; content text; plurals; the button's tip; no label; no chip | none |
| 256 | Layout at 1280: Instructions items cut, Launch Pads' tile wrapped beside its dot, a program header's Save/Load wrapped, the Blocks note box 58 px; faked bold on the hands-off marker (321) | Ellipsis with the line in its tip, nowrap, a fixed button group, the note rule | qa *overflow*, *assets* |
| 257 | Projects' first open took ~1.2 s in a fresh browser: the ◆ scope icon's fallback-font search (also the Cortex's) | A drawn diamond | qa *input* |
| 258 | A help card stayed over the breakdown Enter opened on a Resources row | The card's keys in the capture phase | none |
| 259 | hh-sim `handsfree --timelines 0` scored every seed a timeline-1 win; `--trace` dropped the runs the player retired | A usage error; the line at the retirement | none |
| 260 | Docs: arrival.md's measured odds read as the summary's at a ratio; economy.md's Exchange 0.5 (0.1), demand.md's drain 1 (5), a ruling's "counters and pairs ignored" | Restated | none |
| 261 | Checker: qa's Cortex captures sat under ATLAS's scene (the scenario's land is past his mark), late_unlocks waited for activity 321 removed, Recent Activity left folded for speculator_crowd | Scenes read in every moment; launches; unfolded. `HH_NEW` drives ATLAS, `while` and the battle | qa |
| 262 | Text against play: Shipyard output's help ("at this rate when the Alert level is full"), the Achievements tile's "each row you finish", the Cortex help's removals, Insight's "Used for" without ATLAS; speculators' "surge" beside "burst"; the battle's "estimate" cause without worth; "1 ships", "1 warships"; Conditional Logic a "global project"; a false `if`/`while` "skipped"; "Doesn't parse" for a misplaced line; an `else`'s and `while`'s lock reason "if isn't open yet"; refusals with raw ids and `Some("…")` | Each restated to what the game does | none |
| 263 | Checker: e2e's Story section expected no Programs tile after the autopilot, but its steps switch Cheats on, which own every programming unlock since 293 (failing since then) | The check expects the tile with Cheats on | e2e |

## Deferred (Matt's decisions)

In [qa-deferred.md](qa-deferred.md).

## Won't fix

In [qa-wont-fix.md](qa-wont-fix.md).
