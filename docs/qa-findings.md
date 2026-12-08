# QA findings

What bug hunts found in the playable game, and what became of each: **fixed** (with the
check that now guards it, where one could), **deferred** to Matt with a recommendation, or
**won't fix** with the reason. Read this before a hunt and never re-report an item on it.
The checker that finds most of these is `web/scripts/qa.mjs` ([web/QA.md](../web/QA.md)).

## Fixed

Rows 1-224 (bug hunts 007 to 280) are fixed, summarized here by kind so a hunt doesn't
re-report them; the full rows are in git history (rows 1-77: this file before 032; 78-93:
before 090; 94-116: before 122; 117-125: before 134; 126-145: before 165; 146-170: before 204; 171-179: before 227; 180-198: before 252; 199-211: before 280; 212-224: before 292). A new fixed row continues the table below, and a later prune folds it here.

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

Guards that cover them: `the_view_fills_every_text_placeholder`, `a_play_log_replays_…`,
`a_partial_pass_building_that_ran_in_full_is_not_starved`, `unpaid_upkeep_withholds_…`,
`forced_retirement_…`, `npm run unit`, e2e, and qa's *text*, *overflow*, *program frame*,
*input*, *card probe*, *story modal*, *contrast*, *second tab*, *assets*, *play log*,
*breakdown*, *hidden*, *unread*, *storage blocked*, *autoplayer*, *ending*, *Act 2* and *overlap* checks, contrast.mjs,
`an_unreadable_prior_action_is_listed_not_fatal`, `an_ideology_from_a_fresh_game_still_builds`.

New fixed rows go in a table here (the next is 242): `| # | Finding | Fix | Guard |`.

