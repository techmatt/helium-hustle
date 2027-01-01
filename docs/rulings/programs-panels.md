# Rulings: program variables and the Programs view's right column

Part of Matt's standing rulings ([index](../rulings.md): what **locked** and **default** mean).
Split from [programs-editor.md](programs-editor.md) (391): program variables and the
Variables panel, and the right column (Variables, Library, All instructions). The editors
and gutter: [programs-editor.md](programs-editor.md); the instructions panel:
[programs-instructions.md](programs-instructions.md).

- **Variables (Matt, Dec 10; 328; types: Dec 24; 487; `var` lines: Dec 27; 524;
  lifetimes: Dec 27; 527; `*` and `/`: Dec 30; 607; text: Dec 30; 616).** Named values make programs readable and let one
  program steer the others (a director tab). How they work:
  [rules/programs-variables.md](../rules/programs-variables.md); the panel and Blocks:
  [ui/programs-variables.md](../ui/programs-variables.md). Kept simple: names in capitals, shared by
  all programs, no general expressions. **One sum a line, on the variable itself (607):** `X = X + N`, `-`, `*`
  and `/`, N a number or a number variable; the fraction is kept, rounding stays where a count is read, and
  dividing by 0 fails and says why (typed, it is red). `*` and `/` came with no unlock, card or announcement: anyone who
  has variables expects them. Out: `X = Y / 3`, two sums on a line. **Types:** number, ideology, resource, project (ships are
  projects), text; room for more later (building, track).
  **Text (616)** names a goal the other programs read, and a program or talent setup to load, under the rules the other
  types follow; it takes the place of a "saved program" type.
  - Always in double quotes, curly ones read as straight. **Kept simple:** compared by `=` alone, with a quoted
    text or another text variable; no joining, no `<` or `>`, no readings or variables inside the quotes. Comparing
    ignores capitals; the text is stored and shown as typed. Lists hold text too.
  - It works anywhere a quoted name does (`load NEXT into B`, `load talents SETUP`), by the one rule below, and nowhere
    else. A `load` by one declares what every program it could name declares, before any is loaded.
  - **Typo warning:** compared with a text it could never hold, the line reads and runs, and carries an amber
    warning, such as: Nothing sets ACTIVE_GOAL to "max ideolgy". One close text is a click away.
  - **Loading by name ignores capitals too (Matt, Dec 31; 619),** a program or a talent setup, quoted or by variable: an
    exact match wins, else the first saved. Saving minds them: PhaseB and phaseb are two programs.
  - **A `load` that names nothing saved is amber (Matt, Dec 31; 620),** as a warning, not a lock: it runs and fails as
    ever. By a variable, only when none of the texts it could hold names one. One saved name a letter away is a click away.
    *Defaults (620):* a `load` inside braces warns too; the empty library's `<no saved programs>` doesn't.
  - *Defaults (616):* a text has no double quote or line break in it; two
    text variables compared never warn; the panel shows a current text in its quotes.
  **One home for a start value (524): a line in the program's text,** `var AXIS = rationalist`, at the
  top of the program, taking no day. No career table and no copy beside a saved program: the
  variables are those the lines declare, a saved program's that a `load` line names too. No
  conversion of old programs: their lines are red, saying to add a `var` line.
  **How long a value lasts (527):** `var` to the run's end, `timeline var` to the timeline's, as a timeline
  project's progress does, `forever var` for good, in this save. While it lasts no load, reload or clear
  resets it, and every program may name it, whether or not one that declares it is loaded. The values
  are the save's, never the Library's. *Why (Matt):* a startup program that loads another over
  its own tab is a natural way to play, and took its variables with it; and a player wants to remember what
  happened (how far a plan got, which option was tried) from one run or timeline to the next.
  **The Variables panel** (352: atop the right column) is a view of those lines, and an edit there
  rewrites the line. (A list is no variable: 496, [programs-lists.md](programs-lists.md).)
  **One rule:** a line with a variable in its target does exactly what the same line would with that
  name typed in, by its value when the line runs. The wrong type is red; the right type with the wrong
  value fails as it runs, the reason beside the line. **`X = value`** has no `SET` and no alias (it reads
  red with the new form). Blocks shows a line naming a variable as its text, except an `if` or `while`
  (Dec 12) and a `var` line, with an Edit button that opens the whole line in a text box (Matt,
  Dec 30; 607: the simplest way, with no fields of their own; read-only before). Unlock: Metaprogramming (Dec 22; 452). The sim's files declare
  theirs by the same lines.
  *Defaults (524; Matt, Dec 27: "all six are right"):* a saved program's old `variables` key is skipped, so the library
  still loads, with no conversion and no notice; a tab holding a saved program, edits and all, stands for it
  (the first such tab); changing a `var` line's value in Text sets the current value too; a second line for
  one name in a program is red, naming the first's; Add writes after the program's last `var` line, else first;
  a variable back in the same run with another type takes the new line's value.
  It lists what those programs declare or name: a variable that lasts but none of them mentions is unlisted till one does; one
  named but not declared shows as text, its hover naming the program that did declare it (527). × takes the value with the line, unless
  another program declares the name.
  *Defaults (527; Matt, Dec 27: "right"):* × on a row
  no loaded program declares is refused, naming the line that uses it (declare it again, then ×); Add on a name whose value lasts keeps the
  value; a list may take a name only a kept value holds; a program that declares the name with another lifetime shows its whole line in the hover.
  *Defaults (328):* the unlock is a career flag; a variable may be a repeat count; a `load` line leaves a
  hands-free run alone, a panel edit after day 0 breaks it; a name is at least two characters and
  never a game name (`AEGIS`); editing a start value sets the current value too; a line whose
  reading reads nothing fails and leaves the variable; a count or `up to` at 0 or less is done; the panel
  shows once variables are open or while it lists any.
  *Defaults (487):* a wrong value is one failed run a day, at no cost; the dropdowns list the resources
  and projects seen this career; a red line reads by itself once its variable is added;
  a resource variable beside a number is its stock.
