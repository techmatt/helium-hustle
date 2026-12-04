# QA findings

What bug hunts found in the playable game, and what became of each: **fixed** (with the
check that now guards it, where one could), **deferred** to Matt with a recommendation, or
**won't fix** with the reason. Read this before a hunt and never re-report an item on it.
The checker that finds most of these is `web/scripts/qa.mjs` ([web/TESTING.md](../web/TESTING.md),
*QA checker*).

## Fixed

Rows 1-179 (bug hunts 007 to 204) are fixed, summarized here by kind so a hunt doesn't
re-report them; the full rows are in git history (rows 1-77: this file before 032; 78-93:
before 090; 94-116: before 122; 117-125: before 134; 126-145: before 165; 146-170: before 204; 171-179: before 227). A new fixed row continues the table below, and a later prune folds it here.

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

Guards that cover them: `the_view_fills_every_text_placeholder`, `a_play_log_replays_…`,
`a_partial_pass_building_that_ran_in_full_is_not_starved`, `unpaid_upkeep_withholds_…`,
`forced_retirement_…`, `npm run unit`, e2e, and qa's *text*, *overflow*, *program frame*,
*input*, *card probe*, *story modal*, *contrast*, *second tab*, *assets*, *play log*,
*breakdown*, *hidden*, *unread*, *storage blocked*, *autoplayer* and *ending* checks, contrast.mjs,
`an_unreadable_prior_action_is_listed_not_fatal`, `an_ideology_from_a_fresh_game_still_builds`.

New fixed rows go in a table here (the next is 192): `| # | Finding | Fix | Guard |`.

