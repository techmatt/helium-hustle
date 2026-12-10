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
  *Defaults (063):* blanks dropped.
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
- **All instructions panel (2026-11-23).** Right of the program in both modes (no
  search; a click adds a line in Text, a block in Blocks, below the caret's or selected
  row): Commands; Build; Pads; Buildings on/off; Research and projects; Programs;
  Control flow (one `if <reading> > 0` per reading on offer, a per-thing gauge's things one
  entry with a dropdown since 295, one `while credits < 1000` since 311, `else` only where legal at the cursor, `#`). Only what the player can use right now: nothing locked
  (no amber entries; 2026-11-23, replacing 070's amber default). Hover: the live card of the Commands / Buildings panel. Click: a new row below
  the cursor's line with its indent, cursor moved there; an `if` adds an empty indented line
  with the cursor on it; number slots 1, `up to N` owned + 1. *Defaults (070, 311):* `if` and
  `while` go in at the cursor line's indent (one deeper under a block line; blocks nest since
  311), `else` at its `if`'s (the deepest that reads), and each gets a body line too; an
  empty cursor line is filled in place; research and project entries hover their panels'
  cards. *Defaults (293):* Buildings on/off lists `run <building> <count running now>` per
  owned building with upkeep; a **Timeline** group holds `set mass driver` per traded good
  once a Mass Driver is owned and, once Bootstrap is built and a timeline runs, `focus` per
  open track, `pick` per part of a row seen and `send science` at the funnel now, and once
  Bootstrap is built and the Cortex open (a timeline or not) `load cortex` per saved program
  with a Cortex setup; their hovers are the Mass Driver's card and
  small text cards (the track, the row and whether reached or picked, the funnel, the setup).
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
