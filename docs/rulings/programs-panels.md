# Rulings: program variables and the Programs view's right column

Part of Matt's standing rulings ([index](../rulings.md): what **locked** and **default** mean).
Split from [programs-editor.md](programs-editor.md) (391; 402: the tab lights): program variables and the
Variables panel, and the right column (Variables, Library, All instructions). The editors
and gutter: [programs-editor.md](programs-editor.md); the instructions panel:
[programs-instructions.md](programs-instructions.md).

- **Variables (Matt, Dec 10; 328; types: Dec 24; 487).** Named values make programs readable and let one
  program steer the others (a director tab). Kept simple: names in capitals (digits and
  underscores too); one table shared by all tabs; no general expressions. **Types:** number
  (the default), ideology, resource, project (ships are projects), chosen as it is created; room for
  more later (building, track, saved program). The **Variables** panel (352: atop the right column) is
  the only place one is created: name, type, start value; a row shows its type, start and live
  value, names as the game writes them. A type changes there, refused while any line names the
  variable, as Remove is; the start value resets. Every run starts from the start values. No
  header lines: text never makes a variable or changes a start value (a list is no variable: 496,
  [programs-lists.md](programs-lists.md)).
  **One rule:** a line with a variable in its target does exactly what the same line would with that
  name typed in, by its value when the line runs; what an earlier pass set stays. `fund X` funds by
  X's type. Readings of an ideology, resource or project take one; names compare by `=` only. The
  wrong type is red, naming the type; the right type with the wrong value fails as it runs, the
  reason beside the line. **`X = value`** (no `SET`, no alias: it reads red with the new form) costs its
  day and repeats per processor; X's type says what the right side means; `+` and `-` for numbers.
  A line naming an unknown variable is red, saying to add it in the panel. A saved program carries its
  variables' types and start values; loading adds what the table lacks, never overwriting; lines another
  type doesn't fit are red. Blocks shows a line naming a variable read-only, except an `if` or `while`
  (Dec 12). Unlock: Metaprogramming (Dec 22; 452), always with Cheats. The sim's files declare
  theirs apart from the program text (`@var`).
  *Defaults (328):* the table is one per career, kept like the library; the unlock is a career flag, so
  it carries into a super timeline; a variable may be a repeat count; a `load` line leaves the
  fixed program challenge alone, a panel edit after day 0 breaks it; a name is at least two characters and
  never a game name (`AEGIS`); editing a start value sets the current value too; a line whose
  reading reads nothing fails and leaves the variable; a count or `up to` at 0 or less is done; the panel
  shows once variables are open or while any exist.
  *Defaults (487):* a wrong value is one failed run a day, at no cost; the dropdowns list the resources
  and projects seen this career; a red line reads by itself once its variable is added;
  a resource variable beside a number is its stock.
