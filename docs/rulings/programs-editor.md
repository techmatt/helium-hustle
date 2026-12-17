# Rulings: the program editor

Part of Matt's standing rulings ([index](../rulings.md): what **locked** and **default** mean).
Split from [programs.md](programs.md) (293): the Programs view and its editors, the gutter,
the instructions panel and the program tabs. The language itself: [programs.md](programs.md).

- **Programs view (2026-11-23, replaces the Text editor's button and title).** A
  **Programs** nav tile opens a full-width takeover titled "Programs" on the active
  program; the Commands tab and the right column's at-a-glance program stay. **Text |
  Blocks**, both first-class, edit the same program: the game is beatable without typing
  (everything the text says, `if`/`else`, repeats, every instruction and its numbers,
  builds in Blocks). The view remembers the last mode; a new player starts in Blocks.
  Blocks is the block editor, controls minimal (add, drag, indent, delete, number fields).
  *Defaults (071):* the mode is a browser preference (localStorage), not game state; Blocks
  edits apply at once (as the right column), Text on Apply or leaving; a Blocks row is
  selected by a click; a note's text is a field; a panel `if` or `while` goes below the
  selected row at its indent (311; before, after the row's whole block), so it never takes
  lines below into its body.
  *No hint text (073):* the view carries no lines explaining unlocks or nudging the player
  (no unlock hint, no how-to line in either mode, no empty-program hint); the rules they
  described stand. A Blocks number field selects its text on a click or focus, and a drag
  inside it selects text without dragging the row.
- **Text mode (2026-11-22).** The block view's words, `#` notes kept, aliases fine; red
  and amber lines kept; saved on Apply or leaving; copy/paste is import/export.
  *Defaults (063):* blanks dropped. **Colors** (Matt, Dec 16, 387): control flow, verbs,
  named things (a resource its own), numbers, variables, comments; a red line plain; All
  instructions alike, as the legend.
- **One gutter (2026-11-23).** Both modes show run state the same way: green ran, gray
  skipped, red unparsed, amber locked, fired k/10 on `if`s, the reasons. A repeated line
  shows one small dot per run up to 8 (green done, red failed, gray skipped at its cap as a
  single line's dot is (124), hollow pending, filling left to right); above 8, a short bar with "done/total, N failed" on hover; a single-run line
  keeps its one dot. *Default (071):* a repeated line shows its current pass, else its last
  (engine display state `Program.repeats`, cleared when the lines change).
- **Repeat counts lead (2026-11-23).** `4x sell cloud compute`; a trailing number is always
  an argument (`run data center 1`, `build solar panel up to 2`, `fund <project> 50`). The
  old trailing count no longer reads (red, its reason naming the new form); saved state is
  unaffected. *Default (071):* `4X`, `4×`, `4*` and `4 x` read as `4x`.
- **All instructions panel (2026-11-23; compact, Matt, Dec 11, 334).** Right of the program
  in both modes, the one place to add there (Blocks has no Add bar, nor since 348 the right
  column): a click adds a line in Text, a block in Blocks, below the caret's or selected
  row. **One entry per instruction shape**, grouped as Commands; Build; Pads; Buildings
  on/off; Timeline; Research and projects; Metaprogramming (Matt, Dec 14, 359: `load`,
  `assign processors`, `set game speed`, `retire`; 360: `load talents`); Control flow, in **two columns** (359).
  **Optional parts in brackets** on the one entry (359; labels are terse shorthand, the line
  inserted the full form, Matt, Dec 14: `set pads <good> [up to N]` inserts `up to 2`): `build <building> [up to N]`,
  `fund <project> [N | all]`, `pay atlas [N%]` (Matt, Dec 14; 360: `if` and `while` without
  "[and | or …]"; `load "<program>" into <tab>` and `assign spare processors <tab> <N | all>` (written
  `assign processors <tab> N`), no word "program");
  `while ...`, `else` only where legal at the cursor, `#`, ...), so the list doesn't grow with content;
  commands stay concrete, but for Buy and Promote, one shape each (`buy <resource>`,
  `promote <good>`, 351). A shape inserts its line filled with defaults, the player picking
  the rest in the row's dropdowns (Blocks) or words (Text). **A filter box** at the top
  matches things by name and inserts them filled in ("solar": `build solar panel`). Only what the player can use right now: nothing locked
  (no amber entries; 2026-11-23, replacing 070's amber default); a locked choice picked in
  a row is amber. Hover: beside the list, never over the hovered line, the note "Insert
  below the cursor" and the live card of the Commands / Buildings / Research / Projects
  panel, kept on screen. Click: a new row below the cursor's line with its indent, cursor
  moved there; an `if` adds an empty indented line with the cursor on it. Spec:
  [docs/ui/programs.md](../ui/programs.md). *Defaults (334):* a shape names its first thing,
  preferring one usable now (a building or research affordable, a part reached and
  unpicked); counts and amounts 2; `send science` at the funnel now; `if` at `> 0`;
  `while credits < 1000`; the filter matches every typed word, a thing by its name; Enter
  inserts the first match. *Defaults (070, 311):* `if` and `while` go in at the cursor
  line's indent (one deeper under a block line; blocks nest since 311), `else` at its
  `if`'s (the deepest that reads), and each gets a body line too; an empty cursor line is
  filled in place. *Defaults (293):* `run <building> N` names buildings with upkeep (376:
  every one unlocked this career, an owned one first);
  the **Timeline** group holds `set mass driver <good>` once a Mass Driver is unlocked (376:
  at any point this career) and,
  once Bootstrap is built and a timeline runs, `focus`, `pick` and `send science`; their
  hovers are the Mass Driver's card and small text cards (the track, the row and whether reached or picked,
  the funnel). *(360)* `load talents` is a Metaprogramming line, no Bootstrap needed.
- **Pickers list everything unlocked this career (Matt, Dec 15; 376).** Goal: design
  programs before things are available right now. Every option list in the editor (Blocks'
  dropdowns for build, run, research, fund, buy, set pads, focus, pick and the like, and the
  instructions panel, Text's autocomplete) lists everything unlocked at any point this
  career, not just what is available now; in Blocks one not available now is greyed but can
  still be chosen. At run time a line naming one not available now is skipped as the
  interpreter already treats a line it can't carry out (no new failure mode). The career's
  unlocked set is saved state; the "Start from Act N" starts fill it with what a player
  would have unlocked by then. *Defaults (376):* noted at each day's end and (386) each retirement (`Career.unlocked`:
  buildings buyable, commands unlocked, research shown, projects open, Earth Tech tracks
  open, resources shown), kept through falls; the reading lists count a resource shown
  earlier; a line's own kind still has to be open (program logic, `if`, Bootstrap, Process
  Telemetry's readings), only its named thing may be from earlier; "skipped" is the
  existing *Locked lines* pass-over (a building, command, research item or project not
  unlocked, shown or open this run);
  the Act N starts are the debug checkpoints, whose careers are played, so their set is the
  player's own; an old save's set starts at its next day.
- **Program rows keep their height (Matt, Dec 11; 334; the right column's list too, Dec 12).**
  In the Programs view and the right column's list a row never changes height for its
  status, running or paused, so editing never shifts rows under the pointer: an error or
  amber state tints the row in place and shows a compact reason on the same line (a build's
  "have N" slot becomes "needs <icon> 154"); the full message ("needs 154, had 100") goes in
  the row's hover. A cost over that resource's storage cap says so ("needs <icon> 30 · cap
  20", amber) and the hover says more storage is needed, so the player builds storage rather
  than waits. An If or While row in Blocks shows only a small filled box for its condition
  now, dark green true, dark red false (Matt, Dec 17; 388; was ✓ / ✗, Dec 14), no live value
  (360: the value in its hover); Build's "have N" stays. An `up to` line with its target held
  (the `until done` test) is tinted light green, in a block or not (Matt, Dec 17; 388).
  Spec: [docs/ui/programs.md](../ui/programs.md).
- **Program tabs at a glance (Matt, 2026-11-26).** Each of the right column's program tabs
  shows its processor count beside its number (`1 ⚙2`); a tab with none shows just its
  number, dimmed. A tab with processors has a status light left of the number, judged on
  the last day played: green, every step ran in full; yellow, some steps were short, failed
  or skipped; red, nothing useful ran (empty, no step taken, every step failed, or a line
  that doesn't read). Its hover says why ("2 processors · 6 of 8 steps ran in full · Load
  Launch Pads: short on energy"). The engine judges it (the view's `status`, from a per-day
  step tally); the open tab's "N assigned (M free)" line stays. *Defaults (114):* skipped
  is an output that would pass its cap or `load`/`launch pads` with no pad ready (another verb with its goal
  met is done, in full); a
  failed step is short (no command runs part way); a locked line or a processor not running (Data Centers unpaid)
  makes it yellow too; no step taken (also before the first day with processors) is red; an
  edit keeps the day's tally; the hover names the first line in trouble, in line order. A
  command line (Load Launch Pads) that runs with nothing to load counts as run.
  *Default (293):* `pick` on a row not reached yet is gray "skipped", counted in full and
  not named as trouble in the hover.
- **The program panel and Commands (Matt, Dec 12; 348).** The right column's panel: −/+ sit
  next to "⚙ N assigned (M free)" as part of it; Reset and Editor stay on the right as the
  program's own actions. No Add row there: existing `if`/`while` lines stay editable in it
  (dropdowns, values, delete, reorder). Commands is the beginner page: Build is a card there
  (a building dropdown, once program instructions open), with a hint line pointing to
  Programs for If, While and other control flow. Buy Land is not a Commands card: it spends
  every credit, so it stays in Programs, the advanced mode that can run any command.
  *Default (348):* the hint shows only once program instructions and the Programs view are
  both open, naming If and While only once `if` is open (before, Buy Land and verb lines).
  **Logic waits for Programming (Matt, Dec 12, #13081):** until Programming opens the view,
  Build is the only non-command line a player can add, and Conditional Logic opens only with
  Programming, so `if` is never bought before the view that adds it.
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
  program as a row with its line count, Load and a "…" menu (Overwrite, Startup, Rename,
  Delete); the startup program's row shows it. Variables and Library fold, their headers
  showing a count ("Variables 7", "Library 3"; 360: no cap); All instructions fills the rest.
  *Defaults (352):* the "…" menu opens as a strip under its row (no popover the list would
  clip); whether each panel is folded is a browser preference, open by default.
