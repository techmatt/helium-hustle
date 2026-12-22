# The Programs view: instruction list and rows

The Programs view's All instructions list and its Blocks rows (334). Rulings:
[rulings/programs-instructions.md](../rulings/programs-instructions.md), *All instructions panel* and
[rulings/programs-editor.md](../rulings/programs-editor.md), *Program rows*. The right column of both modes (352), top to bottom: the Variables panel
([programs-variables.md](programs-variables.md)), the Library (below) and All instructions,
which fills the rest; the main area holds only the program.

## The instruction list

`web/src/ui/Instructions.tsx`, right of the program in both modes (Text and Blocks), the one
place to add a line there: Blocks has no Add bar, nor the right column's at-a-glance program
(348: Build is also a Commands card). The engine lists it (`program_text::instructions`, wasm
`program_instructions`), grouped: Commands, Build, Pads, Buildings on/off, Timeline,
Research and projects, Metaprogramming, Control flow; the groups flow in two columns (359), a
group never split between them.

- **One entry per instruction shape**, so the list's length doesn't grow with buildings,
  research or projects, an optional part in brackets on its one entry (359):
  `build <building> [up to N]`, `buy land [up to N]` (388: inserts plain `buy land`), `load pads [good]`, `launch pads [good]` (393: each inserts the plain line, every pad),
  `set pads <good> [up to N]` (shorthand: it inserts `up to 2`, N being required), `run <building> N`, `set mass driver <good>`,
  `focus <track>` (420: it inserts one track; more are typed, `focus industry, society`), `pick <part>`, `send science N%`, `pay atlas [N%]`,
  `research <research>`, `research cheapest`,
  `fund <project> [N | max]` (405: inserts `max`), `load "<program>" into <tab>`,
  `load {<lines>} into <tab>` (410: inserts the first plain command inline, `load {idle} into A`),
  `assign processors <tab> <N | all>`, `load talents "<setup>"` (360: once the Cortex
  is open), both listed with an empty library too (391: naming its one dropdown entry,
  `<no saved programs>` / `<no saved talents>`), `set speed <speed | pause>` (its
  choices the speeds the player has), `retire`, `if <reading> <comparison> N`,
  `while <reading> <comparison> N` (360: no "[and | or …]"), `else` and (438) `else if <reading> <comparison> N` (each only where it fits at the caret),
  `#`. Commands stay concrete, one entry each (a short fixed list), but (393) the pad
  commands, which are the Pads group's two entries, and a family's: `overclock <mining |
  factories>` in Commands and `fund <ideology> [up to rank K]` beside `fund <project>`, each inserting its
  first command's line (`fund nationalists`). In Blocks a pad row has a good dropdown
  (all, or one good, once program logic is open) and a Fund or Overclock row a dropdown
  of its family's commands. No old form is listed (they still read:
  [rules/programs-text.md](../rules/programs-text.md)).
- **Inserting a shape** adds its line filled with defaults: the first thing it can name,
  preferring one usable now (a building or research affordable, a row's part reached and
  unpicked); counts and amounts 2; `send science` at the funnel's share now; an `if` at
  `> 0`; `while credits < 1000`. In Blocks the row's dropdowns pick the rest; in Text, its
  words. A shape with nothing usable to name is left out, as is anything locked this run;
  a locked choice picked in a row is amber as before.
- **The filter box** at the top matches every word typed against shapes' words and things'
  names: "solar" lists `build solar panel`, filled in, each
  inserting itself and hovering its own card. Enter inserts the first match; Escape clears.
- **Colors (387)**: each entry in the Text mode's colors, so the list is their legend. The
  engine cuts a line by look (`program_highlight::tokens`, wasm `program_tokens`): control
  flow, the leading verb or command, named things (a resource in its own color, `--res-<id>`),
  numbers, variables, `#` comments; a shape's `<slot>` colors as a thing (`<comparison>`
  plain, as signs are), its `N` as a number. The Variables panel's names take the variable
  color, completing the legend (the list has no variable shape).
  In Text mode the text area's text is clear over a colored copy (`codeColors.tsx`); a line
  the last parse left red stays plain. Colors: `--syn-*` and `--res-*` in `style.css`, both
  themes, held to 4.5:1 by `contrast.mjs`.