- **The right column (Matt, Dec 13; 352).** The Programs view's right column is, top to
  bottom, **Variables**, **Library**, **All instructions**; the main area holds only the
  program. Variables is a compact table (name, type, lasts, start, current value
  as plain text, gray while it equals the start, bold while it differs; ×; an add row at the bottom, under the same columns).
  **Its layout (Matt, Dec 31; 653):** names stay on one line; each column is as wide as what it holds, Now taking what is left;
  in a narrow panel Start gives way first, then Now, names last, and what is cut is whole in its hover; about 10 rows (was 6) before it
  scrolls, always ending between two, the headings in place; All instructions gives up the space, the Library keeps its own.
  *Default (653):* Now's claim over Start stops at about a project's name. The
  Library is a list: the "Save Program X as [name] Save" box on top, then each saved
  program as a row with its line count, Rename (624), Load and a "…" menu (Startup, Delete); the startup program's row shows it. Variables and Library fold, their headers
  showing a count ("Variables 7", "Library 3"; 360: no cap); All instructions fills the rest.
  *Defaults (352):* the "…" menu opens as a strip under its row (no popover the list would
  clip); whether each panel is folded is a browser preference, open by default.
- **One place to save (Matt, Dec 31; 620).** The box on top is the only Save. It starts with the name of the
  open tab's source ([programs-tabs.md](programs-tabs.md), *A tab's source program*) and follows the tab, so Save
  updates the source at once; another name saves a new program; the name of another saved program turns the button
  to **Replace**, one press, no question (389). *Why:* he renamed a row, pressed the Save beside the box to keep the
  name, and was asked to overwrite that program with the open tab's lines: a row's Save wrote the tab, not the row.
  The Library gets polish, no new UI: no folders, search or drag to reorder.
- **Rename (Matt, Dec 31; 620, 624),** alike in the Talents library and the Menu's saves: a button on the row, just
  left of Load, not under "…" (624: the Library has the room; Delete stays there, even alone; a checkpoint not kept has
  Keep in its place, 632). A row keeps to one line: a long name is cut, its hover giving it whole, never a button. The box takes the whole row, the
  name selected and no other button showing; Enter or a press elsewhere keeps the name, Esc cancels, a blank or
  unchanged one changes nothing, one another entry has is refused (a kept
  checkpoint's becomes "name (2)", 632). What it does to `load` lines:
  [programs-library.md](programs-library.md), *A rename follows into the lines*.
- **Load asks once when it would lose work (Matt, Dec 31; 620).** Over a tab with unsaved edits, a draft too, a row's
  Load turns to "Discard edits?" and a second press loads; ~3 s or a press elsewhere disarms it. With nothing to lose
  it loads at once. *Default (620):* so does opening another tab.
- **By name (Matt, Dec 31; 620).** The Library and the `load` pickers list programs by name, capitals aside, numbers by
  size (Phase2 before Phase10), the startup program first, so names with a shared prefix sit together. Display only.
- **Library tints (Matt, Dec 18; 402).** Only the source row is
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
