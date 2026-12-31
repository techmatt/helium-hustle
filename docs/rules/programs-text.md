# Programs: the text form

Split from [programs.md](programs.md) (lines, running, `if`, readings; actions: [programs-actions.md](programs-actions.md)).

`program_text` (`to_text`, `parse`; wasm `program_text`, `parse_program_text`): the
Programs view's Text mode and copy/paste import and export, read by the sim's loadout files
too. One line a program line in the Blocks mode's words (display names, lowercase when
written), an indent for a body line (written two spaces a level; read: a line indented more
than the one above is a level deeper, one back at a width seen above is at that level, a tab
counts two spaces), `#` for a note, `else:` alone on its line, `else if <condition>:` on its own line (438: written back as typed, never as the nested form, nor the nested form as it; colored and indented as an `if`), `while <condition>:` as `if`'s,
`until done:` alone on its line (374),
`continue`, `break` and `breakpoint` each alone on theirs (463),
a command as `[Nx] <name>`, its repeat count first, a Fund command's with an optional `up to rank K` last (431: `5x fund humanists up to rank 3`; red on any other command) (351: Buy and Promote as the group and
the target, written as the target's row's name, `buy ice`, `promote helium-3`; read also by
the target resource's name or id, `buy energy`, `promote he3`; bare `buy` is red, and so is a
target not its own; 393: a pad command as `load pads [good]`, `launch pads [good]`, none or `all` every pad, written without it; 561: `load pads` with an optional `above <N | N%>` last, red on `launch pads`; a bare number there, `load pads 100`, is red, its error giving the `above` form); `buy land [up to N]` as `build`'s `up to` (388); `fund <project> [N | max] [up to N]`, `up to` last (466; red on a project built once, on a rate of 0, and at 0); `fund <project> <resource> <N | max> [up to N]` (470: the longest project name that reads, then one of its costs by name or id; no project's name is another's and a resource's, a test); a trailing number is always an
argument (a verb's), so `sell cloud compute 10` is red:

```
if propellant < 20%:
  10x buy propellant
else:
  while credits < 3000:
    sell cloud compute

2x launch pads
```

**Colons** (492). Every line that opens a block (`if`, `else if`, `else`, `while`, `until done`)
is written with a colon at its end, "the indented lines below belong to this"; read with or
without one, spaces before it or not. At the end of any other line that reads, in braces too, it is red
(`COLON`: only a line that opens a block ends in one). An `unparsed` line and a note keep theirs as text. The
colon is of the text alone: no part of the stored line, and Blocks and messages show none.

**Blank lines** (492) are kept, several in a row too, and belong to the line below them: its
`Entry.gap`, their number (none stored at 0), so they go wherever the line goes. Those after the last
line are dropped, and any spaces on one. A blank line is no program line: free to pass, no day, no result or
breakpoint mark, never the pointer's, and in no count of lines ("line 3" of a message or the light's hover counts program lines only; the
Text mode numbers none). It ends no block: only the indent does. Two programs that differ in blank lines
alone are the same lines (`state::same_lines`) but for the tab's unsaved edits
([programs-library.md](programs-library.md)), and an edit that changes only them moves nothing
else: no restart, no program edit ([achievements.md](achievements.md)), no order
([timeline.md](timeline.md)). Code in braces has none.