- **The right column (Matt, Dec 13; 352).** The Programs view's right column is, top to
  bottom, **Variables**, **Library**, **All instructions**; the main area holds only the
  program. Variables is a compact table (name, type, start, current value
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
- **Line results this pass (Matt, Dec 20; 413).** Each executable line keeps its most recent
  result this pass: **success** (it did its job; a build or buy already at its `up to` target
  counts; 417: a `buy` that bought none because already full), **partial** (a Sell or Buy
  that did only part of its count; 417: "partial: bought 1 of 3, at cap",
  [programs-blocks.md](programs-blocks.md)), **failed**
  (unaffordable, locked, refused: whatever the rules call a failure); not run yet this pass,
  none. Blocks that never fail (`if`, `while`, `until done`) get none of their own; inside
  Until done each pass overwrites the results of the lines it re-runs. All clear when the
  pointer wraps to the top (and on a load or reset). Display only: never saved, never
  changing the sim. Shown by tinting the row's existing ⠿ drag handle (green success, amber
  partial, red failed, its usual grey with none), its hover the reason; no new elements, borders
  or columns, so no row changes width; the orange current-line border and pink can't-run
  background stay.
  *The whole row says it (Matt, Dec 23; 468):* the row's own hover, in the right column and in Blocks,
  gives the same last result this pass and its reason ("Failed this pass: you have 2 pads, and this
  line needs 3."), at every speed; a line not reached, "Not run yet this pass."; Text's gutter and
  notes the same. A failure gives its real reason, never "couldn't run". *Matt, Dec 23
  (468, amendment #17392):* a block line's row says its last check ("Last check this pass: true."), its handle
  still grey; after a reload every row reads "Not run yet this pass." until its line runs.
  *Matt, Dec 20 (413's design question, both as asked):* the wrap marks the pass over and the next
  day's step clears it, so the finished pass shows whole while the pointer waits at
  the top (cleared at the wrap itself, the last line's result would never show); Restart,
  Reset, a load and a reloaded save clear at once. Partial is any repeated command line whose
  pass ran some runs and not others (430: also one day's runs, some doing something, some failed or
  skipped); a run the tab light counts neither full nor failed (an
  output past its cap, no pad ready, a `load` held back) is amber "skipped"; a `pick` or
  `fund` waiting is success; a locked line passed over is red "failed: locked (...)".
- **Breaks (Matt, Dec 20; 416).** *Break on load failure:* a global setting in Menu →
  Settings, on by default, kept with the other settings. A `load "<program>" into <tab>`,
  `load {lines} into <tab>` or `load talents` line whose result is failed (red, 413) triggers
  it, and so does a load into a tab held back by that tab's unsaved edits (Matt, Dec 21; 441:
  the line stays amber and done, play unchanged); no other amber skip does, nor any other
  verb's failure. Once per line: after a break the same line doesn't break again until that line or
  its program changes, or the run restarts; a held-back one also once that tab's unsaved edits
  are gone (saved, discarded or otherwise) and new ones hold it back (441). *`breakpoint` (amendment #15805; named `break` until 463):* a Control Flow line,
  text `breakpoint`; free like a note (never the day's line, so it never shifts timing); fires at the end of any
  day a program passes it, whatever the setting (its card: "pauses the game at the end of any
  day a program passes it", Matt, Dec 20; 429); allowed inside `load {…}` braces, named on
  the inline load's card (Matt, Dec 20; 429). *Either break:* pauses the game (as Space would); opens
  Programs on the tab holding the line, scrolled to it, the line highlighted as the current
  line, a load's reason beside it; a notice at the top, "Paused: load failed —
  <reason>.", "Paused: load skipped — Program B has unsaved edits." (441) or "Paused: breakpoint",
  no link to Settings. Never in sims or headless runs; still
  with Autoplay on. During a space battle (Space locks its view) it pauses at once and opens
  Programs when the battle ends. Neither touches the hands-off marker. *Defaults (416):* the
  page pauses at the end of the day the line failed or was passed (the engine plays whole
  days); a jump or the autopilot never breaks; the once-per-line memory is the page's, so a
  reload, a loaded save or a new career breaks afresh; the highlight lasts while paused on
  it and the tab's lines are unchanged; a break opens Programs in the mode last used (Text
  frames the line too); the pause is no player speed change, so a Text draft is not applied
  (391). A `breakpoint` firing never counts against the fixed program challenge; adding or
  removing one after day 0 is still a program edit that ends it, no exemption (Matt, Dec 20).
  *Defaults (441, staging questions unanswered):* the notice names the tab "Program B", as its
  light does, without its Library program; a line's failures and its held-back skips are
  remembered apart, so it may break once for each; on one day a failure breaks before a
  held-back load, and either before a `breakpoint`.
- **Program tabs at a glance (Matt, 2026-11-26; from programs-editor.md, 402).** Each of the right column's program tabs
  shows its processor count beside its number (`1 ⚙2`); a tab with none shows just its
  number, dimmed. A tab with processors has a status light left of the number, judged on
  the last day played, by its runs (430): green, every run in full; yellow, some runs were short, failed
  or skipped; red, nothing useful ran (empty, no runs today, every run failed, or a line
  that doesn't read). Its hover says why ("2 processors · 6 of 8 runs in full · Load
  Pads: short on energy"). The engine judges it (the view's `status`, from a per-day
  tally of runs); the open tab's "N assigned (M free)" line stays. *Defaults (114):* skipped
  is an output that would pass its cap or `load`/`launch pads` with no pad ready (another verb with its goal
  met is done, in full); a
  failed run is short (no command runs part way); a locked line or a processor not running (Data Centers unpaid)
  makes it yellow too; no runs (also before the first day with processors) is red; an
  edit keeps the day's tally; the hover names the first line in trouble, in line order. *Default (393, replacing 114's "counts as run"):* every pad line with nothing to load or
  launch is that skip, the old command lines too.
  *Default (293):* `pick` on a row not reached yet is gray "skipped", counted in full and
  not named as trouble in the hover.
- **Processors on the Programs view's tab row (Matt, Dec 20; 418).** Each Programs-view tab
  ends with the right column's badge (the same ⚙N and styling, one component): "● Program A
  (PhaseB) ⚙1"; a tab with no processors shows none, as on the right. The open tab's "N
  assigned (M free) − +" control (the right column's, reused, its ", R running" note too) sits
  on the tab row beside Restart and changes that tab's processors. Only the tab row changes:
  program rows don't reflow; in a narrow bar the tabs wrap, Restart and the control stay on
  one line (amendment #15873).
- **General hovers in All instructions (Matt, Dec 20; 420).** A parameterized entry's hover
  describes the verb, not a default choice: `focus <track>`, `pick <part>`, `buy <resource>`,
  `promote <good>`, `overclock <mining | factories>`, `fund <ideology>`, `build <building>`,
  `run <building> <N | all>`, `research <research>`, `fund <project>` and `load talents "<setup>"`
  each show a short text card (content/panels.json, `programs.<id>_help`), worded by
  [text-rules.md](../text-rules.md) (rule 15, "This line buys…"; amendment #15921; Matt, Dec 26, 504: "you" as the
  subject, rule 1, is for story text and doesn't reach these). The specific card
  (Focus: Industry) still shows on a line that names one: a filter match in the list.
  *Default (420):* `load pads [good]`, `launch pads [good]` and `set mass driver <good>` keep
  their card (the command's, the Mass Driver's), which is the same for every good.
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
