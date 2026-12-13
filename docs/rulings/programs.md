# Rulings: programs

Part of Matt's standing rulings ([index](../rulings.md): what **locked** and **default** mean).
The rules as implemented: [rules/programs.md](../rules/programs.md). The Programs view, its
editors, gutter, instructions panel and program tabs: [programs-editor.md](programs-editor.md).

- **One flat program template (2026-11-20).** Every line is `<verb> <target> [amount]`: the
  target slot is typed by the verb, the amount `N`, `up to N` or `all`. No labels or
  jumps (variables: Matt, Dec 10, 328, [programs-editor.md](programs-editor.md)); a new capability is a new verb or reading, never new grammar (`else`,
  below, `%` in conditions, 293, and `while` with nested blocks, 311, are Matt's additions); per-target
  commands (Buy X, Fund X) are one verb with a target. Conditions stay
  `<reading> <op> <number>` with one optional `and` / `or`; the right side is
  a number or (328) a variable. **Symbols (2026-11-23):** `op` is `>`, `<`, `>=` or `<=` (and `=`, Matt,
  2026-12-07; 293); the words
  above / below are gone everywhere (text, block view, docs, loadouts); state stores the
  comparison, so saved programs keep working. Pads are addressed only by good. Every line is open wherever program logic
  is, but `if` and Bootstrap's lines, each with its own unlock (*Program logic unlocks* and
  *Bootstrap*, below). No `wait until`
  (2026-11-22): programs run every day, so `if` covers it. *Defaults (037):* the pad verbs run
  the Launch / Load commands' rows; `retire` retires at the day's end like the button.
- **`else` (2026-11-23).** At its `if`'s depth: an `else` line directly follows an `if`'s
  body (or the `if` itself, with an empty body), and its own indented lines are its body. No
  `else if` (an `if` indented under the `else` says it; nesting since 311, below). The `if` keeps its one step and decides both branches: true runs the
  if-body and jumps past the else-body; false jumps to the else-body. The `else` line costs no
  step (like a note), so watching a program still shows one decision per `if`. Open whenever
  `if` is (no unlock of its own); a locked `if` passes over its else-body too.
- **`while` (Matt, 2026-12-09; 311).** So programs say "do this until that" instead of tuned
  repeat counts. `while <condition>` is a block like `if` (same indentation, same conditions;
  it may hold several lines, `if`/`else` and other blocks too). Reached: false, past the
  block; inside, after each instruction the condition is checked again: false, the pointer
  goes to the line after the block; still true at the body's end, back to the body's first
  line. An `Nx` line inside checks after each repetition, not after all N; a line that fails
  or is done still takes its step. A loop that never ends is the player's to fix; the
  program's status light shows it is looping. Opens with Conditional Logic, like `if`/`else`.
  *Defaults (311's staging, unanswered):* blocks nest in any body (`if` in `if`, `while` in
  `while`) to any depth, the line count the only bound; the `while` line costs one step when
  the pointer reaches it, like `if`, and going round to the body's first line is free; an
  empty body waits (true: the pointer stays on the `while`, a step each); no `else` after a
  `while`; the light keeps judging steps by its color, with a ↻ and `looping: while <cond>
  (line N)` in its hover on any day a body went round or waited; lines store `"depth": N` (a saved
  `"indented": true` reads as depth 1). A program's processors share its one pointer, so a
  `while` plays the same on one processor or several.
- **The program language unlocks early (2026-11-23).** It opens mostly during Act 1
  (instructions, readings and features may still open there through quests, research or
  projects). Later progression adds little: Process Telemetry's readings (Act 2) and
  Bootstrap's lines (Fringe row 4 since 295, below); a loadout using a line not open yet keeps it
  as a locked line. The `if` step cost exists so a player can watch a program run line by
  line.
- **Verbs are safe to loop (Matt, 2026-12-07; 293).** A program loops, so a line whose goal
  already holds is *done* (its step, nothing else), as `research X` is. `load <saved
  program> into <tab>` is done when the tab already holds exactly that saved program's lines,
  the pointer left alone; a hand-edited tab differs, so `load` restores the saved version
  from the top. **`run <building> <N | all>` replaces `pause` and `resume`**, which go
  everywhere (language, editors, docs, sim loadouts): it sets how many run, exactly N, or all
  owned when N is more; `run X 0` stops them; the same buildings `pause` took. Text still
  reads the command `Run Simulations`.
