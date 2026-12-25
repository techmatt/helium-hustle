# QA findings

What bug hunts found in the playable game, and what became of each: **fixed** (with the
check that now guards it, where one could), **deferred** to Matt with a recommendation, or
**won't fix** with the reason. Read this before a hunt and never re-report an item on it.
The checker that finds most of these is `web/scripts/qa.mjs` ([web/QA.md](../web/QA.md)).

## Fixed

Rows 1-433 (bug hunts 007 to 478) are fixed, summarized here by kind so a hunt doesn't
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
- **Rows 171-179 (204):** the live autoplayer, Set current quest and the autopilot's Everything
  past Act 1; hh-sim `strategy` and `checkpoints vs` edges; two checkpoint picks in a row.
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
  at 1280; Cortex tip contrast; breakdown label gaps; the Earth Tech popup an overlay; "Wave strength".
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
  nothing); a save that can't be set aside downloads; an imported time never ahead; cut save
  names.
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

Guards that cover them: `the_view_fills_every_text_placeholder`, `a_play_log_replays_…`,
`a_partial_pass_building_that_ran_in_full_is_not_starved`, `unpaid_upkeep_withholds_…`,
`forced_retirement_…`, `npm run unit`, e2e, and qa's *text*, *overflow*, *program frame*,
*input*, *card probe*, *story modal*, *contrast*, *second tab*, *assets*, *play log*,
*breakdown*, *hidden*, *unread*, *storage blocked*, *autoplayer*, *ending*, *Act 2* and *overlap* checks, contrast.mjs,
`an_unreadable_prior_action_is_listed_not_fatal`, `an_ideology_from_a_fresh_game_still_builds`,
`every_project_effect_but_production_reads_as_a_sentence`, `a_paused_draft_grants_nothing_…`,
`a_retirement_notes_what_the_run_unlocked_since_its_last_day`, qa's `HH_NEW` *battle* and
*rows*, e2e section 8 (Text's Apply), 398's `storage_check.mjs`, the hunts' `hunt.mjs` scripts
([web/QA-HUNTS.md](../web/QA-HUNTS.md)),
`a_project_paid_in_full_with_no_rate_set_completes`, `a_locked_last_line_stays_red_through_the_wrap`.

New fixed rows go in a table here (the next is 496): `| # | Finding | Fix | Guard |`.

| # | Finding | Fix | Guard |
|---|---|---|---|
| 434 | A `load` finding its lines in a tab, blank lines apart, marked the tab unsaved: later loads were held back | It takes the load's blank lines, saved (revision 202) | `a_saved_tab_takes_a_loads_blank_lines_…` |
| 435 | An instruction clicked in at a blank line inside a block landed outside it | It takes the body's indent | `npm run unit`; `a_line_put_in_at_a_blank_line_…` |
| 436 | Theorize's 0.05 Insight showed 0.1, Dream's 0.25 Helium-3 0.3 | Two decimals | none |
| 437 | Stats and a Timeline pin gave the Power Export Treaty's price without the player's bonuses | As paid | `stats_and_the_pin_show_…` |
| 438 | Retirement listed "Adversaries" as carried over (speculators don't) | ATLAS and the swarm by name, once met | none |
| 439 | Threat Forecasting's card named ATLAS in Act 1 | Sentence cut | none |
| 440 | A `research` line short of science had no name in Stats' breakdown | Its text | `a_research_line_short_of_science_is_named` |
| 441 | A locked market research line read "requires meet the speculators" | "requires a wave of speculators this run" | none |
| 442 | Focus's formula on Ideologies didn't multiply out (0.003 × 3 = 0.007) | In percents, as its row | none |
| 443 | A locked ship line named the quest already done | The first gate that fails | `quest_and_rank_gates_…` |
| 444 | An `if` demand box's hover called it Launch Pads' figure, which leaves speculators out | "with the speculators on the good counted" | none |
| 445 | Stats' Active modifiers named Introspect's Insight in Act 1 | Once the Cortex is open | none |
| 446 | Blocks: the highlight stayed on the row number a dragged or un-indented line left, so the next instruction went in elsewhere | It follows the line | `npm run unit`; hunt.mjs G |
| 447 | After boredom or a program's `retire`, the next run's activity dates read a day early | Its start is dated the day its day 0 reads | `act_1_runs_pass_to_timeline_1_…` |

Also fixed, rows 448-495 (493), rare cases and wording. Programs: a held-back load's hover; Apply right after a
block line; a red line whose variable a load brings; one pasted block line; completion after a name; colors of `NAME%`,
`2X`, `NX`; `COUNT = GOOD DEMAND`; a variable named `POWER`; reasons said twice or cut short; an empty block's body line; a "code…" box over
another line (493's hunt.mjs G); "bought"; `assign processors` with none free; Text beside a change made as it is typed in. A project done the day a run ends
is told. "Made by" names projects. A demand or wave line before its research says why it is false; pads lines' "no pad ready"; Fusion Accord's pay; variables carried over; ideology whole from the arrival; its figures as the left column rounds them. Plurals, "3000 days", speculator, demand, summary and hands-off wording. qa's false "cells touch".

## Deferred (Matt's decisions)

In [qa-deferred.md](qa-deferred.md).

## Won't fix

In [qa-wont-fix.md](qa-wont-fix.md).
