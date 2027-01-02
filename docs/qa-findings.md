# QA findings

What bug hunts found in the playable game, and what became of each: **fixed** (with the
check that now guards it, where one could), **deferred** to Matt with a recommendation, or
**won't fix** with the reason. Read this before a hunt and never re-report an item on it.
The checker that finds most of these is `web/scripts/qa.mjs` ([web/QA.md](../web/QA.md)).

## Fixed

Rows 1-547 (bug hunts 007 to 570) are fixed, summarized here by kind so a hunt doesn't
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
- **Rows 496-535 (516, 552):** a project, a ship's last copies and a stalled bar on a short stock; prices, rates and
  strengths shown without a bonus that counts (the Receiver, the funnel, the Drydock's copies, the Mass Driver); the Mass
  Driver's states; breakdowns and Stats naming or leaving out a bonus; a paused talent's notice; a goal met while paused; the
  gap the arrival cuts short; two names alike; the fleet mix.
- **Rows 540-547 (570):** the battle's odds; the first day's rules for a counted run; `set speed` as its research lands;
  Busy Skies' bar; narrow Blocks rows and ship cards.

Guards that cover them: hh-core's tests, `npm run unit`, e2e, contrast.mjs, 398's `storage_check.mjs`, qa's checks (its header
lists them; `HH_NEW` adds *battle* and *rows*) and the hunts' `hunt.mjs` scripts ([web/QA-HUNTS.md](../web/QA-HUNTS.md)).

New fixed rows go in a table here (the next is 585): `| # | Finding | Fix | Guard |`.

| # | Finding | Fix | Guard |
|---|---|---|---|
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
| 570 | Importing programs while the game stood at a broken `load` line: the line lost its frame and its second run, and the notice stayed up (656) | The page tries an action without handing its state out; an import keeps the notice | `a_broken_line_outlives_probes_and_other_saves`; 656's hunt.mjs A |
| 571 | The Variables panel past 10 rows with a long name cut off each row's × and Add by up to 14 px (656) | Its scrollbar's room is kept | hunt.mjs D |
| 572 | Retirement, Recent Activity and the Timeline's pin named an Aerospace upgrade "Pick one" (656) | "Pick one: Heavy Lift or Launch pay +20%" | `the_retirement_page_tells_what_retiring_brings` |
| 573 | With uneven indents, typing an `else`'s colon moved a line that already read and gave it to another `if` (656) | It stays | `npm run unit` |
| 574 | The Variables panel's Now showed "-0" for a small negative, and its hover the rounded figure (656) | "0", and the value in full | `npm run unit` ("-0") |
| 575 | VERY HIGH demand, and the Library's Load asking to discard edits, in a bold the game doesn't ship, smeared by the browser (656) | 600, the boldest shipped | qa's *font not bundled* |
| 576 | qa called the forecast's red "+0.48" and a row's "needs 12 · cap 10" beside a scrollbar faults (656) | They are left out | `npm run qa` |
| 577 | The alert bar said "Alert 100%", and its card "10K of 10K", while Warn Earth still had some to add; so did the battle summary (668) | 99.9% and "9,999 of 10K" until it is full | `npm run unit`; 668's hunt.mjs F |
| 578 | A reserve's box shows "1,500" but dropped "2,500" typed the same way, with no word (668) | Commas between thousands are read | `npm run unit`; hunt.mjs C |
| 579 | At 1280 wide, with processors held by CIPHER, the processor + fell to a line below its − (668) | The two stay side by side | hunt.mjs A |
| 580 | The click that fixes `50k load pads` (its `x` forgotten) made it `50x load pads` (668) | A short number is no misspelled word | `no_word_is_offered_that_is_unmet_or_unsure` |
| 581 | Loading by hand the talents already loaded, saved under a second name, ended the hands-free run and timeline (668) | The name alone is no change (revision 298) | `loading_the_same_talents_again_is_nothing_done_by_hand` |
| 582 | Blocks: `1k%` typed in an Amount box put a raw "bad action JSON" in the notice (668) | It reverts | hunt.mjs H |
| 583 | CIPHER's card said "He holds 80% of all your processors" over a bar reading 0 of 1, since he always leaves 2 (668) | "His share is 80% …" | hunt.mjs G |

Also fixed, row 584 (668), wording: the Reserve panel's hover said everything but projects and loading can take a reserve, though CIPHER's Autopay keeps it; "Processors takes no reserve"; chorus.md said an `if` on an unseen project is locked, where 472 rules it reads false.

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