| # | Finding | Fix | Guard |
|---|---|---|---|
| 225 | Cortex plan chip "next X" named an entry the build can't take | The entry `fill` takes | `the_plan_names_the_entry_the_next_point_takes` |
| 226 | `<good> demand` read 0-1 beside Launch Pads' 80%: `> 50` never held, `50%` refused | Read as a percent, `%` optional (rules 104) | `telemetry_reads_the_new_gauges` |
| 227 | The clause editor's alert-level readout had no `%` (its clause has one) | Its unit from the reading | none |
| 228 | Earth Tech's "Upgrade reached" popup and the Timeline pins' "Opened" line showed 289's trimmed prose ("It goes with the timeline.") | Effect lines, then the prose | 292's `hunt.mjs` (popup) |
| 229 | Timeline view: Act 2's first run "Act 1–now" and Act 1's unseen gap drawn in Act 1's band (288) | Run 2's mark starts on 2120's day 1; Act 1's band ends with its run (rules 104, display) | `the_telescope_retires_act_1s_run_into_2120` |
| 230 | Run-length achievements showed "365 / 365" unearned a day | The day being run counts, as `days_survived` (rules 104) | `a_run_length_entry_is_earned_the_day_its_bar_fills` |
| 231 | The takeover strip: boredom without its daily rate (Act 1's plain number, 288), and dated "Year 1, day 32" over the status bar's "2120, day 32" | The rate; the status bar's date | qa *text* (strip date), 292's `hunt.mjs` |
| 232 | Achievements' rows of 6 scrolled sideways at 1280, the 5th and 6th cards cut | Three a row by the panel's width (container query) | none |
| 233 | Earth Tech node labels ran into the next ("Mass DriverMomentu…") | A gap in each slot | none |
| 234 | Faked italics: cheats' revealed Earth Tech names (Rajdhani has none) and ideology milestone ranks (Plex 600 italic) | Dotted underline; 400 italic | qa *assets* |
| 235 | Wording: Funnel "…sent this timeline, with Proving Grounds'"; "1 FREE POINTS"; "1 days"; a "Plan: 0 to take" chip; "cap tomorrow" under a full bar; the Cortex's "save a program in the Programs view first" | Finished, singular, hidden, "at the cap", "save a program as a loadout first" | none |
| 236 | Checker: effect items' sign colors; the takeover's lines framed; a funnel with no science; dates across forms | `audit.mjs`, `qa.mjs` | qa |
| 237 | `docs/rules/earth_tech.md` named only Rationalist as `earth_tech_gain_mult`'s source (Second Wave Broken too); Broad Front said "at row 5" for five upgrades reached | Doc line; "Five upgrades reached on every Earth Tech track by 2150." | none |
| 238 | Act 2's first run played on at Act 1's speed (10x, 200x) once the Telescope's scene closed; a new run starts at 1x (117) | Act 1's end resumes at 1x | none |
| 239 | A clicked Cortex node kept an unseen focus: Space bought a rank instead of pausing; an Earth Tech part's hover outlived its focus | A click doesn't focus; a held key adds once; blur clears | none |
| 240 | Stats breakdowns: an event's grant read "event" | "Events" | none |
| 241 | Wording: "over 0.6" demand (a percent everywhere else), "Ship 200 He-3 in one day" and three more achievement, row and goal lines | Content text | none |

## Deferred (Matt's decisions)

| Finding | Recommendation |
|---|---|
| The first visit always starts seed 0 | Random seed, as *Start a new career* |
| Speculator Analysis promises burst timing, targets and sizes; nothing shows them | Build the reveal, or rewrite the text |
| Stats shows internal modifier and overclock keys | Display names in content |
| Adversaries' dumps counted from the 50 kept lines | A per-run counter (a state change) |
| A save holds every action: ~40,000 actions outgrow localStorage | Record in the play log, or compress |
| At 10x a late wake runs two days per redraw and the frame skips a line (an e2e flake under load) | Frame from the days actually run |
| "Output at cap" beside its resource at 0: the stall is judged before production | A rules item for the balance work (Matt) |
| After a timeline ends, Blueprint Archive (and the Telescope) is offered again; funding it gives nothing new | Hide a project whose effects are all spent, or say so on its card |
| A Blocks number box being typed in keeps its draft on its row index: an instruction inserted above it (keyboard focus only) moves the draft to another line | Key the rows by a stable id |
| A refusal notice stays up until the next accepted action or its ×, across days and a retirement (seen 160 days on, under 089's since-removed Run) | Clear it at a run's end, or fade it after ~5 s |
| A program's tab light is red on a run's first day (and a scenario's start) before any day has run: "no steps ran", nothing wrong yet | No light (or a gray one) until the run's first day has played |
| A Buildings section keeps its header after its last card is sold (bonus copies of a building not yet unlocked) | Size sections by unlocked buildings only, as the ruling says |
| `playlog --human-models` is parsed and loaded but changes nothing | Remove it from `playlog` |
| The autoplayer's On/Off mashed saves one identical checkpoint per Off, pushing older ones out of the 10 kept | Skip a checkpoint at the newest one's tick |
| `playlog`/`vs-human` say the autoplayer "played to tick N+1" on a checkpoint's log | Print the logged handover tick |
| None of Matt's play logs (rules 45 and older) replays on this build, and `vs-human --skilled` (131) runs on none of them: a 130 build (`baseline.py`) has no `--skilled` (134) | Fine for `playlog`; for `--skilled`, play a fresh career on the current build |
| `run3_telescope`'s seeds all played one game (its run 3 drew no randomness: no pads), so its 6-seed search and held-out reads were one sample (204; now `telescope_run`, run 5 on its seed: unchecked) | Search it on one seed, or perturb the start per seed |
| A planner `fit=N` knob is ignored wherever stored strategies play (the run's strategy overwrites it) (204) | Refuse `fit` beside `strat`, or let the knob win |
| Key-beat banners cover controls (fold heads, program tabs, chart tabs, Space's Pause at 1280: qa's 20 *hidden* a pass); at 200x launches keep them up, a click dismisses (252) | Clicks pass through, no click-to-dismiss |
| Act 2 dates: Recent Activity, Retirement, Stats and the run summary say "Year 1, day 4", the status bar "2141, day 232" (252) | The calendar in Recent Activity first |
| Ideologies' intro says funding costs standing with the other two, Unity held too (252) | A line for Unity |
| Fringe Dividends and the credit record count in no best launch, trade credits, achievement or demand (252) | A rules item: count paid credits |
| Every ship takes its type's build days + 1: `keel_rate` floors (252) | Round up, or say so |
| The super timeline has no AEGIS (draft, 252) | Matt's design |
| The Telescope's completion card and Act 2's scene come over the wiped base (2120, Run 2, credits reset), not the run that finished it: Act 1's end keeps no backdrop (288) (292) | Keep the ended run's last day behind them, as a run summary does |
| Stats' Career after Act 1: "Longest run 1 day", "Best run credits 5,000", "Best run shipments 0" beside "Days played 2,802", "Shipments 42" (Act 1's run sets no record, 288) (292) | Label the bests "(Act 2 runs)", or name Act 1's run beside them |
| Events with no line under the title in the Events list: Speculators, Burnout, Cognitive Collapse Imminent (292) | A one-line `summary` each (Matt's text) |
## Won't fix

In [qa-wont-fix.md](qa-wont-fix.md).