**Variables** (328, [programs-variables.md](programs-variables.md)). A word in capitals,
digits, and underscores (two characters or more, no game name) where a number goes is a
variable: `while credits < RESERVE`, `if energy < LOW%`, `if MODE = 2` (on the left, a
reading), `if run day % CYCLE = 0`, `BATCH x sell cloud compute` (a count: the name, a spaced
`x`), `build solar panel up to PANELS`, `load pads above LOW%`, `buy land up to ACRES`, `send science SHARE%`. A game name in capitals where
a number goes is red, saying so. A line is read as written first; only one that doesn't
read so is read again with its capital words as variables: all of them, then fewer, so a
word the parser knows in capitals (`IF`, `pay ATLAS`) still reads as itself.
(487) So is one where an ideology, resource or project goes: `promote GOOD`, `fund AXIS up to rank 5`,
`fund SHIP GOOD 5`, `if GOOD demand > 60%`, `if GOOD = titanium`.
`X = <number | reading | name | Y>`, `X = X + N`, `X = X - N`, `X = X * N`, `X = X / N` (one sign a line, N a
number other than a `/ 0`, or a variable; the name in capitals: a lowercase `x = 1` is red, naming the capital form) is a line like any
other. `SET X = 1` is red, giving `X = 1`. **`var X = <number | name>`** (524) declares X, at the top of a
program: `var`, any case, then the name in capitals; a reading, another variable or a sum there is red, and so
is one below another instruction. (527) `timeline var` and `forever var`, any case, give a longer
lifetime. A line naming a variable neither declared nor lasting is red, saying to add a `var` line.
A draft is read with its own `var` lines in place of its tab's (`parse_draft`).

**Lists** (496, [programs-lists.md](programs-lists.md)). `PROJECT_LIST = [foundation grant, cutter]`
and `X = PROJECT_LIST[run number]`, entries by name or id, any spacing, written back so: names as the
game writes them, `, ` between entries, no space inside the brackets or before the key's. The name is in capitals. Not in braces.
A list's name anywhere else is red, saying which line reads one. A red list line is kept whole,
however long.

