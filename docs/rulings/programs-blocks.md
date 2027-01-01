# Rulings: program blocks

Part of Matt's standing rulings ([index](../rulings.md): what **locked** and **default** mean), split from [programs.md](programs.md) (375): `else`, `else if`, `while`, `until done:`, `continue` and `break`. The rules as built: [../rules/programs-blocks.md](../rules/programs-blocks.md).

- **`else` (2026-11-23).** At its `if`'s depth: an `else` line directly follows an `if`'s
  body (or the `if` itself, with an empty body), and its own indented lines are its body. (No `else if` until 438, below.) The `if` keeps its one day and decides both branches: true runs the
  if-body and jumps past the else-body; false jumps to the else-body. The `else` line costs
  nothing (like a note), so watching a program still shows one decision per `if`. Open whenever
  `if` is (no unlock of its own); a locked `if` passes over its else-body too.
- **`else if` (Matt, 2026-12-21; 438).** Reverses the 2026-11-23 "no `else if`": programs
  take `else if <condition>`, flat, in place of an `if` nested under each `else`. No `elif`
  (jargon). A line at its `if`'s depth, directly after the body of that `if` or of an earlier
  `else if` in the chain; a chain is any length and may end in one plain `else`, with nothing
  after that `else`; `while` and `until done:` take neither. It means exactly the nested
  form: only the first true branch's body runs. One day per line: an `else if` whose
  condition is checked costs the program's day, as an `if` does; reached from a branch that
  ran, it is passed free with its body, as a passed `else` is, and shows as skipped the same
  way; a plain `else` stays free. Opens with Conditional Logic; a locked `if` takes its whole
  chain. Text writes it back as typed, never as the nested form (nor the nested form as it);
  colors, condition boxes and Tab indent treat it as an `if`. Blocks gives it its own row
  with a condition box, offered where an `else` is. Sim players write none.
  *Defaults (438's staging, unanswered):* an `else if` locked on its own while its `if` is
  open, reached to be checked, passes its body and the rest of the chain free (the nested
  form's behavior); the pointer left on one by an edit, nothing waiting, passes it as an
  `else`; in Blocks, removing the `if` lifts its body and makes the first `else if` the
  `if`, removing an `else if` leaves its body to the branch above, and an `else if` moves
  only with its chain; no help card of its own (the `if` card says it).
- **`while` (Matt, 2026-12-09; 311).** So programs say "do this until that" instead of tuned
  repeat counts. `while <condition>` is a block like `if` (same indentation, same conditions;
  it may hold several lines, `if`/`else` and other blocks too). Reached: false, past the
  block; inside, after each instruction the condition is checked again: false, the pointer
  goes to the line after the block; still true at the body's end, back to the body's first
  line. An `Nx` line inside checks after each repetition (each day's runs, 430), not after all N;
  a line that fails or is done still costs its day. A loop that never ends is the player's to fix; the
  hover of the program's status light says it is looping. Opens with Conditional Logic, like `if`/`else`.
  *Defaults (311's staging, unanswered):* blocks nest in any body (`if` in `if`, `while` in
  `while`) to any depth, the line count the only bound; the `while` line costs the day when
  the pointer reaches it, like `if`, and going round to the body's first line is free; an
  empty body waits (true: the pointer stays on the `while`, a day each); no `else` after a
  `while`; the light keeps judging runs by its color, with `looping: while <cond>
  (line N)` in its hover on any day a body went round or waited, and no icon on the tab
  (Matt, Dec 23; 474: 311's ↻ flickered and conveyed little); lines store `"depth": N`. A program's pointer moves one line a day however
  many processors run it (430), so a `while` reads the same on one processor or several.
- **`until done:` (Matt, Dec 15; 374).** A block that runs its lines in passes and ends
  after a pass in which every line is done: `up to N` once N are owned; a line with no target
  once it succeeds that pass; a failed line is not done, and moves on so cheaper lines go
  ahead. Nests like `if`/`while`, in the instruction list, with a short help entry (no
  hand-holding: one that never finishes is the player's). *Defaults (374):* the block line
  costs the day, going round free; no `else`; Conditional Logic; skipped is not done,
  a locked line neither (a jumped one too, but for 456's goals, below), a verb with nothing to do done; a failed `Nx` line moves on.
  *Defaults (430):* a line with any of the day's runs failed or skipped is not done; a
  failure still moves on to the next line at the day's end.
- **Goals an `if` skips hold the block (Matt, Dec 22; 456).** When an `if` chain skips everything
  under it, each line there with an unmet goal marks the pass not done, as if it had run and
  fallen short: `up to N`, `up to rank K`, `research X`, `research cheapest`, `pick <part>`, `warn earth` (658) or `fund <project>` (a repeatable one's: 466, below). A line without
  a goal counts neither way, nor does a locked line, a false `while`'s body, or what an `if` on the
  run or timeline number skips (joined to another reading: only if the other part alone is false).
  A chain that ran a branch, `else` included, counts that branch only. A block may now loop for
  good: accepted.
  *Defaults (456's staging, unanswered):* `run = 1 or <reading>` counts, since the reading may come
  true; a nested `while` that holds counts its body's goals; other verbs
  have no goal; an `else if` locked on its own leaves the false branches above it counting.
- **Three goals settled (Matt, Dec 30; 592).** `research cheapest`, `below N` or not, is done only when nothing it could buy
  is on sale, so `until done:` over it buys them one after another; skipped by an `if`, it holds the block till then. What
  counts as on sale is what the line buys from: locked items and those behind a prerequisite don't hold it, one a purchase
  opens does. `pick <part>` skipped by an `if` holds the block until its row is picked, either part, as `research X` does.
  `set pads` is a setting, like `run`, `focus` and `prioritize`: skipped, it has no goal, in both forms (over 569, and as 561
  has pad lines never hold a block). Left as they are on purpose: locked lines count neither way (holding would jam a saved
  program in a timeline where the thing never opens); `buy <resource>` is done after one buy or at its cap; `run X N` and
  `assign processors` that fall short are done. Blocks tints a `research cheapest` with nothing to buy, and a `set pads`
  that would switch no pad; `research <item>` and `pick` have no tint.
- **`fund <repeatable project> up to N` (Matt, Dec 23; 466).** Players write `until done:` around a
  `fund` line to mean "until this is funded", so a repeatable project's line has an end. With `up to
  N` it is done once N have been completed this timeline (completions, so a ship that comes another
  way doesn't count). The last to set a rate wins: the line takes over the project's rates, whoever
  set them and at the same amount too, and the N-th completion ends them, that day; a rate set since,
  by hand or by a plain `fund` line, stands on its own. Run with N already complete, it ends any
  funding still set: `up to 2` means no third. Excess production goes where it did. A plain
  line is done once one has been completed, and keeps its rate, funding one after another. The same
  test holds for a line that ran, a goal an `if` skips, `targets_met` and the Blocks tint. A project
  built once takes no `up to`: an error on the line. A plain line of a repeatable project anywhere
  inside an `until done:` (not `fund X 0`) shows an amber warning and still runs. Projects stay
  repeatable, with no cap on the count. Also Matt's: a rate of 0 takes no
  `up to` (an error; a variable at 0 stops the funding); a different rate the line replaced doesn't
  come back after the N-th; of two `up to` lines on one project the last to run decides; the amount
  and N may both be variables.
- **`fund <project> <resource> <N | max> [up to N]` (Matt, Dec 23; 470).** A program sets one
  resource's rate, as the Projects panel does; the project's other rates stay. 0 stops it; the amount
  is required and may be a variable. Done, wherever a goal is read, once that cost is fully paid or the
  project is complete (a repeatable one: one completed this timeline); at 0 no goal. **Each rate has its
  own end, and the last to set a rate wins per resource** (amendment #17447): a whole-project `up to N`
  line sets every rate and its end, one without it every rate with no end, a one-resource `up to N` line
  its own rate and end. A one-resource line without `up to` changes the rate and keeps its present end,
  the one exception to last to set wins, and only adjusts funding, never restarts it: once an `up to` has
  ended that resource's funding it is done with nothing set, its hover saying why, until that rate is set
  by hand, a whole-project `fund` line without a reached N runs, or the run ends (message #17443). With
  `up to N` it is done once N are completed, not when the cost is paid, and run at N it ends that
  resource's rate; on a project built once, or at 0, `up to` is an error. 466's warning stays on
  whole-project lines. A resource the project doesn't cost is an error naming those it does. The one-day
  jump to the most a day in a loop is accepted: nothing hides it. Excess production still tops a project
  up past a set rate.
- **`continue`, a real `break`, and `breakpoint` (Matt, Dec 23; 463).** Loop control reads as in
  C. *The loop a line acts on* is the innermost `while` or `until done:` around it; an `if`, `else
  if` or `else` is not one. `continue` goes round it: a `while` to its condition, checked as its
  go-round checks it (outer `while`s included); an `until done:` always to a fresh pass, even with
  every line so far done, so the block ends only on a pass that never reaches `continue`; with no
  loop, to the program's first line, exactly as the wrap (variables, processors and other tabs
  untouched). `break` leaves it, whatever its condition or marks, and an outer loop goes on as if
  the inner block had ended normally; with no loop it is an error on the line, in Text and Blocks.
  `breakpoint` is the old `break` renamed, unchanged ([programs-status.md](programs-status.md),
  *Breaks*). `continue` and `break` are free, as `else` is (a loop with nothing in it that costs a
  day idles), open with Conditional Logic, and never stand in `load {...}`. Lines they skip count
  neither way for an enclosing pass; *Goals an `if` skips* still applies only to a chain that ran no
  branch. No compatibility code for the old `break` (amendment #17254): one in an old save or
  Library program is the new `break`, and the player retypes it. *Defaults (463):* a `continue` in an `until done:`
  inside a `while` that has turned false leaves that `while`, as going round does; the instruction list
  offers `break` only where one fits at the caret, as `else`; in Blocks a `break` taken out of its
  loop stays as a red line and is a `break` again back in one; in a body an `if` skipped, goals past a `continue` or `break` the
  pass would take count neither way.
- **`buy` at its cap is done (Matt, Dec 20; 417).** `buy <resource>` at that resource's cap
  counts as done for `until done`; its line result is success if it bought none because
  already full, partial ("partial: bought 1 of 3, at cap") if an `Nx` buy filled up partway.
  `buy` short on credits is failed and not done; an `Nx` buy that bought some and then ran out
  of credits stays partial and not done. Cap and credits both on one run: the cap wins (done).
  Other commands past their cap (`sell cloud compute`) are unchanged: skipped, not done.
  *Defaults (417, confirmed by Matt):* the tab's light counts it full (green); the cap beats an
  energy shortage too; a `full_is_done` flag on the command group.
