# Rulings: program blocks

Part of Matt's standing rulings ([index](../rulings.md): what **locked** and **default** mean), split from [programs.md](programs.md) (375): `else`, `while` and `until done:`. The rules as built: [../rules/programs-blocks.md](../rules/programs-blocks.md).

- **`else` (2026-11-23).** At its `if`'s depth: an `else` line directly follows an `if`'s
  body (or the `if` itself, with an empty body), and its own indented lines are its body. No
  `else if` (an `if` indented under the `else` says it; nesting since 311, below). The `if` keeps its one day and decides both branches: true runs the
  if-body and jumps past the else-body; false jumps to the else-body. The `else` line costs
  nothing (like a note), so watching a program still shows one decision per `if`. Open whenever
  `if` is (no unlock of its own); a locked `if` passes over its else-body too.
- **`while` (Matt, 2026-12-09; 311).** So programs say "do this until that" instead of tuned
  repeat counts. `while <condition>` is a block like `if` (same indentation, same conditions;
  it may hold several lines, `if`/`else` and other blocks too). Reached: false, past the
  block; inside, after each instruction the condition is checked again: false, the pointer
  goes to the line after the block; still true at the body's end, back to the body's first
  line. An `Nx` line inside checks after each repetition (each day's runs, 430), not after all N;
  a line that fails or is done still costs its day. A loop that never ends is the player's to fix; the
  program's status light shows it is looping. Opens with Conditional Logic, like `if`/`else`.
  *Defaults (311's staging, unanswered):* blocks nest in any body (`if` in `if`, `while` in
  `while`) to any depth, the line count the only bound; the `while` line costs the day when
  the pointer reaches it, like `if`, and going round to the body's first line is free; an
  empty body waits (true: the pointer stays on the `while`, a day each); no `else` after a
  `while`; the light keeps judging runs by its color, with a ↻ and `looping: while <cond>
  (line N)` in its hover on any day a body went round or waited; lines store `"depth": N` (a saved
  `"indented": true` reads as depth 1). A program's pointer moves one line a day however
  many processors run it (430), so a `while` reads the same on one processor or several.
- **`until done:` (Matt, Dec 15; 374).** A block that runs its lines in passes and ends
  after a pass in which every line is done: `up to N` once N are owned; a line with no target
  once it succeeds that pass; a failed line is not done, and moves on so cheaper lines go
  ahead. Nests like `if`/`while`, in the instruction list, with a short help entry (no
  hand-holding: one that never finishes is the player's). *Defaults (374):* the block line
  costs the day, going round free; no `else`; Conditional Logic; skipped is not done,
  a jumped or locked line neither, a verb with nothing to do done; a failed `Nx` line moves on.
  *Defaults (430):* a line with any of the day's runs failed or skipped is not done; a
  failure still moves on to the next line at the day's end.
- **`buy` at its cap is done (Matt, Dec 20; 417).** `buy <resource>` at that resource's cap
  counts as done for `until done`; its line result is success if it bought none because
  already full, partial ("partial: bought 1 of 3, at cap") if an `Nx` buy filled up partway.
  `buy` short on credits is failed and not done; an `Nx` buy that bought some and then ran out
  of credits stays partial and not done. Cap and credits both on one run: the cap wins (done).
  Other commands past their cap (`sell cloud compute`) are unchanged: skipped, not done.
  *Defaults (417, confirmed by Matt):* the tab's light counts it full (green); the cap beats an
  energy shortage too; a `full_is_done` flag on the command group.
