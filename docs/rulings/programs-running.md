# Rulings: how a program runs

Part of Matt's standing rulings ([index](../rulings.md): what **locked** and **default** mean).
Split from [programs.md](programs.md) (517): what a line costs, what processors do, where the
pointer goes and locked lines. The rules as built: [rules/programs.md](../rules/programs.md),
[rules/programs-locked.md](../rules/programs-locked.md).

- **Every line costs the day (2026-11-22, 064; replaces 2026-11-20's free `if`).** Each line
  that runs costs its program's day (430, below), so play is easy to follow at 1×. A line with nothing to
  do (`research X` once researched, `run X N` with N already running, `set pads` with no pad to switch,
  `launch pads` with no pad ready, `build X up to N` with N owned) still costs its day, and
  nothing else: no resources, no boredom. An `if` costs its day too, nothing else, and
  can't fail; a false `if` skips its whole body at once, however long. Notes and locked lines
  are free. **`set pads <good> N` means exactly N, and `set pads all N`
  splits the pads over the goods (Matt, Dec 29; 569, over 468's `up to N`):** too few, other pads switch to the good, loaded and
  returning ones too; too many, the extras go to No cargo; `all` deals them out in rounds, in the loading priority's order
  ([rules/programs-pads.md](../rules/programs-pads.md)). It never fails: short of pads, or on a good the quest doesn't allow,
  it does what it can and is done. (A variable holding something that isn't a traded good still fails with its
  reason.) No `up to` and no conversion of old programs. Two lines asking for
  more pads than there are take them from each other, the player's to fix. *Default (038):* `load pads` is done when no pad of the good would take cargo; with `above`, when no good is over its reserve too (561).
- **Pad lines never fail and never hold up an `until done:` (Matt, Dec 29; 561, amendment #20569).** In every
  form, `load pads` and `launch pads` count as done, whatever they loaded or launched. Short of energy a Load
  costs its day and no resources or boredom, as a launch short of energy or propellant does. A line holds the
  block only when it names something to reach (`build ... up to N`, `research X`, `research cheapest`); loading and launching are
  chores done each time round. A `set pads` line skipped by an `if` doesn't hold it either (Matt, Dec 30; 592). Other commands short of energy still fail and hold it.
  *Default (561):* a variable's value the line can't take (`load pads GOOD`, GOOD energy) still shows as failed,
  and doesn't hold the block.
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
  is not done (but a pad line's, above); a failure still moves on at the day's end. A line's result this pass is from
  its runs; the tab light counts runs, the gutter's repeat dots days, a mixed day an amber
  "partial" dot ([programs-status.md](programs-status.md)).
- **Editing never moves the pointer (Matt, 2026-11-28; 140).** Only Reset, Clear (and its
  undo, 443) and loading a program restart it. A row's count changed keeps the pointer and the row's progress (2 of
  x3 raised to x4 goes on at 3 of 4); lowered to or below what's done, the pointer moves to
  the next row. A row inserted or deleted above the pointer shifts it with its row; the
  current row deleted, it moves to the row taking its place, fresh; a reorder keeps it on the
  same instruction. *Default (140):* the current row's instruction changed in place keeps the
  pointer there with no runs done. *Default (458):* a loop body's last line deleted or done
  under the pointer goes round, where the loop does, not out. Engine: `edit_program` (docs/rules/programs-actions.md).
  **One exception (Matt, Dec 31; 645): a `load` line that broke runs again once it is fixed**, as the game
  resumes from the break ([programs-status.md](programs-status.md), *Breaks*). That line alone runs, for its day, and the
  pointer goes on from where it stood. Not at a `breakpoint`, where nothing failed, nor for edits while the game runs.
- **Restart (Matt, Dec 15; 377).** A Restart button in the program's top row, beside the
  Program A-E tabs, moves the shown program's pointer back to line 1 and clears its run
  state (the `until done` position and every repeat block's progress), so every line runs
  fresh. It works paused or running; paused, the program starts from line 1 on the next
  tick. It leaves a run hands-free (no program edit). Engine: `restart_program`.
- **Locked lines (2026-11-22, 064; replaces 063's "fails and advances").** A line for
  something not unlocked this run (program logic, one of the *Three researches*, a reading's panel, a command,
  building or research item) is kept (loaded, pasted or set) and skipped for free,
  like a note (405: a `fund` line whose project isn't open waits instead); a locked `if` skips its body free too. The amber status stays (both modes).
