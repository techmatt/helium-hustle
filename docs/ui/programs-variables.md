# The Variables panel

The Programs view's panel for program variables (328; types: 487): since 524 a view of the programs'
`var` lines. Rules:
[rules/programs-variables.md](../rules/programs-variables.md); ruling:
[rulings/programs-panels.md](../rulings/programs-panels.md), *Variables*.

## Where and when

`web/src/ui/VariablesPanel.tsx`, drawn by `Programs.tsx` at the top of the right column of
both modes (Text and Blocks; 352), above the Library and All instructions, so the table is
in view while any tab is edited. A compact table, it scrolls on its own past 10 rows (653), always stopping
between two, its headings and add row staying in place; All instructions gives up the space, down to its 160px, past which the whole right column scrolls;
its header folds it (`SidePanel.tsx`, a browser preference) and shows the count
("Variables 7"). It shows once the
view's `meta_open` holds (Metaprogramming) or while there is any
variable. Its title is the `Variables` term, whose help card is `term_help.variables`
(`content/panels.json`).

## The columns

(653) The table is a CSS grid (`style.css`, `.variables-table`), the add row in its columns. Each column is as
wide as what it holds: Name its longest name, on one line; Type and Lasts their longest choice; Start its value;
Now takes what is left. Short of room (at 1280 the panel is 400px), Start gives way first, then Now, each to
a few characters, then the name, which ends in "…". Now's claim over Start stops at about a project's name, so one long text
doesn't squeeze every Start. The hover of a name, a Start or a Now has it whole, a name's and a Start's on its first line.
Nothing scrolls sideways. Check: `experiments/results/653_variables_panel_layout/check.mjs`.

## What it shows

One row for each variable a program declares or names, in name order (the view's `variables` with `listed`). Its hover names the program that declares
it, those with lines that use it, and any that declares it with another value ("PhaseC declares it as 5"). An edit
rewrites the `var` line that gives the value, in its tab or its saved program (the engine's `set_variable`,
`set_variable_type`, `set_variable_life`, `remove_variable`), after any open Text draft is applied (`flushDrafts`; one that can't be
stops the edit, and the notice line says why):

- the **name**;
- **type**: a dropdown of the view's `variable_types` (a type with nothing to hold yet is
  disabled). A pick sends `set_variable_type`, which resets the start value; the engine refuses it
  while another line names the variable, and the notice line says which;
- **lasts** (527): a dropdown, Run, Timeline or Forever. A pick sends `set_variable_life`, which puts
  `timeline` or `forever` before the line's `var`, or takes it away; the current value stays;
- **start**: for a number, an editable field. Leaving it or pressing Enter sends
  `set_variable`, which sets the current value too. A typed number goes as a decimal
  (`.5` as 0.5, `1.5k` as 1500, rounded to 6 places: `typedNumber`, 329, 663); text that isn't
  a number is ignored. For a text (616), a text box without its quotes; the engine refuses one a line couldn't
  hold. For any other type, a dropdown of that type's `choices`;
- **now**: the current value, live as the programs' lines change it, in bold while it
  differs from the start value, gray while it equals it (653); a name as the game writes it ("Helium-3"), a text in its quotes, so an
  empty one shows;
- **×**: `remove_variable`, refused while a line uses the variable. Another program's `var` line for it
  blocks a type change, not this: that line then gives the variable. With none, the value goes too.

**A row no loaded program declares** (527: its value lasts, and a line names it) shows type, lifetime and start
as text (a start not known as "–"). Its hover says that no loaded program declares it and names the one that did, if known; ×
is refused, as a line uses it.

Below the rows, under the same columns, while variables are open, there is a name
field (typed in capitals), a type dropdown (Number at first), a lifetime dropdown (Run at first) and the start value, a field or a
dropdown as in a row, with **Add**: a `var` line at the top of the program open in the editor (`add_variable`). The engine refuses a
name it can't take, and the notice line says why. The panel holds no rules.

The engine reads every program's red lines again as the variables change, and an open Text draft is
read again with them (`TextEditor.tsx`).

## The modes

- **Text** (`TextEditor.tsx`). A `var` line, or a line naming a variable, is text like any other. A draft's own
  `var` lines count as it is read. A line that fails on
  its variable's value says why in the notes beside it ("failed: Energy is not a traded good").
- **Blocks** (`ProgramLines.tsx`). A `var` line's row has the panel's fields (`variableFields.tsx`): its
  lifetime (every such row's), its name, to type over, its type (text, not a dropdown, where another program's line gives the variable), its start value and
  the value now. An `if` or `while` row is edited as any: its reading
  dropdown lists the variables after the built-in readings, with the readings of what each holds, and its value and `%` boxes
  take a number variable's name ([programs.md](programs.md), *Mode and conditions*). A variable that holds
  a name compares with one from a dropdown (its type's names, then the other variables of its
  type), by `=`; a resource variable by its stock too (the comparison list's `= name` switches); (616) one that holds a
  text by `=` with a text box or, from a dropdown beside it, another text variable (`TextPick`). Any other
  line that names a variable, an `X = value` line included, and (496) a list's line, shows as its text (the
  view's per-line `texts`), and why it failed after it. (607) Its **Edit** button opens the whole line in a text box (`ReadField`,
  `ProgramText.tsx`), which the engine reads in the line's place in the program: Enter or leaving the box applies it, Escape
  leaves the line as it was, and text that doesn't read stays in the box with "doesn't read" beside it, the reason its hover. It can still be dragged, indented or
  removed like any row.
