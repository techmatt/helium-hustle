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

- **Rows 1-351:** [qa-findings-older.md](qa-findings-older.md).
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

New fixed rows go in a table here (the next is 570): `| # | Finding | Fix | Guard |`.

| # | Finding | Fix | Guard |
|---|---|---|---|
| 496 | With a resource short, a project's last credits took weeks or never came, while its card said days | Shared by rate, at most what is owed (revision 218) | `a_project_on_a_short_stock_finishes_when_its_card_says` |
| 497 | A ship finished by `up to N` took a full day's excess over its most a day | The day's take counts | `the_day_the_last_completes_…` |
| 498 | The Microwave Receiver's card and Stats said 80 for 80 when Buy Energy paid more | As paid now | `buy_energy_opens_…` |
| 499 | A Mass Driver with no segment working said "Launches today"; one without storage, "needs energy" | Its own states | `no_cargo_stops_…`; 516's hunt.mjs D |
| 500 | A breakdown named a faction rank over bought goods or flat Insight | Only over what it moved | `a_breakdown_names_the_rank_…` |
| 501 | Big Launch's goal left out that speculators count | "after the speculators' cut" | none |
| 502 | Stats' wave size left out a talent; one row for every overclock run | The real size; one row a category | `talents_and_the_dossier_…`, `stats_adds_up_…` |
| 503 | `max` on a closed project gave a rate | Why it has none | `max_on_a_closed_project_…` |
| 512 | The `buy <resource>` card said no room means no buy; Buy Energy does buy | "When your storage is full" | none |
| 522 | Earth Tech said the funnel sends science "one for one" while a bonus made it ×1.1, named nowhere there | The page names each bonus | `the_view_names_what_multiplies_…`; 516's hunt.mjs H |
| 523 | A talent taken while paused "starts once a point is free" with points free; its notice stayed after | Says "when you resume", then goes | `a_paused_draft_grants_nothing_…`; hunt.mjs H |
| 524 | "Recalibration" cut off on Earth Tech at 1280 | Tighter letters | hunt.mjs E |
| 525 | Society's Earth Tech a day left out what a talent adds with each Fund | In the rate, by name | `the_fund_talents_earth_tech_…` |
| 513 | A stalled project said "Done in 324M days" over the crumb the buildings' rounding leaves | A take that reads 0% is none | `a_crumb_of_a_stock_…` |
| 528 | A goal met while paused was lost if the player retired before another day ran | Checked once more at the retirement (revision 220) | `a_goal_met_while_paused_…` |
| 529 | "Rapid Cycling … requires Rapid Cycling", the second its Earth Tech row | "(Earth Tech)" after the row's name | `an_earth_tech_row_of_the_same_name_…` |
| 530 | A gap the arrival cut short still faded ideology by the full gap | By the days that pass (revision 220) | `a_gap_the_arrival_cuts_short_…` |
| 531 | The mix strip read "Fleet mix 100%" beside "short of Aerospace" | At most 99% while a color is short; since 555 the strip shows strengths, the summary the percent | `npm run unit` (`mixPercent`) |
| 532 | Space said "Earth Tech opens more" ship types with all six open | Only while a row can open one | `space_offers_more_ship_types_only_while_there_are_some` |
| 533 | A 2nd or later Orbital Drydock's popup said "Now: Shipyard output is 5% higher" when it was 10% or more; its card read as a total too (the Science Institute Grant alike) | The popup sums the copies; the card says "Each completion:" | 552's hunt.mjs H |
| 534 | "What would help" promised shipyard output "with every Earth Tech row … all timeline" but counts only the rows not reached | It says so | none |
| 535 | A Mass Driver's card showed 100 energy a launch, not naming Rapid Cycling | The hover names it | `rapid_cycling_halves_…` |
| 540 | The battle odds read "more than a 95% chance" for 20 Tenders, who won 1 of 16 (552) | No percent: strength by color, and strength left after a wave in words (555, revision 243) | 555's chain.py, check.mjs |
| 541 | On a run's first day, loading a saved program into Program B to E stopped the run counting for Letting Go and The Base Runs Itself once Program A was edited: "your startup program didn't load" (570) | Only a load into Program A settles it (revision 251) | `a_load_into_program_b_leaves_a_counting_run_alone` |
| 542 | Busy Skies' bar asked for 112 while Space showed wave 1 at 111 (570) | Both to the nearest whole | `fleet_strength_sums_…` |
| 543 | A `set speed 200x` line that ran in the same redraw as its research played on at the old speed (570) | The line's speed is set as the engine ran it | 570's hunt.mjs, step G |
| 544 | `COUNT x load pads above N` with COUNT at 0 said nothing was over the reserve (570) | "Nothing to do" | none |
| 545 | In Blocks at 1280 an indented `load pads … above` row cut off its "above" box (570) | The good's list shrinks first | 570's hunt.mjs, step A |
| 546 | In Blocks at 1280 a locked `load pads … above` row cut "locked" to its dot (570) | A locked row's bar, never filling, leaves its room | 570's hunt.mjs, step H |
| 547 | A ship's card at 1920 showed "9,120 /" for "9,120 / 15.3K": the bar was too narrow, more so on a rate paid short (570) | Smaller figures, a least width for the bar, the short rate on two lines | the same |
| 548 | On a run's first day, saving Program A's edits over the startup program they held back left the run not counting for Letting Go and The Base Runs Itself, and the quest asked for a Startup mark already there (570) | Any first-day step that leaves Program A holding it counts; the quest names one that works (573, revision 252) | `any_first_day_step_…`, `the_first_day_step_named_…` |
| 549 | "Goal:" and "Reward:" (578) asked for a weight of Plex Sans the game doesn't ship, so the browser smeared one | 600, the boldest shipped | qa's *font not bundled* |
| 550 | A line passed over read "the  on line 6 passed over it" once the `if` above it was changed to another instruction (581) | The reason goes with the line that gave it | `random_programs_say_one_whole_reason` |
| 551 | qa's last autopilot, started under an open quest popup, was refused, and the pass "never reached the ending" | qa reads the popup first | qa's *ending* |
| 552 | Meditation Gardens switched on, dreamed with and switched off by three programs in one day gave full relief for no energy (584) | They help by the energy they were paid (587, revision 257) | `on_dream_off_loses_a_tenth_of_the_effect_a_day` |
| 553 | `GOAL = PLANS[COUNT]` with COUNT at the lowest number a variable holds (repeated `* 10` gets there) crashed the engine: the day, the page, the hover (617) | The line fails, no such entry | `a_key_as_far_as_a_number_goes_is_no_entry` |
| 554 | A battle paused, then the page reloaded, came back running, the calendar after it (617) | A paused battle stays paused | 617's hunt.mjs, step E |
| 555 | The click that fixes `RESERVE x load pads 5` dropped "RESERVE x": one run in place of several (617) | The count stays as typed | `an_error_that_gives_the_exact_line_is_a_click` |
| 556 | "Nothing sets GOAL to "b"" (and a click to change it) over a right line, when the saved program that sets it is open in a tab with unsaved edits (617) | The saved lines count too | `a_saved_program_under_edit_still_gives_its_texts` |
| 557 | `if foo demand > 60%` said "foo demand is not a percent" (617) | No reading or resource "foo" | `an_unknown_reading_is_named_with_or_without_a_percent` |
| 558 | qa stopped at 603's pictures of the nav and called four by-design cuts and lines faults (617) | They are left out | `npm run qa` |
| 559 | A note under an `if` on a variable not declared yet lost its indent, so once the variable was declared the lines under it stayed red (617's deferred row; 619) | The note keeps it, as red lines do | `a_note_keeps_its_indent_until_its_block_reads` |
| 560 | With a game open in each of two tabs, a refresh of the first opened the other's slot (638) | A refresh stays in the tab's own slot | `pageLoads.mjs`; 638's hunt.mjs C |
| 561 | A quest's, a run's or an autosave checkpoint the browser had no room for was dropped with no word (638) | The notice line says so | `saves.mjs`; hunt.mjs D |
| 562 | Import everything in a browser without the checkpoint store dropped the backup's checkpoints and the game in play, saying nothing (638) | It replaces nothing and says so | `saves.mjs` |
| 563 | No Continue on the splash screen when the slot last played held a game this build can't read, though another slot held one (638) | Continue offers that one | none |
| 564 | A saved program renamed while the game stood at a broken line: the line lost its frame, and stopped the game again on resume (638) | A rename is no edit there either | hunt.mjs F |
| 565 | With a rename box open, a press on another row's button only kept the name (638) | The name is kept on the press's click | hunt.mjs F |

Also fixed, rows 566-569 (638), wording and rare cases: the mode cards' names over each other in a phone-width window;
"1 scouts came in 1 flight"; a saved program `foo.` sharing `foo`'s file on disk; Your Own Warships popping up twice
when the run ends the day after it, with seen popups not hidden.

Also fixed, rows 536-539 (552), wording and rare cases: an endless wave "until your fleet was gone" with ships left;
Aerospace's description naming ship tech; "0 ship points" for a retirement's last 1 or 2 credits, and "1 credits";
"Propellant" under its icon on a ship card.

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
