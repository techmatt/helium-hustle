# Rulings: the program editor

Part of Matt's standing rulings ([index](../rulings.md): what **locked** and **default** mean).
Split from [programs.md](programs.md) (293): the Programs view and its editors, the gutter,
the instructions panel and the program tabs. The language itself: [programs.md](programs.md).
Variables and the right column (Variables, Library, All instructions):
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
- **Text mode (2026-11-22).** The block view's words, `#` notes kept, aliases fine; red
  and amber lines kept; saved on Apply or leaving; copy/paste is import/export.
  **Auto-apply (Matt, Dec 17; 391).** Paused, edits apply on their own about 300 ms after
  typing stops (Apply's own apply, red lines kept), the button disabled reading "Applied".
  Running, they wait for Apply, leaving Text mode or any game-speed change the player makes
  (a speed button or key, pause or resume included); a program's `set speed` never
  applies the draft. *Defaults (391):* a failed auto-apply shows "Not applied" and offers
  Apply again; a program's own pause doesn't apply a draft typed while running (only typing
  starts the timer), Apply offered for it; a header for a new variable no line names yet
  waits for Apply (no half-typed variable is made); an auto-apply keeps the text as typed.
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
  `assign processors`, `set speed`, `retire`; 360: `load talents`); Control flow, in **two columns** (359).
  **Optional parts in brackets** on the one entry (359; labels are terse shorthand, the line
  inserted the full form, Matt, Dec 14: `set pads <good> [up to N]` inserts `up to 2`): `build <building> [up to N]`,
  `fund <project> [N | max]`, `pay atlas [N%]` (Matt, Dec 14; 360: `if` and `while` without
  "[and | or …]"; `load "<program>" into <tab>` and `assign processors <tab> <N | all>` (393: no "spare"), no word "program");
  `while ...`, `else` only where legal at the cursor, `#`, ...), so the list doesn't grow with content;
  commands stay concrete, but for Buy and Promote, one shape each (`buy <resource>`,
  `promote <good>`, 351). A shape inserts its line filled with defaults, the player picking
  the rest in the row's dropdowns (Blocks) or words (Text). **A filter box** at the top
  matches things by name and inserts them filled in ("solar": `build solar panel`). Only what the player can use right now: nothing locked
  (no amber entries; 2026-11-23, replacing 070's amber default); a locked choice picked in
  a row is amber. Hover: beside the list, never over the hovered line, the note "Insert
  below the cursor" and the entry's card, kept on screen (420, 424: a shape's is its verb's text
  card, a filled-in line's the live panel card: [programs-panels.md](programs-panels.md)). Click: a new row below the cursor's line with its indent, cursor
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
  once Bootstrap is built and a timeline runs, `focus`, `pick` and `send science`; the
  hovers of their filled-in lines are the Mass Driver's card and small text cards (the
  track, the row and whether reached or picked, the funnel). *(360)* `load talents` is a Metaprogramming line, no Bootstrap needed.
  **Load with an empty library (Matt, Dec 17; 391):** `load <program> into <tab>` and
  `load talents` are listed (here and in Blocks' pickers) whenever their feature is open
  (unlock gates unchanged), even with nothing saved; then the name dropdown holds one entry,
  "<no saved programs>" / "<no saved talents>", and a line left on it does nothing and is
  done (never stalls `until done`).
- **A program's `load` never replaces unsaved work (Matt, Dec 17; 395).** If the tab a
  `load "<program>" into <tab>` line names has unsaved edits (its text differs from what was
  last loaded into or saved from that tab; an empty tab never counts; text written from
  scratch and never saved does), the line does not load: it is done, the step only, and its
  own tab's light goes yellow with "<tab> has unsaved edits" (the "no pad ready" pattern).
  Saving the tab to the Library, or a manual Load into it, clears the state, and the next
  pass loads normally. A manual Load from the Library still overwrites without a block. The
  state is saved with the game and goes wherever the tab's text goes. *Defaults (395):* a
  line loading into its own tab is held back the same way; a tab already holding the named
  program's lines is done as before (no yellow); an edit undone is not unsaved.
- **An unapplied Text draft counts as unsaved (Matt, Dec 18; 398).** A tab with a Text draft
  typed and not applied yet has unsaved edits for the load block, exactly as applied unsaved
  edits do, until the draft is applied and saved or discarded; the page tells the engine
  (`set_program_draft`). *Defaults (398):* told only when the clock can pass it unapplied
  (typed while running, a failed or held-back auto-apply; paused typing applies in ~300 ms);
  an empty tab's draft counts; a reload drops drafts (they live in the page), so the flag
  clears on load. *Defaults (399):* the Library's manual Load replaces an open draft too
  (the editor shows the loaded lines); its Save and Overwrite apply the draft first.
- **A tab's source program (Matt, Dec 18; 402).** Each tab remembers its source Library
  program: a Load (manual, startup or a program's `load` line), Save and Save-as set it;
  deleting that program clears it; it is saved with the game (`Program.source`). The tab
  reads "Program B (BasicStart)" clean, "Program B (BasicStart*)" with unsaved edits (395's
  state, a draft included), a long name cut with "…"; with no source, plain "Program B".
  **Ctrl+S** (Blocks and Text; Text applies its draft first, as Save does) saves the open tab
  over its source, holding off the browser's save-page dialog; with no source it focuses
  the "Save Program X as" name. The Library's rows: [programs-panels.md](programs-panels.md).
  395's rule stands: another tab saving over the source leaves a clean tab clean. *Defaults
  (402):* a `load` line done because the tab already holds the program sets the source too
  (unless its source holds the same lines);
  a library imported from browser storage keeps a source by name; Cmd+S works as Ctrl+S.
- **Blocks' dropdowns under headings (Matt, Dec 18; 402).** Build, Research and Fund list
  their choices under their panel's section headings, in its order (Buildings' categories,
  Core and Capacity first; Research's categories; Projects' Global, Ships, Forever), a
  heading only where its group lists something; which items show is unchanged; Text is
  unchanged. *Default (402):* command lines get none (the Commands panel has no sections;
  Buy's and Promote's targets are already their own dropdowns); `cheapest` stays on top.
- **Pickers list everything unlocked this career (Matt, Dec 15; 376).** Goal: design
  programs before things are available right now. Every option list in the editor (Blocks'
  dropdowns for build, run, research, fund, buy, set pads, focus, pick and the like, and the
  instructions panel, Text's autocomplete) lists everything unlocked at any point this
  career, not just what is available now; in Blocks one not available now is grayed but can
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
- **Program tabs at a glance (Matt, 2026-11-26):** the right column's tab lights, in
  [programs-panels.md](programs-panels.md) (moved in 402).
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
