# Rulings: the program editor

Part of Matt's standing rulings ([index](../rulings.md): what **locked** and **default** mean).
Split from [programs.md](programs.md) (293): the Programs view and its two modes, the gutter,
the rows and the right column's program panel. The language itself: [programs.md](programs.md).
The All instructions panel and the pickers: [programs-instructions.md](programs-instructions.md).
A tab's unsaved edits and source program: [programs-tabs.md](programs-tabs.md) (both split
off in 426). Variables and the right column (Variables, Library, All instructions):
[programs-panels.md](programs-panels.md) (split in 391).

- **Programs view (2026-11-23, replaces the Text editor's button and title).** A
  **Programs** nav tile opens a full-width takeover titled "Programs" on the active
  program; the Commands tab and the right column's at-a-glance program stay. **Text |
  Blocks**, both first-class, edit the same program: the game is beatable without typing
  (everything the text says, `if`/`else`, repeats, every instruction and its numbers,
  builds in Blocks). The view remembers the last mode; a new player starts in Blocks.
  Blocks is the block editor, controls minimal (add, drag, indent, delete, number fields).
  *Defaults (071):* the mode is a browser preference (localStorage), not game state; Blocks
  edits apply at once (as the right column), Text as *Text mode* says; a Blocks row is
  selected by a click; a note's text is a field; a panel `if` or `while` goes below the
  selected row at its indent (311; before, after the row's whole block), so it never takes
  lines below into its body.
  *No hint text (073):* the view carries no lines explaining unlocks or nudging the player
  (no unlock hint, no how-to line in either mode, no empty-program hint); the rules they
  described stand. A Blocks number field selects its text on a click or focus, and a drag
  inside it selects text without dragging the row.
- **Text mode (2026-11-22).** The block view's words, `#` notes kept, typing shortcuts fine; red
  and amber lines kept; saved on Apply or leaving; copy/paste is import/export.
  **Auto-apply (Matt, Dec 17; 391).** Paused, edits apply on their own about 300 ms after
  typing stops (Apply's own apply, red lines kept), the button disabled reading "Applied".
  Running, they wait for Apply, leaving Text mode or any game-speed change the player makes
  (a speed button or key, pause or resume included); a program's `set speed` never
  applies the draft. *Defaults (391):* a failed auto-apply shows "The program was not applied" and offers
  Apply again; a program's own pause doesn't apply a draft typed while running (only typing
  starts the timer), Apply offered for it; an auto-apply keeps the text as typed.
  *Default (458):* a block line half typed over waits too, so the program keeps its place in it.
  So does a repeat count or other number still being typed (Matt, Dec 23; 461). *Default (461):*
  still being typed is the caret at it; leaving it or the field applies.
  **Colors** (Matt, Dec 16, 387): control flow, verbs,
  named things (a resource its own), numbers, variables, comments; a red line plain; All
  instructions alike, as the legend.
- **Tab completes in Text (Matt, Dec 23; 461).** Gray text ahead of the cursor shows the rest of
  the word; Tab takes it, typing on ignores it, Esc hides it until the next keystroke. No dropdown and
  no list; where a case isn't plainly right, nothing shows. Only at a line's end, nothing
  selected, the line reading so far; otherwise Tab indents, and Shift+Tab always un-indents. Display
  only until taken; Ctrl+Z undoes it in one step. Never numbers, comparisons, repeat counts or
  notes. It offers only what the pickers and All instructions would now (something bought or done
  this run still); several matches show the first in the game's order. Spec:
  [rules/programs-text-help.md](../rules/programs-text-help.md), *Completion*. *Defaults (461):* `else` before
  `else if`; a word in capitals tries the player's variables first; further readings after `and` or
  `or`, and tracks after a comma, complete too.
- **Click a red line's error to fix it (Matt, Dec 30; 615).** Only the trivial, clear cases, in Text only.
  **A fix is offered only when the game knows exactly one replacement and the line reads with it.** Otherwise the
  error stays as it is. The note then shows the fix itself (such as `add var ACTIVE_IDEOLOGY = rationalist`) and looks clickable;
  the reason the line is red stays in its hover. **Never without a click:** the added colon (492) is the one automatic
  fix; no dropdown, no list of suggestions, no change to Tab completion. One Ctrl+Z undoes a fix, and the text then applies as
  any typed edit does (391). A misspelling is tried first and names nothing unmet; then a missing variable, always a plain
  `var`, never `timeline var` or `forever var`; then an error that gives the exact line. How long each kind of variable lasts is
  one text, shown in the fix's hover, a line's `var` keyword's and the `var` cards. *Defaults (615, staging
  questions unanswered):* a resource's name starts a variable as the resource only where another line uses it as one,
  else as a number; a differing digit is no misspelling. Spec: [rules/programs-text-help.md](../rules/programs-text-help.md), *Fixes*.
- **Blank lines are kept (Matt, Dec 24; 492).** They format a program, so they stay through Apply,
  the Library, `load` lines, game saves, copy, export and import, several in a row too; only those at a
  program's end are dropped, and spaces on one. They do nothing (free, no mark, never the pointer's, in no
  line count, ending no block), and Blocks shows none: each belongs to the line below, moves and goes with it. Changing
  them alone makes a tab unsaved, so they can be saved, but is no program edit (a
  hands-free run stays so) and restarts nothing. A program's `load` of another program is held back by them as by any
  unsaved edit; a `load` of the same program is done (Matt). *Defaults (492):* that `load`
  leaves a tab with unsaved edits unsaved ((493) any other takes the load's blank lines and stays saved). Spec: [rules/programs-text.md](../rules/programs-text.md), *Blank lines*.
- **The line limit is a failsafe (Matt, Dec 24; 492).** `max_entries` is 10,000 (was 128), in braces
  too: nobody should reach it, and nothing sizes itself by it (the sim's author keeps its own 128).
- **A colon ends each line that opens a block (Matt, Dec 24; 492):** `if`, `else if`, `else`,
  `while`, `until done`, and no other (red, saying so). Typing it is optional; the game always
  writes it (Text, copy, export, All instructions, completion), Blocks never shows it. The editor
  adds a missing one when the cursor leaves the line (Enter, an arrow, a click elsewhere), only on a line that reads,
  the cursor staying where it went; one undo takes it out, and it stays out until the
  line is edited; pasted text gets its colons on Apply. *Default (492):* completion adds one to
  `else` and `until done`, where the line is sure to be over, not after a condition.
- **Text indents itself (Matt, Dec 24; 492).** Enter at the end of a block line starts the next a level
  deeper, colon typed or not; after any other line it keeps the indent. Backspace at the start
  of an indented line's text goes back a level. *Defaults (492):* a half-typed block line counts as any other; a level back
  is the indent of the nearest line above that has less. **An `else` or `else if` lines itself up (Matt, Dec 31; 641)** with the
  nearest `if` it can follow, as its colon is typed, or on Enter without one. One undo takes back that alone, and only
  a colon typed again moves it again; only typing does it.
- **One gutter (2026-11-23).** Both modes show run state the same way: green ran, gray
  skipped, red unparsed, amber locked, fired k/10 on `if`s with what the last check read (614), the reasons. A repeated line
  shows one small dot per day of its pass up to 8 (430: a day is a run per processor; green
  done, red failed, gray skipped (at its cap, or no pad ready) as a single line's dot is (124), amber a day
  only some of whose runs went through, hollow pending, filling left to right); above 8, a
  short bar of the same colors with "done/total days, N failed" on hover; a single-run line
  keeps its one dot. *Default (071):* a repeated line shows its current pass, else its last
  (engine display state `Program.repeats`, cleared when the lines change).
- **Repeat counts lead (2026-11-23).** `4x sell cloud compute`; a trailing number is always
  an argument (`run data center 1`, `build solar panel up to 2`, `fund <project> 50`). The
  old trailing count no longer reads (red, its reason naming the new form). *Default (071):* `4X`, `4×`, `4*` and `4 x` read as `4x`.
- **Program rows keep their height (Matt, Dec 11; 334; the right column's list too, Dec 12).**
  In the Programs view and the right column's list a row never changes height for its
  status, running or paused, so editing never shifts rows under the pointer: an error or
  amber state tints the row in place and shows a compact reason on the same line (a build's
  "have N" slot becomes "needs <icon> 154"); the full message ("needs 154, had 100") goes in
  the row's hover. A cost over that resource's storage cap says so ("needs <icon> 30 · cap
  20", amber; the right column below 1600 px: icon and amount alone, Matt, Dec 23; 461) and the hover says more storage is needed, so the player builds storage rather
  than waits. An If or While row in Blocks shows only a small filled box for its condition
  now, dark green true, dark red false (Matt, Dec 17; 388; was ✓ / ✗, Dec 14), no live value
  (360: the value in its hover; 614 shows the last check's, below); Build's "have N" stays. An `up to` line with its target held
  is tinted light green, in a block or not (Matt, Dec 17; 388); so is a `research cheapest` with nothing it could buy
  on sale (Matt, Dec 30; 592). `research <item>` and `pick` have no tint. Every line tinted:
  [docs/ui/programs.md](../ui/programs.md).
  Spec: [docs/ui/programs.md](../ui/programs.md).
- **The note beside an `if` or `while` says what it read (Matt, Dec 30; 614):** "fired 0/10 · energy was
  83", the value its last check compared, in the reading's unit; two conditions show both, a yes-or-no one none. One
  line, nothing to open. Why: a skipped `if` gave the player no way to see why. *Defaults (614, staging
  question unanswered):* Blocks shows the same note in the row's status slot, cut to fit; the narrow right
  column has the reading in the row's hover only; an `else if` has it too.
- **A note keeps its indent (Matt, Dec 31; 619)** under a line that doesn't read, as the red lines beside it do,
  through Apply, saving and loading; Blocks shows the spaces before its `#`.
- **Hovers across the program text (Matt, Dec 26; 512):** in Text, every name, reading, condition,
  variable, target and good says what it is, or what it comes to now, each on its own words; Blocks says the
  same from the same code. Plain keywords have none but a `var` line's (615). Nothing the game hasn't shown is given away: a
  reading with no value says why, with no number. The values are the engine's.
  *Default (512, open):* `sell cloud compute` is one name, so it keeps the command's card, with the stock of
  what it sells as its status line. Spec: [docs/ui/programs-hovers.md](../ui/programs-hovers.md).
- **Program tabs at a glance (Matt, 2026-11-26):** the right column's tab lights, in
  [programs-status.md](programs-status.md) (moved in 402).
- **Compact (Matt, Dec 29; 578).** A long program pushes Events and Recent Activity out of sight, and
  some players only glance at its lines while others use them, so it is a choice: a **Compact** button beside Reset
  and Editor in the right column's panel, **Full** while it is on; one choice for all five tabs, a browser preference, off for a new
  player. The button shows only while the tab's program is taller than the compact height: about 8 plain rows or a
  third of the panel, whichever is less (a program that fits shows at its natural size). The lines scroll inside
  that height; the tabs, the processors and the buttons stay outside it. Switching tabs or turning
  Compact on scrolls to the running line (the top if none is); after that it stays put and never follows the
  line. Rows work as in Full, a drag scrolling the list at its edges, and scrolling past the list's end
  carries on to the panel. The Programs view has none of it. *Default (578):* a page load counts as a tab switch.
  **The picture gives way (Matt, Dec 30; 587):** while Compact is on, the picture at the panel's foot shrinks, whole and in
  proportion, and goes where there is no sensible room, so Recent Activity gets clearly more than its two-line
  minimum and nothing at the foot runs off the window. Full keeps the picture as it is.
- **The program panel and Commands (Matt, Dec 12; 348).** The right column's panel: −/+ sit
  next to "⚙ N assigned (M free)" as part of it; Reset, Compact (578) and Editor stay on the right as the
  program's own actions. No Add row there: existing `if`/`while` lines stay editable in it
  (dropdowns, values, delete, reorder). Commands is the beginner page: Build is a card there
  (a building dropdown, once program instructions open), with a hint line pointing to
  Programs for If, While and other lines that decide what runs next. Buy Land is not a Commands card: it spends
  every credit, so it stays in Programs, the advanced mode that can run any command.
  *Default (348):* the hint shows only once program instructions and the Programs view are
  both open, naming If and While only once `if` is open (before, Buy Land).
  **Logic waits for Programming (Matt, Dec 12, #13081):** until Programming opens the view,
  Build is the only non-command line a player can add, and Conditional Logic opens only with
  Programming, so `if` is never bought before the view that adds it.