- **New lines (Matt, 2026-12-07; 293),** open with normal programming: `set mass driver
  <good>`, the good the Mass Driver carries; `=` beside `>`, `<`, `>=`, `<=`.
- **Bootstrap (Matt, 2026-12-07; 293; placeholder name).** A `forever` project at Fringe row
  4 since 295 ([earth-tech-grid.md](earth-tech-grid.md)) unlocks for the career: **the startup
  program**, one saved program the player marks, loaded into the first tab at the start of
  every run (after a retirement, a fall or a won timeline alike), costing its processor like
  any program, no free steps; the **readings** run day, run number (in the timeline) and
  timeline number, and on these three only `%` (`if timeline % 4 = 1`; after `%` a number
  or, 328, a variable); `focus <track>` (ticks that Earth Tech track, unticks the rest); `pick
  <option>` (takes that part of a "Pick one" row; a row not reached does nothing and the
  program moves on; a row already picked, either part, is done; a pick still holds for the
  timeline); `send science <N>%` (the funnel in the slider's steps; the slider stays); `load
  cortex <saved program>` (switches to the Cortex setup saved with it, with 290's
  auto-spending; done when that setup is already the plan followed). Before Bootstrap these
  are locked lines as today: kept, amber, skipped free. The startup program replaces the
  Meta panel and its reset plan, deleted. *Defaults (293):* run day is not Bootstrap's
  (Conditional Logic's since 295), Bootstrap adds run number, timeline and `%` on all three; `pick` names the
  part by name or id, the row inferred; the startup program is a library slot (renaming it
  keeps the mark, deleting it clears it); Bootstrap costs half row 9's project.
- **Every line costs a step (2026-11-22, 064; replaces 2026-11-20's free `if`).** Each line
  that runs takes one processor step, so play is easy to follow at 1×. A line with nothing to
  do (`research X` once researched, `run X N` with N already running, `set pads` already at N,
  `launch pads` with no pad ready, `build X up to N` with N owned) still takes its step, and
  nothing else: no resources, no boredom. An `if` takes its step too, costs nothing else and
  can't fail; a false `if` skips its whole body at once, however long. Notes and locked lines
  are free. *Default (038):* `load pads` is done when no pad of the good would take cargo.
- **Editing never moves the pointer (Matt, 2026-11-28; 140).** Only Reset and loading a
  program restart it. A row's count changed keeps the pointer and the row's progress (2 of
  x3 raised to x4 goes on at 3 of 4); lowered to or below what's done, the pointer moves to
  the next row. A row inserted or deleted above the pointer shifts it with its row; the
  current row deleted, it moves to the row taking its place, fresh; a reorder keeps it on the
  same instruction. *Default (140):* the current row's instruction changed in place keeps the
  pointer there with no runs done. Engine: `edit_program` (docs/rules/programs.md).
- **Locked lines (2026-11-22, 064; replaces 063's "fails and advances").** A line for
  something not unlocked this run (program logic, `if`, a reading's research, Bootstrap, a command,
  building, research item or project) is kept (loaded, pasted or set) and skipped for free,
  like a note; a locked `if` skips its body free too. The amber status stays (both modes).
- **Program logic unlocks (2026-11-21).** `if` is not available from the start: a cheap
  global project offered from Friends in High Places' start (2026-11-26; and from the first
  retirement, which since 288 is Act 1's end) unlocks it. **Lifetime unlocks (Matt, Dec 6; 278, replacing 2026-11-24's timeline-long
  `if`):** Conditional Logic and every other unlock that adds program syntax or readings,
  once bought, stay for good across runs and timelines, like the time control: Conditional
  Logic is a `forever` project, Process Telemetry's readings a career flag, Bootstrap a
  `forever` project (293).
- **Commands run only as program lines (2026-11-25).** No command is runnable by clicking:
  there is no Run button and no by-hand action. From day 1 the right column's program, every
  "Add to Program" button and the loadout Save/Load buttons are there, as are processors
  (the Processors row). 1.1's hint (mechanics text, never its story: story-ui.md,
  *Quest mechanics text*) names Add to Program on Sell Cloud Compute as the way to earn credits. A player can play Act 1 up to the first Research Lab with the right
  column's program alone (add, drag to reorder, remove, −/+ counts; logic lines from its
  own add row once they open).
- **No partial purchases (Matt, 2026-11-25; 119).** Every command needs its full cost for
  each execution, or that execution doesn't happen (a red dot naming what's short; its step
  still spent); repeat counts are per execution; a buy whose output would overflow its cap
  doesn't run, judged as the line runs (held + output > cap: Buy Power near the energy cap
  is skipped even if upkeep would drain it later), for every command with a capped product;
  loading pads still tops up partially (not a purchase); fractions from production rates
  stay.
- **Programming (2026-11-25, replacing 2026-11-24's).** **Programming** is a research-view
  item (placeholder price), on sale from quest 1.6 Friends in High Places' start on (Matt, 2026-11-26); not a quest
  task. Buying it is permanent: a career flag (`programming`) that survives retirement and
  a timeline's end, like `swarm_revealed`; once bought it never shows again. It hides only
  the Programs nav tile and its view (Text | Blocks, the all-instructions panel); the
  program rules are unchanged. Saves already past it get the flag on load
  ([architecture.md](../architecture.md#records-and-saves)). Sim players and the golden script never buy it (nothing they use is
  gated). The price takes the Archives' discounts like any research (ideology ranks no longer
  touch research prices, [rules/research.md](../rules/research.md)).
- **Program loadouts (2026-11-20).** Each program has save / load buttons (Matt, Dec 12; 344:
  in the Programs view's Library panel, the right column an Editor link; the library also kept
  in browser storage, across new games and loads, for now: [ui/programs.md](../ui/programs.md)).
  A saved program goes into a library that persists across retirements (career state), so a player keeps
  programs for different stages and loads one into any program tab. Programs still empty on
  retirement; loading is how they come back. *Defaults (035):* a fixed slot count and display-name
  length (`programs.library_slots`, `loadout_name_max`), loading leaves processors as assigned; the buttons are open from run 1.
- **Programs persist (2026-11-22).** A player's programs carry over across runs (a saved
  library); built as the loadout library (*Program loadouts*, above).
- **"Add to Program" (2026-11-22)**, not "Add to Program 1": the active program is implied.
- **`fund <project>` (2026-11-20).** A `fund <project> [amount]` verb funding a project the
  way the Projects panel does; it may be switched off later, one config change
  (`fund_verb`). *Defaults (039):* `fund P N` sets N a day on every cost of P (rules in
  programs.md); JSON verb `fund`, so a later `fund <axis>` can share it.
- **Readings (2026-11-22).** One reading per thing, only what the player has
  unlocked ([rules/programs.md](../rules/programs.md)). A capped
  reading's number box has a % / amount unit toggle, no new entries; Days since a purchase
  (and Energy per day until 295, below) is research-unlocked (Process Telemetry, 062's pick; Matt, 2026-12-07;
  289: shown once quest 2.2 completes, and its text lists no gauge, as gauges get added over
  time: the program editor's instruction filter names what exists, 334). **A draft set (Matt,
  Dec 7; 290)** joins them under Process Telemetry: every resource's day's rate, building
  counts and run day (Conditional Logic's since 295, below), year, years to the arrival, alert level, ideology ranks, demand (once
  shown) and speculators, plus `research cheapest`
  ([rules/programs-readings.md](../rules/programs-readings.md)). *(defaults, 290)* Years to
  the arrival is fractional calendar years, 0 once arrived, nothing before the calendar
  exists; "on sale" is shown, not bought, prerequisite held; cheapest by science alone, an
  item with other costs counting only when all of them can be paid.
  **Basic gauges (Matt, Dec 8; 295).** A resource's day's rate, run day and a building's
  count owned open with Conditional Logic, not Process Telemetry, without overloading a new
  player: only what the player has met (rates for visible resources, counts for buildings
  owned this career), and in Blocks the rates are one entry and the buildings owned one
  entry, each with a dropdown of the thing (so three new entries, not one per resource and
  building; since 334 the instructions panel has one `if` for every reading); ideology ranks and demand get the same grouping. The rest
  stays Process Telemetry's: days since a purchase, year, years to the arrival, alert level,
  ideology ranks, demand, speculators and `research cheapest`; `%` stays Bootstrap's. The golden game runs a short condition program, pinning the interpreter, from the
  `golden_start` scenario with `if` open (049_1). *Defaults (040):* `free processors` is
  granted by active buildings less assigned (what `assign processors ... all` would add);
  `idle pads` is pads with no cargo (a cooling pad counts, and a No-cargo pad, 069).
