# 416: break on load failure, and `break`

Matt's Dec 20 rulings (break on load failure) and amendment #15805 (an explicit `break` line).
The rulings: [docs/rulings/programs-panels.md](../../../docs/rulings/programs-panels.md), *Breaks*.

## How it works

- **Engine (display only, play unchanged; revision 159 → 160 for the new line kind).** `break`
  (op `break`) is a free line, as a note is. Each pass over it is noted in `Today.breaks`. Each
  locked `load` line passed is noted in `Today.locked_loads`. Both are serde-skipped and equal
  to any other value, so saves and fingerprints never see them. `programs::loads_failed_today`
  lists the day's failed `load` lines. `load_failed_why` gives the reason: the line's lock, or
  `load_failure` (no saved program or talent setup of that name, lines the tab refuses, the
  Cortex not open). The view's 413 result for a failed load carries `why`.
- **wasm.** `advance_run(state, ticks, watch)`: with `watch = ""` (a jump, the autopilot, and
  so every sim and headless run) nothing changes. With `{"loads": null | [[program, line], ...]}`
  the chunk stops after a tick that passed a `break` (`break_at`). With `loads` set it also
  stops after a tick where a load line failed that is not among the pairs (`load_failed`, with
  `why`). Both are kept even on a tick that also stops the chunk for a quest change or a wave.
- **Page.** `runTicks` watches the clock's wakes only. The once-per-line memory is keyed on
  the run number, the falls and the tab's lines. `breakAt` pauses through `setSpeed(0)`, not
  the player-speed hooks, so a Text draft is not applied. It keeps a same-day modal from
  resuming play, sets the notice, and sets `store.programBreak`. App opens Programs on the
  tab once per break; while a space battle locks the view it waits for the battle to end.
  Blocks and Text frame the line as the current line while paused; a load's reason shows beside it.
- **Hands-off.** Speed and pause are the page's clock, never an engine action, so no speed
  change, pause or break can touch `program_touched`. Nothing needed fixing. A player speed
  change does apply a pending Text draft (391); that counts as an edit, but the edit is the
  draft's, not the speed change's.

## Browser check

`check.mjs` (run from `web/` with `HH_URL` set to a `vite preview`) starts from Act 2's
timeline-4 checkpoint. On day 0 it writes tab A as `load "nope" into B` / `break` / `idle`,
then checks:

- The load fails and the game pauses on Programs, the load line framed, the notice reading
  "Paused: load failed — no saved program named "nope".", and the marker still counting.
- On resume the `break` pauses ("Paused: break").
- The next pass breaks on the `break` again but not on the same failed load.
- Text mode frames the line.
- With the setting off, after a reload, a failing load plays on.

All steps passed (Dec 20); the log is `out/416_break_on_load_failure/check/log.txt`.
