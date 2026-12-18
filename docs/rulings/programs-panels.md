# Rulings: program variables and the Programs view's right column

Part of Matt's standing rulings ([index](../rulings.md): what **locked** and **default** mean).
Split from [programs-editor.md](programs-editor.md) (391): program variables and the
Variables panel, and the right column (Variables, Library, All instructions). The editors,
gutter and instructions panel: [programs-editor.md](programs-editor.md).

- **Variables (Matt, Dec 10; 328).** Named numbers make programs readable and let one program
  steer the others (a director tab sets high-level parameters; the other tabs react). Kept
  simple: names in capitals (digits and underscores too); one table shared by all five tabs;
  a variable stands anywhere a number goes; `SET X = <number | reading>`, `SET X = X + N`,
  `SET X = X - N`, no general expressions. Initial values are a loadout-level setting: a
  **Variables** panel in the Programs view (352: atop its right column) lists each variable's name, editable
  initial value and live current value; every run starts from the initial values. Text shows
  them as header lines (`RESERVE = 3000`), and copy/paste carries them; Blocks may show
  variable lines read-only. Saves carry the table; older saves load with none. A line naming
  an unknown variable is red. Unlock: the Fringe Institute's first completion opens
  variables for the career (as Conditional Logic opens `if`); always open with Cheats. The
  sim's program readers understand them and loadout searches tune them as axes.
  *Defaults (328, staging questions unanswered):* the table is one per career, kept across
  retirements and timelines like the library; a saved program carries the values of the
  variables it names, and loading it adds the ones the table lacks without overwriting any;
  a variable may be a command's repeat count (`BATCH x sell cloud compute`), along with
  conditions, verb amounts and `build up to`; the unlock is a career flag, so it carries
  into a super timeline; Blocks shows a line naming a variable read-only (edited in Text),
  except an `if` or `while`, whose reading list, value and `%` boxes take the variables (Matt,
  Dec 12); a program's mid-run `load` verb still leaves the fixed program challenge alone.
  *Defaults (328, executor's picks):* a name is at least two characters (one capital is a
  program tab) and never a game name (`AEGIS`); editing an initial value sets the current
  value too; a `SET` from a reading that reads nothing fails and leaves the variable; a
  count or `up to` from a variable at 0 or less is done; the panel shows once variables are
  open or while any exist, and adds, edits and removes them (a removal refused while a line
  names it); `set_variable` and `remove_variable` after day 0 break the fixed program
  challenge as an edit does.
- **The right column (Matt, Dec 13; 352).** The Programs view's right column is, top to
  bottom, **Variables**, **Library**, **All instructions**; the main area holds only the
  program. Variables is a compact table (name, start as a number-width input, current value
  as plain text, ×; an add row at the bottom) scrolling on its own past about 6 rows. The
  Library is a list: the "Save Program X as [name] Save" box on top, then each saved
  program as a row with its line count, Load, Overwrite (Matt, Dec 17; 395: beside Load,
  same style, quiet as before) and a "…" menu (Startup, Rename, Delete); the startup program's row shows it. Variables and Library fold, their headers
  showing a count ("Variables 7", "Library 3"; 360: no cap); All instructions fills the rest.
  *Defaults (352):* the "…" menu opens as a strip under its row (no popover the list would
  clip); whether each panel is folded is a browser preference, open by default.
