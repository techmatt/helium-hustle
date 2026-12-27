# Rulings: programs

Part of Matt's standing rulings ([index](../rulings.md): what **locked** and **default** mean).
The rules as implemented: [rules/programs.md](../rules/programs.md). The Programs view, its
editors and gutter: [programs-editor.md](programs-editor.md) (its pages link on).
Readings and the basic gauges: [programs-readings.md](programs-readings.md) (345).

- **One flat program template (2026-11-20).** Every line is `<verb> <target> [amount]`: the
  target slot is typed by the verb, the amount `N`, `up to N` or `all`. No labels or
  jumps (variables: Matt, Dec 10, 328, [programs-panels.md](programs-panels.md)); a new capability is a new verb or reading, never new grammar (`else`,
  below, `%` in conditions, 293, `while` with nested blocks, 311, `else if`, 438, and lists, 496, [programs-lists.md](programs-lists.md), are Matt's additions); per-target
  commands (Fund X, Overclock X) are one verb with a target. **Promote and Buy are each one
  parameterized command (Matt, Dec 13; 351, amendment #13174):** one card with a resource
  dropdown on the Commands page, one program line with a resource choice (a dropdown in
  Blocks, `promote titanium` / `buy ice` in text); same per-resource effects, costs and
  unlocks (each target keeps its content row). Fund and Overclock stay per-target commands. Conditions stay
  `<reading> <op> <number>` with one optional `and` / `or`; the right side is
  a number or (328) a variable. **Symbols (2026-11-23):** `op` is `>`, `<`, `>=` or `<=` (and `=`, Matt,
  2026-12-07; 293); the words
  above / below are gone everywhere (text, block view, docs, loadouts); state stores the
  comparison, so saved programs keep working. Pads are addressed only by good. Every line is open wherever program logic
  is, but Conditional Logic's and Metaprogramming's (*Three researches*, below). No `wait until`
  (2026-11-22): programs run every day, so `if` covers it. *Defaults (037):* the pad lines run
  the Launch / Load commands' rows; `retire` retires at the day's end like the button.
- **No duplicate instructions, no extra words (Matt, Dec 17; 393).** "Extra words like
  'launch' are bad." The pad commands are **Load Pads** and **Launch Pads** (Commands page,
  help text), one program form each: `load pads [good]`, `launch pads [good]`, no good
  meaning every pad (`all` optional), with `Nx` as on any command. `set speed <speed |
  pause>`; `assign processors <tab> <N | all>` (as the Blocks row); one list entry `fund
  <ideology>` beside `fund <project>`, one `overclock <mining | factories>`. The
  forms before these do not read (464).
  Blocks, Text, colors and the sim's program text follow. *Defaults (393):* a pad line is its
  command's line (a count, an optional good), done (its day spent) only when no pad can load
  or launch (the verb's behavior, now the old command lines' too, the tab's light yellow
  "no pad ready": confirmed by Matt, message #14968); a good's line still
  needs program logic, the plain one opens with its command; Fund and Overclock keep one
  command each, folded in the list and in a Blocks row's dropdown.
- **`buy land [up to N]` (Matt, Dec 17; 388).** Modeled on `build ... up to N`: one purchase a
  run while the land owned in all (free plus built on) is under N; at N or more it does
  nothing and is done, inside `until done:` too (not done until N is owned). Plain `buy land`
  is unchanged. Blocks has Build's "up to" field; Text, the instructions entry
  (`buy land [up to N]`) and a variable in N follow. *Default (388):* "owned" is
  `economy::land_owned` (ATLAS's count), not the free land alone; a purchase adds
  `land_per_purchase` (15), so it may overshoot N.
- **Blocks: `else`, `while`, `until done:`, `continue`, `break`, `breakpoint`** (311; 374; 463): [programs-blocks.md](programs-blocks.md).
- **Three researches open the language (Matt, Dec 22; 452).** Each is bought once and kept for good,
  as 50x and 200x are, so a player comfortable with programming buys them and is done.
  **Programming** (200 science, Act 1): the full editor. **Conditional Logic** (500, needs
  Programming, shown once it is owned): `if`, `else if`, `else`, `while`, `until done:`, `continue`, `break` and
  every reading but the run and timeline numbers; a reading is offered only for something the
  player has met and keeps its own source (Market Awareness, Threat Forecasting, an open
  panel). **Metaprogramming** (2,000, needs Conditional Logic, shown from Act 2's start beside
  Accelerated Scheduling): the lines that load a program or talent setup, assign processors, set
  the speed and retire; variables and the Variables panel; the startup program, the run
  and timeline numbers and `%`; `focus`, `pick`, `send science`. A saved program loads
  unchanged, its lines running once their research is owned. *Defaults (452, staging questions
  unanswered):* Metaprogramming stays hidden until Conditional Logic is owned; a `load` only locked never pauses the page; `research
  cheapest` is Conditional Logic's. The `if`'s day cost exists so a player can watch a program
  run line by line.
- **Verbs are safe to loop (Matt, 2026-12-07; 293).** A program loops, so a line whose goal
  already holds is *done* (its day, nothing else), as `research X` is. `load <saved
  program> into <tab>` is done when the tab already holds exactly that saved program's lines,
  the pointer left alone; a tab holding other saved lines is loaded from the top, one with
  unsaved edits left alone (395: [programs-tabs.md](programs-tabs.md)). **`run <building> <N | all>` replaces `pause` and `resume`**, which go
  everywhere (language, editors, docs, sim loadouts): it sets how many run, exactly N, or all
  owned when N is more; `run X 0` stops them; the same buildings `pause` took. Text still
  reads the command `Run Simulations`.
- **New lines (Matt, 2026-12-07; 293),** open with normal programming: `set mass driver
  <good>`, the good the Mass Driver carries (513: or `no cargo`, as pads have); `=` beside `>`, `<`, `>=`, `<=`.
- **The startup program and its lines (Matt, 2026-12-07; 293):** [programs-startup.md](programs-startup.md).
- **Every line costs the day (2026-11-22, 064; replaces 2026-11-20's free `if`).** Each line
  that runs costs its program's day (430, below), so play is easy to follow at 1×. A line with nothing to
  do (`research X` once researched, `run X N` with N already running, `set pads` already at N,
  `launch pads` with no pad ready, `build X up to N` with N owned) still costs its day, and
  nothing else: no resources, no boredom. An `if` costs its day too, nothing else, and
  can't fail; a false `if` skips its whole body at once, however long. Notes and locked lines
  are free. *`set pads <good> up to N` switches the pads it needs (Matt, Dec 23; 468)*, loaded and
  returning ones too: [rules/programs-verbs.md](../rules/programs-verbs.md). Two lines asking for
  more pads than there are take them from each other, the player's to fix. *Default (038):* `load pads` is done when no pad of the good would take cargo.
- **Processors repeat, they do not speed up (Matt, Dec 20; 430).** "A program's pointer moves
  at most one costed line a day, whatever its processor count. That line runs once per
  processor running on the program that day. Processors multiply what a line does; they
  never make a program read faster." Readability is critical: one line is lit a day, a
  condition is checked once a day, a pass can only end at a day's end. A command's count is
  days on the line (`3x mine` on two processors: three days, mining twice each). `build`,
  `buy land`, verbs (`fund` too) and `X = value` repeat N times like anything else: an `up to N`
  line stops at its target mid-day, `X = X + 1` on N processors adds N. `if`, `while`
  and `until done:` are checked once and cost the day. Free lines (notes, `continue`, `break`, `breakpoint`, `else`,
  locked and unparsed lines) stay free. Fewer processors working than assigned: one run per
  processor running that day; none, no step. Some runs succeed and some fail: the line does
  what it can, partial ("partial: built 2 of 3, needed 30 Regolith"); all fail, failed; all
  succeed, or done at its target, success. A new game run resets the pointer. *Defaults (430):* a
  day's runs end early at one with nothing left to do (an `up to N` at its target, a verb's
  goal held, no pad left to load or launch); a `buy` found full goes on, each run counted; a
  run cutting the program's own processors (`assign processors`) stops the runs at the new
  count; a `load` into its own tab ends them, its lines starting the next day. A variable
  standing for a number is read once for the day. A `while` around a line is checked again
  once, after the day's runs. In an `until done:` body a line with any run failed or skipped
  is not done; a failure still moves on at the day's end. A line's result this pass is from
  its runs; the tab light counts runs, the gutter's repeat dots days, a mixed day an amber
  "partial" dot ([programs-panels.md](programs-panels.md)).
- **Editing never moves the pointer (Matt, 2026-11-28; 140).** Only Reset, Clear (and its
  undo, 443) and loading a program restart it. A row's count changed keeps the pointer and the row's progress (2 of
  x3 raised to x4 goes on at 3 of 4); lowered to or below what's done, the pointer moves to
  the next row. A row inserted or deleted above the pointer shifts it with its row; the
  current row deleted, it moves to the row taking its place, fresh; a reorder keeps it on the
  same instruction. *Default (140):* the current row's instruction changed in place keeps the
  pointer there with no runs done. *Default (458):* a loop body's last line deleted or done
  under the pointer goes round, where the loop does, not out. Engine: `edit_program` (docs/rules/programs-actions.md).
- **Restart (Matt, Dec 15; 377).** A Restart button in the program's top row, beside the
  Program A-E tabs, moves the shown program's pointer back to line 1 and clears its run
  state (the `until done` position and every repeat block's progress), so every line runs
  fresh. It works paused or running; paused, the program starts from line 1 on the next
  tick. It does not reset "Hands off since" (no program edit). Engine: `restart_program`.
- **Locked lines (2026-11-22, 064; replaces 063's "fails and advances").** A line for
  something not unlocked this run (program logic, one of the *Three researches*, a reading's panel, a command,
  building or research item) is kept (loaded, pasted or set) and skipped for free,
  like a note (405: a `fund` line whose project isn't open waits instead); a locked `if` skips its body free too. The amber status stays (both modes).
- **Commands run only as program lines (2026-11-25).** No command is runnable by clicking:
  there is no Run button and no by-hand action. From day 1 the right column's program, every
  "Add to Program" button and the loadout Save/Load buttons are there, as are processors
  (the Processors row). 1.1's hint (mechanics text, never its story: story-ui.md,
  *Quest mechanics text*) names Add to Program on Sell Cloud Compute as the way to earn credits. A player can play Act 1 up to the first Research Lab with the right
  column's program alone (add, drag to reorder, remove, −/+ counts; Build from its Commands
  card and other logic lines from the Programs view once they open, 348).
- **No partial purchases (Matt, 2026-11-25; 119).** Every command needs its full cost for
  each execution, or that execution doesn't happen (a red dot naming what's short; its day
  still spent); each run pays its own cost; a buy whose output would overflow its cap
  doesn't run, judged as the line runs (held + output > cap, even if upkeep would drain it
  later), for every command with a capped product but Buy Power;
  loading pads still tops up partially (not a purchase); fractions from production rates
  stay. **Buy Power fills to the cap (Matt, Dec 26; 513):** with any room it pays its
  full credits, fills energy to the cap and loses the rest, skipped only at or over the cap; its card
  says so, and the line's result what was gained and lost.
- **Programming (2026-11-25, replacing 2026-11-24's).** **Programming** is a research-view
  item (placeholder price), on sale from quest 1.6 Friends in High Places' start on (Matt, 2026-11-26); not a quest
  task. Buying it is permanent: a career flag (`programming`) that survives retirement and
  a timeline's end, like `swarm_revealed`; once bought it never shows again. It hides
  the Programs nav tile and its view (Text | Blocks, the all-instructions panel), and Conditional
  Logic needs it; the other program rules are unchanged. Of the sim players only the hands-off one
  buys it; the golden script never does. The price takes the Archives' discounts like any research (it has no
  ideology tag, so no rank touches its price: [rules/research.md](../rules/research.md)).
- **The library: loadouts, saving under a held name, quiet saves, programs persisting**
  (2026-11-20; 344; 389; 392): [programs-library.md](programs-library.md) (split in 397).
- **"Add to Program" (2026-11-22)**, not "Add to Program 1": the active program is implied.
- **Metaprogramming lines and inline code in `load`** (Matt, Dec 14; 359; 360; 393; 410;
  429): [programs-meta.md](programs-meta.md) (split in 430).
- **`fund <project>` (2026-11-20).** A `fund <project> [amount]` verb funding a project the
  way the Projects panel does; it may be switched off later, one config change
  (`fund_verb`). *Defaults (039):* `fund P N` sets N a day on every cost of P (rules in
  programs.md); JSON verb `fund`, so a later `fund <axis>` can share it. **Finishes with its
  project (Matt, Dec 18; 405):** a `fund <project>` line is done exactly when the project is
  completed, not once its rate is set, so `until done:` around fund lines funds them all until
  the last completes; completed, done with no rate set; not open yet, a wait (not done, not a
  failure); `fund P 0` done once it runs. **`all` is `max`** (the default with no amount, and
  Blocks' new row). A repeatable
  project's line and `up to N` (Matt; 466): [programs-blocks.md](programs-blocks.md).
