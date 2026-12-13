# The Variables panel

The Programs view's panel for program variables (328). Rules:
[rules/programs-variables.md](../rules/programs-variables.md); ruling:
[rulings/programs-editor.md](../rulings/programs-editor.md), *Variables*.

## Where and when

`web/src/ui/VariablesPanel.tsx`, drawn by `Programs.tsx` at the top of the right column of
both modes (Text and Blocks; 352), above the Library and All instructions, so the table is
in view while any tab is edited. A compact table, it scrolls on its own past about 6 rows;
its header folds it (`SidePanel.tsx`, a browser preference) and shows the count
("Variables 7"). It shows once the
view's `variables_open` holds (the Fringe Institute, or Cheats) or while the table holds any
variable. Its title is the `Variables` term, whose help card is `term_help.variables`
(`content/panels.json`).

## What it shows

One row for each variable, in name order (the view's `variables`):

- the **name**;
- **start**: the initial value, an editable field. Leaving it or pressing Enter sends
  `set_variable`, which sets the current value too. A typed number goes as a decimal
  (`.5` as 0.5, `1e3` as 1000, rounded to 6 places: `decimalOf`, 329); text that isn't
  a number is ignored;
- **now**: the current value, live as the programs' `SET` lines change it, in bold while it
  differs from the initial value;
- **×**: `remove_variable`. The engine refuses it while a line names the variable, and the
  notice line says which.

Below the rows, while the table has room (`variable_max`), there is a name field (typed in
capitals) and a value field with **Add**. The engine refuses a name it can't take, and the
notice line says why. The panel holds no rules.

## The modes

- **Text** (`TextEditor.tsx`). The draft opens with a header line for each variable its
  lines name (`RESERVE = 3000`, from `program_text_with`). On Apply, a header line whose value
  differs from the table is sent as `set_variable` before the lines. A header line's gutter
  dot is a note's. An untouched draft follows a changed table.
- **Blocks** (`ProgramLines.tsx`). An `if` or `while` row is edited as any: its reading
  dropdown lists the variables after the built-in readings, and its value and `%` boxes
  take a variable's name ([programs.md](programs.md), *Mode and conditions*). Any other
  line that names a variable, including a `SET` line, shows read-only as its text (the
  view's per-line `texts`) with "(edit in Text)". It can still be dragged, indented or
  removed like any row.