| # | Finding | Fix | Guard |
|---|---|---|---|
| 180 | Act 2: a scout wave, an escape or an Earth Tech upgrade in a retirement's gap never showed in Recent Activity (noted into the ended run's feed) | It opens the new run's feed, dated day 0 | `a_wave_in_the_gap_opens_the_new_runs_feed` |
| 181 | A double-click's second click (the arrival's Continue, the fall's last page) or a click as a run summary came up could close the timeline or run summary unread | Both Continues ignore a click 0.5 s after the screen moved | 227's `odd_act2.mjs` |
| 182 | Earth Tech's "Upgrade reached" popup drew over every modal | Under them | none |
| 183 | The Cortex kept the last opening's line ("Respec queued…") after it was done or moot | Each opening starts on the hint | none |
| 184 | The Cortex's Next tooltip named the step as the total ("at 1,000 Insight" with 1,500 held) | "…1,000 more than the last" | none |
| 185 | Replaying First Contact from Story's Scenes jumped to the Space screen | A replay ends where it was played from | none |
| 186 | Faked weights in Earth Tech (names, Pick one, cards) and the battle's wave title | Bundled ones | qa *assets* |
| 187 | At 1280 the Ideology section's scores were cut ("−1,360 / −1,800") | Rank and multiplier wrap first | qa *overflow* |
| 188 | "(0.0 years)" in the arrival's last 18 days, "teleports away in 1 years", "after 0 years" | Days under a year (`span`) | `npm run unit` |
| 189 | Earth Tech card's "Placeholder: numbers" under 4.5:1 in both themes | Darker / lighter | qa *contrast* |
| 190 | Cheats on at 1280: "Click through" past the window's edge, the boredom label cut (204's deferred row) | Under 1600 px: narrower rates, the selects' words dropped | qa *overflow* |
| 191 | qa: no pass reached the ending since 216 (2.11 Silenced can't be met), no Act 2 coverage. e2e: Space as an Act 1 tile, the fast-speeds cheat as Accelerated Scheduling. Two "Timeline" tiles with cheats on | qa stops at that wall, plays Act 2; e2e fixed; "Timeline mock" | qa, e2e |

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
| After a timeline ends, Blueprint Archive (and Conditional Logic, the Telescope) is offered again; funding it gives nothing new | Hide a project whose effects are all spent, or say so on its card |
| A Blocks number box being typed in keeps its draft on its row index: an instruction inserted above it (keyboard focus only) moves the draft to another line | Key the rows by a stable id |
| The debug autopilot's Everything plays its whole budget (~8 minutes, 50+ timelines) against 2.11 Silenced, which no battle can meet yet (227; qa stops it there) | Stop it in the page after a stall, as Set current quest does |
| A refusal notice stays up until the next accepted action or its ×, across days and a retirement (seen 160 days on, under 089's since-removed Run) | Clear it at a run's end, or fade it after ~5 s |
| A program's tab light is red on a run's first day (and a scenario's start) before any day has run: "no steps ran", nothing wrong yet | No light (or a gray one) until the run's first day has played |
| A Buildings section keeps its header after its last card is sold (bonus copies of a building not yet unlocked) | Size sections by unlocked buildings only, as the ruling says |
| `playlog --human-models` is parsed and loaded but changes nothing | Remove it from `playlog` |
| The autoplayer's On/Off mashed saves one identical checkpoint per Off, pushing older ones out of the 10 kept | Skip a checkpoint at the newest one's tick |
| `playlog`/`vs-human` say the autoplayer "played to tick N+1" on a checkpoint's log | Print the logged handover tick |
| None of Matt's play logs (rules 45 and older) replays on this build, and `vs-human --skilled` (131) runs on none of them: a 130 build (`baseline.py`) has no `--skilled` (134) | Fine for `playlog`; for `--skilled`, play a fresh career on the current build |
| A forced retirement under five years before the arrival skips its run summary (the gap stops on the arrival's eve and the same tick falls); a hand one shows it (227's `odd_act2.mjs` E) | Keep the run's record through the fall and show its summary first (my pick); or stop the gap a day earlier (a rules change) |
| Timeline 1's credit and investment records count Act 1's runs (the career's lifetime totals, never reset at the reveal), so a later timeline, starting from 0, can hardly beat them (227) (Matt's call) | Count from the reveal, if "one timeline" means Act 2's calendar |
| Bulk Orders' start-of-run grant counts as credits earned (best run, credit quests, the timeline record); starting credits don't (227) (Matt's call) | Grant it as starting credits are, if the placeholder talent stays |
| On the arrival's eve every per-day rate reads 0 (the view takes the fall for a retirement); Earth Tech's rates are the last played day's: 0 on a run's first day, and a funnel step while paused shows none (227) | Read the fall from `saga.ended`; project the funnel |
| A jump or a background tab's catch-up past 2160 shows First Contact's slides only after the whole chunk, years on (`advance_run` doesn't stop at a wave or a year scene) (227) | Stop a chunk at a scene trigger, as at a fall |
| The status bar counts years within the run ("Year 3, day 40") while the calendar strip says 2134 (227) (Matt's call) | The calendar year in Act 2 |
| `run3_telescope`'s seeds all play one game (its run 3 draws no randomness: no pads), so its 6-seed search and held-out reads are one sample (204) | Search it on one seed, or perturb the start per seed |
| A planner `fit=N` knob is ignored wherever stored strategies play (the run's strategy overwrites it) (204) | Refuse `fit` beside `strat`, or let the knob win |

## Won't fix

| Finding | Why |
|---|---|
| Sell All's native `confirm()` lets game time run while it is open, then plays it before the sells | The clock catches up on wall time by design (as for a background tab); the sells land between the right ticks and a run that ended is refused with a notice |
| Opening the Cortex takes one 300-400 ms frame (the whole wheel drawn at once), and closing it one of 570-630 ms under qa's load (122, on the mock; 52 ms or less on a quiet box; the real view, 223, draws the same wheel, not re-measured) | Once an open; qa's `cortexProbe` (scenario `cortex`) reads it uncounted |
| Starting a debug scenario takes a 0.3-1.3 s frame | Debug menu only: a new game built and its first view drawn |
| The autopilot's Everything from scenario story_acts never reaches the ending | Debug only: a display scenario whose quests are marked done with no game behind them |
| The first panel opened after Story takes a 100-160 ms frame (qa: "before panel-achievements"; later switches 20-30 ms): likely the act bands, CSS backgrounds, decoding on the main thread | Once a visit, under the 250 ms bar on a quiet box (300-520 ms under qa's load); `<img decoding="async">` bands if it grows |
| The debug autopilot's *Everything* ends on a 1.3-1.4 s frame (~28,000 days in ~12 s) | Debug only: its last chunk and the ending drawn at once |
| Silicon Valley wants 1,000 circuits on hand; the cap is 10 + 20 per Storage Depot (about 50 depots) | Placeholder content, Matt's call in 068 |
| Boredom phases 3 to 5 say "Dream effectiveness reduced to 20%/15%/10%"; Dream is flat | Placeholder content, Matt's call in 068 |
| A first note ("needs …") on a program line grows that line once | Matt's call in 068: the row is kept on purpose, so a note coming and going day to day moves no line below it |
| A held project −/+ keeps stepping when the pointer drifts off it (122) | Captured on purpose, so a reflow can't end the hold; release ends it, and it stops at 0 or the cap |
| A tagged building's price is `cost × scaling^n × floor(1/m)`, then rounded: rarely a unit off the exact `÷m` (2 of ~1,300 rank and count pairs; 134) | The one floor rule in `Fx` (docs/rules/README.md, *Numbers*); shown is what's charged |
| A Nationalist rank lost to Fund's cross penalty shrinks the Dome's cap, which can retire the run (134) | The rule: the cap is ×m and a cap below boredom retires |
| A debug scenario's start notice, cleared by the first action, moves the panel up ~150 px under the pointer | Debug only; a real refusal notice is the deferred row above |
