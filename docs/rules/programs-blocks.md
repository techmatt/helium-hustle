# Program blocks, loops and `until done:`

Part of the `programs` module ([programs.md](programs.md): lines, processors, running; [programs-locked.md](programs-locked.md): locked lines); split from it in 375.

**Blocks** (nested since 311). A line has a `depth`: 0 at the top, one more than the `if`, `else if`,
`else`, `while` or `until done` whose body holds it (the lines below a block line, one deeper). A line sits
at most one deeper than a block line above it, else no deeper than the line above. Blocks nest
to any depth (the line count bounds them). An `else` stands at its `if`'s depth, directly after
that `if` or its body (an empty body is fine), one per `if`, or after its chain's last
`else if` (*Else if*); a `while` or `until done` takes none. Any line (a note too) may sit in a body.

**Else if** (438, Matt). `else if <condition>` stands at its `if`'s depth, directly after the
body of that `if` or of an earlier `else if` (an empty body is fine): a chain, of any length
(the line count bounds it), which may end in one plain `else`. Nothing follows that `else`
in the chain, and a `while` or `until done` takes neither. It means exactly an `if` indented
under an `else`: only the first true branch's body runs. A false `if` or `else if` sends the
pointer onto the chain's next `else if` (`Program.else_if` names that line), which is then
checked as an `if` is and costs the program's day; into the `else`'s body when the `else` is
next; past its own body when the chain ends there. Reached any other way (a branch above ran
and its body ended, or an edit left the pointer there with nothing waiting), an `else if` is
free: passed with its body, its lines `jumped`, as a passed `else`'s are. Every line the
pointer visits clears `Program.else_if`; an edit that keeps the pointer on a waiting
`else if` keeps it waiting, (446) one typed over by a new `else if` at its depth too (made an
`else`, its body runs), and a restart or a load drops it. A locked `if` takes its whole
chain with it. *Default (438):* an `else if` locked on its own (its reading not open yet),
reached to be checked, is passed free with its body and the rest of its chain, as the locked
`if` under an `else` it stands for.

**Loops** (311). Inside a `while`'s body, after each day's line there, once its runs are over (a
line that fails or is done still takes its day), each `while` around the line is checked
again, outermost first: the first false one sends the pointer to the line after its body (the
`while`s inside it are left with it, an `Nx` pass cut short). Still true at the body's end, the
pointer goes back to the body's first line, not to the `while` line (free: no day). Free lines
check nothing until one would go round, which checks the `while`s too, so a body of free lines
(locked or notes) idles while its `while` holds and ends when it turns false. A loop that never
ends is the player's to fix: the hover of the tab's status light says `looping: while
<condition> (line N)`, with no icon on the tab (Matt, 474), on any day a body went round or an empty body waited
(`StepTally.looped`, the view's `looping`).

**Continue and break** (463, Matt). Each stands alone on its line, is free as `else` is (no day,
no outcome) and acts on *its loop*, the innermost `while` or `until done` around it: an `if`,
`else if` or `else` is not a loop, so the line acts through it. The lines it passes over are
`jumped`; they count neither way for an `until done` pass, their goals included. A stretch of free
lines that only goes round idles the day.
- **`continue`** goes round its loop, at the go-round point of *Loops*: each `while` around the line
  is checked, outermost first, and a false one is left; else the pointer goes to its loop's first
  body line (the hover's `looping`). An `until done` starts a fresh pass whatever its lines did, so the
  block ends only on a pass that never reaches a `continue`. With no loop around it, it is the wrap
  from the last line: the pointer goes to the program's top (the first line past its `var` lines), and nothing else changes.
- **`break`** ends its loop, whatever its condition or marks: the pointer goes to the line after its
  body, and the move goes on through the loops around that as when the block ends by itself. With no
  loop around it, it doesn't fit (`Block::place_error`): an error on its line, as a misplaced
  `else`. In Blocks an edit that takes a `break` out of its loop keeps the line, in error, and it
  is a `break` again once back in one (`programEdit.ts`, `placeBreak`).

Both open with Conditional Logic and are never allowed inside `load {…}`. A line in a
save that can't stand where it is (a `break` with no loop, a `load {…}` holding one) loads as red
text with its error, the program whole (`state::stored`).

**Breakpoint** (416, Matt; named `break` until 463). `breakpoint` stands alone (any depth, like a note) and is free: it costs no
day, so a program plays exactly as with a note in its place, and it is open from the start
(no unlock: it changes no play). Each time the pointer passes it, the day's `Today.breakpoints` notes
(program, line), in the order passed: display only, never saved, never in a fingerprint
(as 413's line results). The page (never a sim or headless
run) plays that whole day, then stops and pauses on the day's first one: once at the end of
any day a program passes a `breakpoint`, however many times it passed
(`advance_run`'s `break_at`; [docs/rulings/programs-status.md](../rulings/programs-status.md),
*Breaks*); play goes on past it on resume. It fires inside a false `if`'s body never (the
body is jumped, not passed). Inside `load {…}` braces it is allowed (429) and loads as a
line of the tab like any other.

**Until done** (374, Matt). `until done:` runs its body in passes and ends after a pass in
which every line was done. In code: `pass_done` (`modules/programs/blocks.rs`) for a line that ran, `goal_met` for a goal
read without running, `note_skipped` for an `if` chain with no branch run.

A line is **not done** when:
- any of the day's runs fails or is skipped (a pad line's never counts): a command short of its energy or past its cap, a `buy` short
  of credits, an unaffordable build, a `pick` on a row not reached;
- it is a `build ... up to N` or `buy land up to N` that ran but still leaves less than N owned (388: land
  owned in all, free plus built on);
