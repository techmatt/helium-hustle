# QA findings: won't fix

Split from [qa-findings.md](qa-findings.md): what bug hunts found and left as it is, each with
the reason. qa prints its known slow frames tagged `[known: won't fix]`. Read it with the
findings list before a hunt, and never re-report an item on it.

| Finding | Why |
|---|---|
| Sell All's native `confirm()` lets game time run while it is open, then plays it before the sells | The clock catches up on wall time by design (as for a background tab); the sells land between the right ticks and a run that ended is refused with a notice |
| Opening the Cortex takes one 300-400 ms frame (the whole wheel), closing it 570-630 ms under qa's load (122, the mock; 223's real view not re-measured) | Once an open; qa's `cortexProbe` reads it uncounted |
| Starting a debug scenario takes a 0.3-1.3 s frame | Developer section only: a new game built and its first view drawn |
| The autopilot's Everything from scenario story_acts never reaches the ending | Debug only: a display scenario whose quests are marked done with no game behind them |
| The first panel opened after Story takes a 100-160 ms frame (likely the act bands' decoding) | Once a visit, under the 250 ms bar on a quiet box; `<img decoding="async">` bands if it grows |
| The debug autopilot's *Everything* ended on a 1.3-1.4 s frame when it still reached the ending (~28,000 days in ~12 s); it now stops at Earth's Armada (258), and qa still tags a slow frame there as known | Debug only: its last chunk and the ending drawn at once |
| A held project −/+ keeps stepping when the pointer drifts off it (122) | Captured on purpose, so a reflow can't end the hold; release ends it, and it stops at 0 or the cap |
| A Nationalist rank lost to Fund's cross penalty shrinks the Dome's cap, which can retire the run (134) | The rule: the Dome's cap follows the rank, and a cap below boredom retires |
| A debug scenario's start notice, cleared by the first action, moves the panel up ~150 px under the pointer | Debug only; a real refusal notice is the deferred row above |
| With the cheats toolbar at 1280 the retire hover still ends "retire now: back online 2…" (280) | Debug only, the bar's wording a 243 default; a player's bar shows it whole (row 216) |
| A ~250-300 ms frame as the arrival battle opens (322) | Not page code (329): long-animation-frame shows ~15 ms of script, no blocking and no fallback glyph; the rest is headless Chrome's GPU raster. Recheck on a real GPU if a player sees it |
| Skip ends the arrival battle with one ~270-420 ms frame (341, under qa's load) | The rest of the wave run in one step after a click (338's `skip_to`, 0.3 s against 1.6 s a frame at a time); qa reads it apart, tagged known |
| A Cortex draft stays open after a Resume shorter than a day (mashed pause/resume), though its chip says "when you resume" (381) | The rule commits it on the next day played (cortex.md, *Draft*); the chip is right once a day runs |
| Restart in Text with an unapplied edit restarts the saved program, the edit kept unsaved (381) | The editor says "Unsaved: Apply, change the game speed, or leave the view, to save" (running; paused, an edit applies itself, 391); Restart is the engine's program's |
| A tab loaded from a Library program stays saved after that program is overwritten or deleted, so a `load` line can replace lines kept nowhere else (399) | 395's rule: unsaved means differing from what was last loaded or saved; the player discarded the copy |
| Text mode keeps an edited draft over a program changed by a `load` line or a loaded game ("changed outside the editor: Apply replaces it") (399) | The editor's rule (it says so on screen); only the Library's manual Load replaces a draft (399's default) |
| Fringe Institute's own Earth Tech shows under *Other income* on the Earth Tech view, though it goes only to Fringe (446) | Matt (Dec 22; 448): it stays there; its hover says where it goes |
| A talent plan saved before 449 can keep an entry the new tree has no place for: the Cortex reads "Plan: 1 to take" and never takes it (458) | No compatibility code for old saves; a respec clears it |
| Timeline pins kept from before a rename show the raw id (458) | Old saves only; unpin it |
| A run saved before revision 194 shows its speculator lines in Recent Activity as bare names (493) | Old saves only; the lines go when that run ends |
| Sandbox freezes boredom, yet The Lunar Frontier's one-time relief still lowers it (552) | A cheats-only mode; the relief comes once a career, and would be lost otherwise |
| The Startup hovers say the program loads "at the start of every run", though Program A's unsaved edits hold it back (552) | Text rule 19: a general line doesn't list its exceptions; the tab's yellow light gives the reason |
| Overclock Boost bought while paused, with uses past +30%: the breakdown's note says ×1.5 for a day played at ×1.3, until the next day (584) | One day, once a run; a right note needs the day's own factor saved |
| A program light can name an `if` as false on a day whose own row says something else, once in 400 random games of 30 days (584) | Both are true of that day; no player would set them side by side |
| *Check replay*, and the debug autopilot as it reaches Act 1's end, each take one 360-470 ms frame, on a quiet box too (584; qa still counts them) | Developer section only: the whole record replayed, or a chunk of days, in one go |
