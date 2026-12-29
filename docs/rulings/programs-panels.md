# Rulings: program variables and the Programs view's right column

Part of Matt's standing rulings ([index](../rulings.md): what **locked** and **default** mean).
Split from [programs-editor.md](programs-editor.md) (391): program variables and the
Variables panel, and the right column (Variables, Library, All instructions). The editors
and gutter: [programs-editor.md](programs-editor.md); the instructions panel:
[programs-instructions.md](programs-instructions.md).

- **Variables (Matt, Dec 10; 328; types: Dec 24; 487; `var` lines: Dec 27; 524;
  lifetimes: Dec 27; 527).** Named values make programs readable and let one
  program steer the others (a director tab). Kept simple: names in capitals (digits and
  underscores too); shared by all programs; no general expressions. **Types:** number,
  ideology, resource, project (ships are projects); room for
  more later (building, track, saved program).
  **One home for a start value (524): a line in the program's text,** `var AXIS = rationalist`, a constant whose
  type is the variable's. `var` lines stand at the top of a program, before any other instruction (blank lines
  and notes among them); one lower down is red, saying to move it up; none in `load {…}`'s braces. They take no
  day and nothing lands on one. **The variables** are those the tabs' programs declare, and every saved
  program their `load "<program>"` lines name, through chains: no career table, no copy beside a saved
  program. Of two programs declaring one name the first in load order gives value, type and lifetime. No conversion of old programs: their lines are red, saying to add a `var` line.
  **How long a value lasts (527):** `var` to the run's end, `timeline var` to the timeline's, as a timeline
  project's progress does, `forever var` for good, in this save. It takes its start value once, when it
  first appears in that time; then only an `X = value` line or an edit of its start changes it: no load,
  reload or clear, no retirement for the last two, no fall for `forever`. While it lasts every program may name it,
  whether or not one that declares it is loaded (replacing 524's "no leftovers" for reading lines). Declared again it
  keeps its value and lasts as the new line says; another type takes its own start. The values are the save's,
  never the Library's: a new game starts from the lines. *Why (Matt):* a startup program that loads another over
  its own tab is a natural way to play, and took its variables with it; and a player wants to remember what
  happened (how far a plan got, which option was tried) from one run or timeline to the next.
  **The Variables panel** (352: atop the right column) is a view of those lines: name, type, lasts, start, now. Its start
  or type rewrites the line that gives the value and sets the current value too: in a tab an unsaved edit, only in the Library at
  once. A type change writes the type's default, refused while any other line names the variable; × is refused while a line uses it. Add
  writes a line at the top of the open program. A row's hover names the program that declares it, those that use
  it, and any that declares another value. In Blocks a `var` line is a row with the panel's fields.
  (A list is no variable: 496, [programs-lists.md](programs-lists.md).)
  **One rule:** a line with a variable in its target does exactly what the same line would with that
  name typed in, by its value when the line runs; what an earlier pass set stays. `fund X` funds by
  X's type. Readings of an ideology, resource or project take one; names compare by `=` only. The
  wrong type is red, naming the type; the right type with the wrong value fails as it runs, the
  reason beside the line. **`X = value`** (no `SET`, no alias: it reads red with the new form) costs its
  day and repeats per processor; X's type says what the right side means; `+` and `-` for numbers.
  A line naming a variable neither declared nor lasting (527) is red, saying to add a `var` line; lines another
  type doesn't fit are red. Blocks shows a line naming a variable read-only, except an `if` or `while`
  (Dec 12) and a `var` line. Unlock: Metaprogramming (Dec 22; 452), always with Cheats. The sim's files declare
  theirs by the same lines.
  *Defaults (524; Matt, Dec 27: "all six are right"):* a saved program's old `variables` key is skipped, so the library
  still loads, with no conversion and no notice; a tab holding a saved program, edits and all, stands for it
  (the first such tab); changing a `var` line's value in Text sets the current value too; a second line for
  one name in a program is red, naming the first's; Add writes after the program's last `var` line, else first;
  a variable back in the same run with another type takes the new line's value.
  It lists what those programs declare or name: a variable that lasts but none of them mentions is unlisted till one does; one
  named but not declared shows as text, its hover naming the program that did declare it (527). × takes the value with the line, unless
  another program declares the name.
  *Defaults (527; Matt, Dec 27: the first three "right"):* a `timeline var` passes into a super timeline, as timeline projects do; × on a row
  no loaded program declares is refused, naming the line that uses it (declare it again, then ×); Add on a name whose value lasts keeps the
  value; a list may take a name only a kept value holds; a program that declares the name with another lifetime shows its whole line in the hover.
  *Defaults (328):* the unlock is a career flag, so
  it carries into a super timeline; a variable may be a repeat count; a `load` line leaves a
  hands-free run alone, a panel edit after day 0 breaks it; a name is at least two characters and
  never a game name (`AEGIS`); editing a start value sets the current value too; a line whose
  reading reads nothing fails and leaves the variable; a count or `up to` at 0 or less is done; the panel
  shows once variables are open or while any exist.
  *Defaults (487):* a wrong value is one failed run a day, at no cost; the dropdowns list the resources
  and projects seen this career; a red line reads by itself once its variable is added;
  a resource variable beside a number is its stock.
- **The right column (Matt, Dec 13; 352).** The Programs view's right column is, top to
  bottom, **Variables**, **Library**, **All instructions**; the main area holds only the
  program. Variables is a compact table (name, type, lasts, start, current value
  as plain text, ×; an add row at the bottom) scrolling on its own past about 6 rows. The
  Library is a list: the "Save Program X as [name] Save" box on top, then each saved
  program as a row with its line count, Load, Save (Matt, Dec 17; 395: beside Load,
  same style, quiet as before; 402: was Overwrite) and a "…" menu (Startup, Rename, Delete); the startup program's row shows it. Variables and Library fold, their headers
  showing a count ("Variables 7", "Library 3"; 360: no cap); All instructions fills the rest.
  *Defaults (352):* the "…" menu opens as a strip under its row (no popover the list would
  clip); whether each panel is folded is a browser preference, open by default.
- **Library Save and tints (Matt, Dec 18; 402).** On the open tab's source row
  ([programs-tabs.md](programs-tabs.md), *A tab's source program*) Save saves at once;
  on any other row the first press turns it to "Overwrite?", a second saves (that row
  becomes the source), and a press elsewhere or ~3 s disarms it. Only the source row is
  tinted: light green clean, yellow with unsaved edits. *Default (402):* the yellow is the load
  block's tab light (`--load-yellow`) at 40% over the row, the green the held `up to` line's
  (443: an emptied tab has no source row).
- **Line results, breaks and the tabs' lights and counts:** [programs-status.md](programs-status.md).
- **General hovers in All instructions (Matt, Dec 20; 420).** A parameterized entry's hover
  describes the verb, not a default choice: `focus <track>`, `pick <part>`, `buy <resource>`,
  `promote <good>`, `overclock <mining | factories>`, `fund <ideology>`, `build <building>`,
  `run <building> <N | all>`, `research <research>`, `fund <project>` and `load talents "<setup>"`
  each show a short text card (content/panels.json, `programs.<id>_help`), worded by
  [text-rules.md](../text-rules.md) (rule 15, "This line buys…"; amendment #15921; Matt, Dec 26, 504: "you" as the
  subject, rule 1, is for story text and doesn't reach these). The specific card
  (Focus: Industry) still shows on a line that names one: a filter match in the list.
  *Default (420):* `launch pads [good]` and `set mass driver <good>` keep
  their card (the command's, the Mass Driver's), which is the same for every good. `load pads [good] [above N | N%]`
  has a "This line…" card on the panel's entry (Matt, amendment #20528; 561), while its program lines keep the
  command's, one naming no good adding that it loads any good, in the priority's order.
  *Matt, Dec 20 (424):* `pick <part>`'s text is his, word for word; the eight entries with no
  hover before (`buy land`, `set pads`, `pay atlas`, `load "<program>"`, `assign processors`,
  `set speed`, `if`, `while`) get a general card in the same form ("This line …", what it
  matches in the UI, one example, when it is done if that matters; two or three sentences);
  a `focus` or `pick` line written in the editor shows a card as Build, Research and Fund
  lines do: every named track's card, the part's card. *Defaults (424, staging questions
  unanswered):* those are the list's text cards ("Focus: Industry", "Pick: Fuel Cell
  Array"), not the Earth Tech view's node card; several tracks' cards drop the one-track
  line and end in one sentence naming them all; a filter match of one of the eight (`set
  speed pause`) shows its entry's general card.