- **Hover**: beside the list (to its left, else its right), never over it or the hovered
  line: a note, "Insert below the cursor: <the line>", and under it the entry's card. A
  shape with a thing slot shows its verb's own card (420; the engine's `help:<id>`, a title
  and the panels row `programs.<id>_help`): what the verb does, whatever it names, never one
  choice's card; an entry naming no thing with a card (424: `buy land`, `set pads`, `pay
  atlas`, `load "<program>"`, `assign processors`, `set speed`, `if`, `while`) has one too,
  its filter matches with it. A filled-in line (a plain command, a filter match such as `focus industry`)
  shows the card of what it names (the Commands, Buildings, Research or Projects panel's,
  live; a track's, a part's: `earthTechCards.tsx`). `load pads`, `launch pads` and `set mass driver` keep their one
  card (the command's, the Mass Driver's: the same whatever good is named). Measured after each
  draw and kept inside the window, a tall card near the bottom shifted up
  (`helpPlace.ts`, `besideList`). A project's card is the Projects panel's width, every
  funding button inside it.

## Project cards

`Projects.tsx`'s `Project`, the same card in the Projects panel, the Saga panel and the
list's hover: the building card's layout. The picture under the title beside the effect
lines and the status; the description full width below them; then the funding rows, full
width. Each effect reads as a full sentence the engine writes (`EffectGroup.sentence`,
`view::effects::project`): "Blueprints research you bought earlier this timeline costs 20% less." The
Ships group's compact cards keep their short form (no picture or effect lines).

## Program rows keep their height

A row never changes height for its status, running or paused, so editing never moves rows
under the pointer: in Blocks and in the right column's list alike (`ProgramLines.tsx`), no
reason line under the row. A failed, unparsed or locked row is tinted in place (red, red,
amber) and its reason is a compact slot on the row's own line, cut short with an ellipsis: a
build's "have N" slot becomes "needs <icon> 154", a command's name is followed by
"· needs <icon> 154" (in the right column the row's progress bar narrows to nothing before
the name is cut; 398), an unparsed line says "not valid here", a locked one "locked". The full
message ("needed 154 Credits, had 100", the engine's lock reason) is in the row's hover.

A Build, Research, Command or Fund row's hover (401; in Text the row's name token, found
under the pointer in the colored layer, `TextEditor.tsx`) is the card the Buildings /
Research / Commands / Projects panel draws for that thing (`HelpCard.tsx` `ThingCard`,
`CommandCard`; the panel's own component, `readOnly`: no buy, switch, sell or fund buttons),
the row's status above it and, when locked, "Locked: requires X" below (the view's
`requires`, else `locked`; 437: a Fund row whose project isn't open, never a locked line,
shows it too). A Focus or Pick row (424) shows the same way the text cards of
what it names (`earthTechCards.tsx`): one card per named track, several ending in a sentence
naming them all (in Text every track token opens it), and the part's card; while the view
has no Earth Tech (`lineThing`), the plain hover. Other rows keep their plain hover.

A Focus row's target in Blocks (420; the view's `multi`) is one toggle per track on the row's
line, the ticked ones filled (`ProgramLogic.tsx` `MultiTarget`, `multiTarget.ts`); the last
ticked one stays, since the line names at least one.

In Blocks (388) an `up to` line whose target is held now (`build ... up to N`, `buy land up
to N`, `set pads ... up to N`, a Fund row's "up to rank" box, 431; the view's `targets_met`, the test `until done` uses) has its
editor box tinted light green, in an `until done` block or not; other lines never are (their
done is per pass). Buy Land's row has Build's "up to" field (empty: buy every pass) and a
"have N" slot, the land owned in all. An `if` or `while` clause's state now is a small filled
box, dark green true, dark red false (its value in the hover).

**A command row's hover is the command's card** (Matt, Dec 12; 344): the help card titled
with the command's name (× its repeat count), the row's status ("Today: failed.
Needed …") under the title, then its costs and gains as the Commands panel's card draws them
(`Commands.tsx`, `CommandFlows`: each resource's icon, costs red, gains green, boredom with
its axis), "Each run" then, for a count over 1, the totals of that many days on one processor. The one component for
every hover naming a command (`helpText.ts`, `commandHelp`): Blocks and right-column rows,
the row's name, the Text mode's note column, the Commands panel's Add button.
In the narrow right column the slot keeps 3.5em on every row that can fail, and a longer
reason gives way before the editors do, so they wrap the same whatever it says (341).

**Over the cap.** When the need passes that resource's storage cap (the engine's judgment:
the shortfall's `ShortView.cap`, set only then, 345), waiting never meets it: the
slot reads "needs <icon> 30 · cap 20", the row is tinted amber instead of red, and the hover
adds that the storage holds at most 20, so it needs more storage, not waiting.

## Mode and conditions

The view opens in **Blocks** for a new player and whenever no mode is stored; it remembers
the last mode picked (`hh-programs-mode`, a browser preference), Text one click away.

**Tab and Shift+Tab** (390) indent and un-indent. In Blocks they move the selected row as its
⇥ and ⇤ buttons do (`programEdit.ts`, `indentRow`): a block line takes its body along, a move
the nesting rules refuse does nothing, and the selection follows the line; a typing field,
or a control elsewhere reached by keyboard, keeps its Tab. In Text, over selected lines each
gains or loses two spaces (`indentText`; Shift+Tab also un-indents the caret's line); with
no lines selected Tab types two spaces.

An `if` or `while` row is edited in Blocks even when it names a variable: its reading
dropdown (431: under group titles, the view's `section`) lists the program variables (the view's `variables`, e.g. PHASE) after the built-in
readings, and its value box and `%` box take a variable's name as well as a number
(`credits < RESERVE`, `run day % CYCLE`; any case, sent as the clause's `var` or
`modulo_var`), as the Text mode reads them. A name the table lacks is refused and reverts.

## The Library

Saved programs live in the Programs view (Matt, Dec 12; 344), a **Library** list in the
right column under Variables, in both modes (`Library.tsx`; 352). Its header folds it and
shows the count saved ("Library 3"; 360: no cap, the list scrolls); on top, "Save Program X as [name]
**Save**" (the tab open in the view, as a new slot); then each saved program as a row with
its line count, **Load** (into that tab), **Save** (that tab's lines over it, keeping
the name; 395: beside Load; 402: was Overwrite) and a **…** menu opening under the row: **Startup** (once Bootstrap is built;
the startup program's row is tagged "startup"), **Rename** and **Delete**. Its preview card shows only on the
saved program's name, titled with that name ("Program A, run 1"), then its lines
(`loadoutHelp`); the buttons show none. In Text mode a save applies an open draft first
(399). **The tab's source** (402): each tab remembers the Library program it was loaded from
or last saved to (the engine's `source`); its tab reads "Program B (BasicStart)", with "*"
inside the brackets while it has unsaved edits (the engine's `unsaved`), the name cut with
"…" past 12em. A tab an inline `load {...}` line filled reads "Program B (inline)" (410: the
engine's `inline`; no source, so Ctrl+S goes to Save-as). In Blocks the Load row's program
picker ends with **code…**: it shows a text box for the inline lines (`;` between), read on
Enter or leaving the box as the engine reads `load {...} into <tab>`; code that reads becomes
the row, code that doesn't stays in the box, "doesn't read" beside it and the engine's reason its hover. Only that row is tinted (light green clean, yellow unsaved), and its Save
saves at once; another row's Save reads "Overwrite?" on a first press and saves on a second
(~3 s or a press elsewhere disarms). **Ctrl+S** (Cmd+S; the letter S on any layout, 429) saves the open tab over its source,
holding off the browser's dialog; with none, it focuses (unfolding) the Save-as name box.
Blocks' Build, Research and Fund dropdowns list their choices under `<optgroup>` headings,
the Buildings, Research and Projects panels' sections in their order (`pickerGroups.ts`). The game screen's right column keeps the running program, its
processors (−/+) and Reset, and an **Editor** link opening the Programs view on its tab. The
view's own tabs end with the same ⚙N badge, and the open tab's "N assigned (M free) − +"
sits beside Restart (418; `Processors.tsx`, one component for both places).

**The library is the player's, not a save's** (Matt, Dec 18; 396, a debugging special case
since Dec 12): it is career state in the engine, and the web client keeps the player's copy
in browser storage (`hh.library`, `store.ts`). Each change to the game's library is copied
there; a game just started or loaded (a new career, a save, restart point or checkpoint
loaded, a page reload) whose library differs takes the stored one whole, by one engine
action (`import_library`, logged and replayed as any), then the page's own startup mark by
`set_startup` (435: [programs-verbs.md](../rules/programs-verbs.md)). One the engine refuses is kept aside (`hh.library.refused`) and
the game's own stands. Its file, with the Talents library's, is the Menu's Export and Import
libraries ([menu.md](menu.md)).