Reading is case-insensitive with any spacing. `20%` is a `percent` reading, `20` an
`amount`. Each line is checked as `set_program` would: one that doesn't read, or can't stand
where it is, is **red** and kept as an `unparsed` line (an indent deeper than it can hold
stays in its text, two spaces a level); one that reads but is locked is **amber**; one that reads and runs may carry a `warning` (466, `programs::warning`: [programs-fund.md](programs-fund.md), *Fund up to N*). A `#` after a
statement is red (a comment goes on its own line). **Shorter forms** read too:
an id for a name (`solar_panel`); `≥`, `≤` for `>=`, `<=`, `==` for `=` (comparisons are symbols
only); a count as `NX`, `N×`, `N*` or `N x`; `launch` for `launch pads`, `load pads all` for
`load pads`; a program tab (lettered A to E) as `tab b`, `b`,
or by number `p2`, `2`, or (442) as `this`, the tab the line runs in, any case, written back as
`this`; (509) `max` for `all` and `all` for `max`, each written back as the line's own word:
`all` on `assign processors` and `run`, `max` on `fund`; a pad line reads both and writes neither. A form the game once wrote and has since changed does not read (464:
[rulings/engine.md](../rulings/engine.md#saves)). Written: `assign processors B
<N | all>`, or several tabs with `, ` between (509: `assign processors E 1, C all`; `all - 1` is red, its error
giving that form), `load "<saved program>" into B` (360: the tab by its letter; 359: the name in quotes,
required, keeping its case, so a name with a comma reads; curly quotes read as straight); (410) `load {introspect; fund nationalists} into B`,
inline lines in braces, `;` between (outside quotes), written back as each line's own text
joined by `; `, a variable's name kept; a block line, `var` line, note, list or nested brace inside is red on the `load` line; (491) empty
braces, spaces inside or not, read and are written `load {} into B` (a `;` alone in them is red).

**Verbs** ([programs-verbs.md](programs-verbs.md)), written: `run <building> <N | all>` (the
count required), `set pads <good> N` or `set pads all N` (569: the count required, 0 allowed; `up to`, or no number, is red, its reason giving both forms), `set mass driver <good | no cargo>`, `prioritize <good>[, <good>...]` (560: commas alone between, the order kept; a list, its name or in brackets, is red, saying to write the goods out), `focus <track>[, <track>...]` (420: a comma between tracks,
`focus industry, society`; `+` reads as a comma, `industry + society`; written back with
commas in the tracks' own order, a track named twice once; an empty piece is red), `pick
<option>` (a part's name or id; the row is inferred), `send science <N>%` (the `%` optional), `pay atlas` or `pay
atlas <N>%` (the `%` optional), `load talents "<setup>"` (quoted as `load`'s),
`set speed <N>x` or `set speed pause` (359; `10` reads as `10x`). A command's name is tried before the `run` verb, so
`run simulations` and `3x run simulations` are the command.

**Saved lines** (464; `state::stored`: a tab's lines, a cleared tab's, a Library program's, an
imported library's). A saved line this build can't read (a kind of line, verb or reading it
doesn't have, or a name not in the content: `programs::names_exist`), or one that can't stand
where it is (463), is kept as an `unparsed` line of its words, so its program loads whole; the
lines in its block, and an `else` or `else if` left without its `if`, are kept as text with it,
their indent in their words, so no body runs without its condition (`programs::settle`). It may be
longer than `line_text_max`, and a load keeps it whole. The lines of an action (`set_program`, `edit_program`) get none of
this: one that doesn't read refuses the action.

**Readings** ([programs-readings.md](programs-readings.md)), written: a resource's name (`20%`
a percent, `20` an amount), `free processors`, `total processors` (615: bare `processors` is red, naming both), `free land`, `idle pads`, `returning pads`, `<resource> per day`,
`<building> owned` (or `owned <building>`), `run day` (or `day`),
`year`, `years to the arrival` (or `years to arrival`), `alert level` (a percent, its `%`
optional), `<axis> rank` (`humanist rank`), `<track> tech level` (431: `industry tech level`, the track by name or id), `<good> demand` (a percent, its `%` optional), `<good> speculators`,
`speculators countdown`, `atlas countdown`, `atlas ask`, `atlas next <action>` (`atlas next
land tax`, `grid disruption`, `lunar fracking`), `wave target <good>`,
`run number` (or `run`), `timeline` (or `timeline number`), `<project> completed` (472: a repeatable one). A count with `%` is
red. `<reading> % N` before the comparison is the remainder (`if run day % 7 = 0`); red on
another reading or with no number. `research cheapest` reads as the cheapest-on-sale target; `below N` (523) is its one tail, any other red.
**Plain words** (472): `<research> [not] researched` and `<project> [not] complete` are a whole clause, on
either side of `and` / `or`; with a comparison they are red, as is `not` before the name, each error
saying what to write.

**Completion** (461; `program_text::complete`, wasm `program_complete`; display only: no rule reads
it). For a text line with the caret at its end, the rest of the word being typed, or nothing:
- **From where:** the words that start a line (commands, verbs, block words; after a repeat
  count the commands alone) from the second letter; a thing after its verb, a reading after
  `if`, `else if`, `while`, `and` or `or`, and a further track or good after `focus`'s or `prioritize`'s comma, from the
  first; `up to ` (a Fund command's `up to rank `) once a space follows a whole thing on a line
  that takes it (466: after a repeatable project's name or its amount), `above ` after `load pads` or its good (561); 470: a project's cost resources after its name, from the first letter; a saved program in `load "`, its quote and ` into ` with it, and a talent setup
  in `load talents "`; a variable anywhere the line reads with it and its type fits; (487) after `X = `, the names X's type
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
click). For a red line of a draft the one replacement the game knows, or nothing. Offered only when the draft read again
with it has the line no longer red and no other line newly red, and when one way alone does. In order:
- **A misspelling:** one word with one letter wrong, missing or extra, or two neighbors swapped (a digit is no
  letter: `STAGE_2` is no slip of `STAGE_1`). Matched with what All instructions lists now, the
  player's variables and the draft's lists, so nothing unmet is named; two lines it could be, no fix.
- **A missing variable:** `var X = <value>` below the `var` lines at the top. The value is the number or name the
  line gives X, else the first line that gives it one; none, and X only a number's place, 0 (selected after the click). A resource's
  name is the resource only where another line uses X as one (`promote X`), else its amount, so 0. None where X stands
  for a name nothing gives, or where its uses want different types.
- **An error that gives the line:** `SET X = 1`, a variable's or list's name in lowercase, `load pads 100`, a repeat count
  last, `var` before a list, `up to 2` for an ideology's `up to rank 2`, `land` for `free land`, and
  `complete`, `researched` or `not` where the other form is meant.
In braces, only a variable's misspelling and a missing variable.
