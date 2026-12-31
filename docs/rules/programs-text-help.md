# Programs: completion and fixes in the text form

Split from [programs-text.md](programs-text.md) (616): what the engine offers the Text mode as a line is
typed. Display only: no rule reads either. How the page shows them:
[../ui/programs-text-mode.md](../ui/programs-text-mode.md).

**Completion** (461; `program_text::complete`, wasm `program_complete`; display only: no rule reads
it). For a text line with the caret at its end, the rest of the word being typed, or nothing:
- **From where:** the words that start a line (commands, verbs, block words; after a repeat
  count the commands alone) from the second letter; a thing after its verb, a reading after
  `if`, `else if`, `while`, `and` or `or`, and a further track or good after `focus`'s or `prioritize`'s comma, from the
  first; `up to ` (a Fund command's `up to rank `) once a space follows a whole thing on a line
  that takes it (466: after a repeatable project's name or its amount), `above ` after `load pads` or its good (561); 470: a project's cost resources after its name, from the first letter; a saved program in `load "`, its quote and ` into ` with it, and a talent setup
  in `load talents "`; (616) after either, a text variable, then a `load`'s ` into `, and after a text variable's `=` the texts
  it could hold, quoted; a variable anywhere the line reads with it and its type fits; (487) after `X = `, the names X's type
  takes, or for a number what a reading may be, then the program's lists of X's type; (524) after a `var` line's `=`, any name a variable may hold; (496) inside a
  list's brackets the things its other entries' type has (any type for the first), ones not in it yet
  first, and inside a lookup's the number variables and readings.
- **What:** what All instructions lists now (`instructions`, the pickers' own lists) and the
  player's variables, so nothing unmet; what was bought or done this run stays. The first match
  in that order that reads where the line stands; any case. A variable or a saved name typed in
  other letters is written over in its own.
- **Never:** a number, comparison, count, note or code in braces, or a line that wouldn't read.
  `else:` comes before `else if`; it and `until done:` bring their colon, where a condition may go on.

**Fixes** (615, Matt; `program_text::fixes`, wasm `program_fixes`; display only, and nothing changes without a
click). For a red line of a draft, one comparing with a text nothing sets (616), or a `load` whose quoted name nothing is saved under (620), the one replacement the game knows, or nothing. Offered only when the draft read again
with it has the line no longer red and no other line newly red, and when one way alone does. In order:
- **A misspelling:** one word with one letter wrong, missing or extra, or two neighbors swapped (a digit is no
  letter: `STAGE_2` is no slip of `STAGE_1`). Matched with what All instructions lists now, the
  player's variables and the draft's lists, so nothing unmet is named; two lines it could be, no fix.
  A text nothing sets is one word here, matched with those the variable could hold, and so is a `load` line's name, with the saved ones.
- **A missing variable:** `var X = <value>` below the `var` lines at the top. The value is the number, name or text the
  line gives X, else the first line that gives it one; none, and X only a number's place, 0 (selected after the click). A resource's
  name is the resource only where another line uses X as one (`promote X`), else its amount, so 0. None where X stands
  for a name nothing gives, or where its uses want different types.
- **An error that gives the line:** `SET X = 1`, a variable's or list's name in lowercase, `load pads 100`, a repeat count
  last, `var` before a list, `up to 2` for an ideology's `up to rank 2`, `land` for `free land`, and
  `complete`, `researched` or `not` where the other form is meant.
In braces, only a variable's misspelling and a missing variable.