- it is a `fund <ideology> up to rank K` that ran with the rank still below K (431);
- it is a `fund <project>` (not `fund P 0`) whose project is not completed yet, run or not (405). A repeatable one (466) is not
  done until it completes once this timeline, or N times with `up to N`; a line for one resource with no `up to` (470) is done
  too once that cost is paid; a project not open yet is a skip;
- it is a `research cheapest [below N]` that ran with an item it could buy still on sale, one the purchase opened
  included (592, Matt);
- it is a `warn earth` that ran with the alert bar still not full (658, Matt);
- it is an `Nx` buy that bought some and then ran short of credits (partial, a failure).

Anything else is **done**:
- a line with no target (a plain `build`, a command, a verb) once it runs, and a verb with nothing to do;
- an `up to N` once N are owned, an `up to rank K` once the rank is K, a `fund` once its project is completed (or `up to N` times),
  a `research cheapest` once nothing it could buy is on sale: locked items, and those behind a prerequisite, never hold it;
- an `if` or `while` once decided;
- a `buy <resource>` run with that resource at its cap (417, Matt; outcome `done`, nothing bought). At its cap: no room for one
  more buy (held + output > cap), but for Buy Energy, which buys what fits, only at or over it (525). The cap is
  checked before the costs, so a buy short of credits or energy too is done (commands.md, *Running a command*). Any other command past its cap is still skipped, not
  done (none outside `buy` makes a capped output now: credits and science have no cap);
- an `Nx` buy that fills up partway (its result partial, "bought 1 of 3, at cap");
- a `load pads` or `launch pads` line, in every form, whatever it loaded or launched (Matt, 561: a reserve is a limit, not a goal);
- a `reserve` line, as a `send science` one: a setting, no goal (663).

Free lines (a locked one too) check nothing. A goal an `if` skips counts too (*Skipped goals*); lines jumped any other way don't.
The view's `targets_met` marks an `up to` line (`build`, `buy land`, a Fund line's `up to rank`) whose target
is held, a `fund` line whose project is completed (`up to N` times), or a `research cheapest` line, unless locked, with nothing it could
buy on sale (592), now by the same test (`programs::target_met`), and a `set pads` line that would switch no pad (569: short of its
N or not), a mark only, no goal; Blocks tints it. `research <item>` and `pick` have none.

**How a pass goes.** A not-done line marks every `until done` around it (`Program.unfinished`). Inside the body a failure
moves on to the next line at the day's end, an `Nx` line's too, so cheaper
lines still go ahead. At the body's end (the move leaving it, *Loops*'
go-round point): a marked pass goes back to the body's first line (free; the light's hover
says `looping: until done (line N)`), a fresh pass; an unmarked one ends the block (its line's
outcome `done`) and the move goes on, through any loop around it. Reaching the `until done`
line starts a fresh pass.
- **An edit mid-pass** (458): a body line above the pointer that is new,
  changed, or moved up from below it or under another block line, hasn't been done this pass, so the block goes round for it (so
  does a block line newly put around lines already passed; a note, `continue`, `break` or `breakpoint` asks for nothing); a
  waiting `else if` deleted ends its chain with no branch run (*Skipped goals*). The body's last line
  deleted under the pointer, or its count lowered to the days done, ends the pass there, as a step's
  move does: a marked pass, or a true `while`, goes back to the body's first line (its
  whole body deleted, a true `while` waits on its own line and an `until done` ends).
- A block that can never finish is the player's to fix, as a
  `while`'s. It nests like `if` and `while`, takes no `else` or `else if`, and opens with Conditional
  Logic.

**Skipped goals** (456, Matt). When an `if` chain ends with no branch run, each line under it with
an unmet goal marks the pass not done, as if it had run and fallen short. So a block can go round
for good on an `if` that never comes true: the player's to fix, by writing what is optional as a
line without a goal.
- **A goal** is a target read without running the line (`goal_met`, the test a line that ran takes
  too): `warn earth` (*default, 658*: met with the alert bar full), `build` and `buy land up to N`, `fund <ideology> up to rank K`,
  `fund <project> [up to N]` (not `fund P 0`; a repeatable project's, a ship or the Science
  Institute Grant, is met by one completion this timeline, or by N; 470: with a
  resource and no `up to`, by that cost paid too), `research
  <item>` (met once researched, this run or for good), `research cheapest [below N]` (592: met with nothing it could buy on
  sale) and `pick <part>` (592: met once its row is picked, either part; a row not reached is unmet). Any other line (a command,
  a plain `build`, a load, another verb) counts neither way skipped; nor does `set pads`, in both forms: a setting, as `run`
  and `focus` are (592).
- **The chain.** One that ran a branch, an `else` included (an empty one too), counts that branch
  only. With none run, every branch's goals count. *Default (456):* an `else if` locked on its own
  ends its chain: the false branches above it count, it and the rest don't.
- **Inside a skipped body** a nested `if` chain is read as the pass would meet it now: its true
  branch or its `else`, else the goals under every branch; a nested `until done` by its goals; a
  false `while` neither way, and *(default, 456)* one that holds by its body's goals. *(Default,
  463)* a `continue` or `break` it would meet ends the reading there, to its loop's end.
- **The run and timeline numbers** never turn during a run, so what a condition on them alone skips
  counts neither way (compared with a variable too, though a line may change that). Joined to another reading by `and`, its lines count only where the number's
  part holds, the other alone being false; by `or` *(default, 456)* they count, as the other
  part may yet come true.
- **Locked lines** count neither way, a locked block with its body. Reading the goals costs no
  day and changes no line's outcome or result.
