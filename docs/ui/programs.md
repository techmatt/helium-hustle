# The Programs view: rows, modes and the Library

The Programs view's rows (334), modes and Library. Typing in Text (completion, colons, a red line's
click-to-fix): [programs-text-mode.md](programs-text-mode.md). Its All instructions list and the project
cards: [programs-instructions.md](programs-instructions.md). Rulings:
[rulings/programs-editor.md](../rulings/programs-editor.md), *Program rows*. The right column of both modes (352), top to bottom: the Variables panel
([programs-variables.md](programs-variables.md)), the Library (below) and All instructions,
which fills the rest; the main area holds only the program.

## Program rows keep their height

A row never changes height for its status, running or paused, so editing never moves rows
under the pointer: in Blocks and in the right column's list alike (`ProgramLines.tsx`), no
reason line under the row. A failed, unparsed or locked row is tinted in place (red, red,
amber) and its reason is a compact slot on the row's own line, cut short with an ellipsis: a
build's "have N" slot becomes "needs <icon> 154", a command's name is followed by
"· needs <icon> 154" (in the right column the row's progress bar narrows to nothing before
the name is cut; 398), an unparsed line says "not valid here", a locked one "locked". The full
message ("needed 154 Credits, had 100", "locked (requires X)") is in the row's hover.

**The last result this pass** (468; `lineResult.tsx` `passSentence`) is one sentence
wherever a line's result shows, at every speed: the row's hover, its ⠿ handle's, the gutter dot's
and Text's notes' ("Failed this pass: no Mass Driver built."). The engine words it, the notes and
the slots' short forms (581; [programs-results.md](../rules/programs-results.md), *The reason*).
**A line's visible note** (543; `keptNote`) stays
until the line runs again, softer (`.old-note`) from the next day on. The gutter's dots and the row tints still show the last day, or the redraw's days above 10x.

**What hovers in Text** (512; [programs-hovers.md](programs-hovers.md)): every name, reading, condition,
variable, target (`up to N`), `all`, `max` and good, each on its own words, says what it is or comes to now; so do
Blocks' boxes. Plain keywords have none but a `var` line's.

A Build, Run, Research, Command or Fund row's hover (401; in Text its name's) is the card the Buildings /
Research / Commands / Projects panel draws for that thing (`HelpCard.tsx` `ThingCard`,
`CommandCard`; the panel's own component, `readOnly`: no buy, switch, sell or fund buttons),
the row's status above it and, when locked, "Locked: requires X" below (the view's
`requires`, else `locked`; 437: a Fund row whose project isn't open, never a locked line,
shows it too). A Focus or Pick row (424) shows the same way the text cards of
what it names (`earthTechCards.tsx`): one card per named track, several ending in a sentence
naming them all, and the part's card; while the view
has no Earth Tech (`lineThing`), the plain hover, as for research or a project not met (665; `thingMet`). Other rows keep theirs.

**`this` as a line's tab** (442): the tab dropdown of a Load or Assign processors row ends with
`this`, and the row's hover ends with what it means now (`format.ts` `thisTabText`: "this"
means the tab the line runs in: here, Program B.). A line whose braces hold `this` says which tab that is.
An `assign processors` line of several tabs (509) is one text box after the verb (`E 1, C all`), read on
Enter or leaving it; what doesn't read stays there, as in the `load` row's "code…" box. A single tab left in it makes the one-tab row. The ⠿ handle's hover on a load
held back names the tab with the unsaved edits.

A Focus row's target in Blocks (420; the view's `multi`) is one toggle per track on the row's
line, the ticked ones filled (`ProgramLogic.tsx` `MultiTarget`, `multiTarget.ts`); the last
ticked one stays, since the line names at least one. A Prioritize row's (560; the view's `ordered`) is the same, but its
ticked goods come first, in the line's order: a click adds a good last, or takes a ticked one out.

In Blocks (388) a line whose target is held now (`build ... up to N`, `buy land up
to N`, a `set pads` line that would switch no pad (569), a Fund row's "up to rank" box, 431, a `fund` row's project complete, or `up to N` times, 466, a `research cheapest` with nothing it could buy on sale, 592; the view's `targets_met`) has its
editor box tinted light green, in an `until done` block or not; other lines never are, `research
<item>` and `pick` among them. Buy Land's row has Build's "up to" field (empty: buy every pass) and a
"have N" slot, the land owned in all. An `if` or `while` clause's state now is a small filled
box, dark green true, dark red false (its value in the hover). Its row's status slot has Text's note, "fired
0/10 · energy was 83" (614: the days it was true of the last ten, and what its last check read), cut to fit; the row's
hover has the reading whole, and the right column has it there alone.

**`fund ... up to N` and its warning** (466). A Fund row on a project that can be built again (the
target choice's `up_to`) has an "up to" field after its amount, empty for no limit; it goes with a
project built once and with a rate of 0. A plain one inside an `until done:` carries the view's
`warnings` text (`programs::warning`): in Blocks and the right column an amber "⚠ done after the first
one" in the status slot (a failure or a lock takes its place), the whole text in its hover and the row's; in
Text the whole text in amber in the notes column. (616) So does an `if` or `while` comparing a text variable with a
text nothing sets: "⚠ never true". It is not a lock: the row and the dot stay as the line ran.
A Fund row also has a resource dropdown after its project (470): "all", or one of that project's costs; a line for one resource that an ended `up to N` keeps from funding says so in its hovers.

**A command row's hover is the command's card** (Matt, Dec 12; 344): the help card titled
with the command's name (× its repeat count), the row's last result ("Failed this
pass: needed …") under the title, then its costs and gains as the Commands panel's card draws them
(`Commands.tsx`, `CommandFlows`: each resource's icon, costs red, gains green, boredom with
its axis), "Each run" then, for a count over 1, the totals of that many days on one processor. The one component for
every hover naming a command (`helpText.ts`, `commandHelp`): Blocks and right-column rows,
the row's name, the Text mode's note column, the Commands panel's Add button.
In the narrow right column the slot keeps 3.5em on every row that can fail, a longer
reason giving way before the editors (341).
Below 1600 px that slot shows the icon and the amount alone, without "needs" or the cap
(461; `.short-word`): the hover has the rest.

**Over the cap.** When the need passes that resource's storage cap (the engine's judgment:
the shortfall's `ShortView.cap`, set only then, 345), waiting never meets it: the
slot reads "needs <icon> 30 · cap 20", the row is tinted amber instead of red, and the hover
says it needs more of that storage, which holds at most 20.

## Mode and conditions

The view opens in **Blocks** for a new player and whenever no mode is stored; it remembers
the last mode picked (`hh-programs-mode`, a browser preference), Text one click away.

**Tab and Shift+Tab** (390) indent and un-indent. In Blocks they move the selected row as its
⇥ and ⇤ buttons do (`programEdit.ts`, `indentRow`): a block line takes its body along, a move
the nesting rules refuse does nothing, and the selection follows the line; a typing field,
or a control elsewhere reached by keyboard, keeps its Tab. In Text: [programs-text-mode.md](programs-text-mode.md).

**Blank lines** (492) show in Text and never in Blocks or the right column. An entry carries the ones above it (`gap`), so a
drag, delete or indent there needs nothing more; an insert puts them back by origin (`withGaps`). What compares lines leaves them out (`linesKey`).

An `if` or `while` row is edited in Blocks even when it names a variable: its reading
dropdown (431: under group titles, the view's `section`) lists the program variables (e.g. PHASE; 487: and the readings of what each holds) after the built-in
readings, and its value box and `%` box take a number variable's name as well as a number
(`credits < RESERVE`, `run day % CYCLE`; any case, sent as the clause's `var` or
`modulo_var`), as the Text mode reads them. A name no variable has is refused and reverts. A variable that holds a name compares with one, from a
dropdown ([programs-variables.md](programs-variables.md), *The modes*).

## The Library

Saved programs live in the Programs view (Matt, Dec 12; 344), a **Library** list in the
right column under Variables, in both modes (`Library.tsx`; 352). Its header folds it and
shows the count saved ("Library 3"; 360: no cap, the list scrolls); on top, the one place to save (620), "Save Program X
as [name] **Save**": the box starts with the name of the open tab's source (none: "Program A, run 1") and follows both, what is
typed standing until either changes. Save writes over the source, or adds a program under a new name; under another
saved program's it reads **Replace**, one press. Then each saved program as a row, by name (the view's `library_order`), with
its line count, **Rename** (`ListRow.tsx`, [menu.md](menu.md), *The Menu*), **Load** (into that tab; over unsaved edits or a draft it reads "Discard edits?" first and loads on a second press, ~3 s,
a press elsewhere or another tab disarming it) and a **…** menu opening under the row: **Startup** (once Metaprogramming is researched;
the startup program's row is tagged "startup") and **Delete**. Its preview card shows only on the
saved program's name, titled with that name ("Program A, run 1"), then its lines
(`loadoutHelp`); the buttons show none. In Text mode a save applies an open draft first
(399). **The tab's source** (402): each tab remembers the Library program it was loaded from
or last saved to (the engine's `source`); its tab reads "Program B (BasicStart)", with "*"
inside the brackets while it has unsaved edits (the engine's `unsaved`), the name cut with
"…" past 12em. A tab an inline `load {...}` line filled reads "Program B (inline)" (410: the
engine's `inline`; no source, so Ctrl+S goes to Save-as). In Blocks the Load row's program
picker ends with **code…**: it shows a text box for the inline lines (`;` between), read on
Enter or leaving the box as the engine reads `load {...} into <tab>`; code that reads becomes
the row, code that doesn't stays in the box, "doesn't read" beside it and the engine's reason its hover. An
empty box is `load {}` (491), its placeholder "clears the tab" in an inline load's row; just picked, Enter applies it, leaving it doesn't. Only the source's row is tinted (light green clean, yellow unsaved). **Ctrl+S** (Cmd+S; the letter S on any layout, 429) saves the open tab over its source,
holding off the browser's dialog; with none, it focuses (unfolding) the Save-as name box.
Blocks' Build, Research and Fund dropdowns list their choices under `<optgroup>` headings,
the Buildings, Research and Projects panels' sections in their order (`pickerGroups.ts`). The game screen's right column keeps the running program, its
processors (−/+) and Reset, and an **Editor** link opening the Programs view on its tab, once Programming opens that view. The
view's own tabs end with the same ⚙N badge, and the open tab's "N assigned (M free) − +"
sits beside Restart and Clear (418; `Processors.tsx`, one component for both places; what CIPHER holds: [../rules/cipher.md](../rules/cipher.md)).

**Clear** (443) empties the open tab; what undoes it: [programs-text-mode.md](programs-text-mode.md), *Clear and its undo*.

**A loaded program shows from its top** (Matt, Jan 1; 667; `loadedTop.ts`) when loaded into the tab shown (by Load, a `load`
line, a run's start), in Text, Blocks and Compact. Editing, undo and switching tabs keep their scroll.

**The startup program didn't load** (Matt, Jan 1; 667): a red notice over the page's usual one, bold, with a ⚠ and its ×, names the
program and why, and Program A's tab flashes red (here and in the right column; with reduced motion, a red outline) once the
summary is closed. It stays until closed or no longer true (`View.startup_missed`): [rulings](../rulings/programs-startup.md).

**A break on a load** (416, 645; [rulings](../rulings/programs-status.md), *Breaks*): its row stays framed through edits
while the game is paused (`breaks.ts`), and its notice turns from "Paused: …" to "Fixed: this line runs again when you resume."
once the engine's view says so (`broke.again`).

**The library is the player's, not a save's** (Matt, Dec 18;
396): it is career state in the engine, and the web client keeps the player's copy
in browser storage (`hh.library`, `store.ts`). Each change to the game's library is copied
there; a game just started or loaded (a new career, a checkpoint
loaded, a page reload) whose library differs takes the stored one whole, by one engine
action (`import_library`, logged and replayed as any), then the page's own startup mark by
`set_startup` (435: [programs-startup.md](../rules/programs-startup.md)). One the engine refuses is kept aside (`hh.library.refused`) and
the game's own stands. Its file, with the Talents library's, is the Menu's Export and Import
libraries ([menu.md](menu.md)).

## The folder on disk

(621) `vite dev` and `vite preview` keep each saved program as `programs\<name>.txt` and each talent setup as
`talents\<name>.json` in `HH_LIBRARY_DIR`, else `C:\Code\gdrive-sync\helium-hustle\`, else `out/library/` (always, for a
browser under automation, unless the variable is set). **Open folder**, at the end of the Library's header and of the
Cortex's Talents title, shows it in Explorer. A character Windows refuses is `%` and its code (`a/b` is `a%2Fb.txt`), and
of two names alike but for capitals the later is `phaseb (%2).txt`. Replaced and deleted versions: `old\`. A failed
write says so once and is tried again every 5 s. Another PC on the network gets no button and writes nothing. Code:
`web/libraryFolder.ts` (server), `web/src/libraryFolder.ts` (page).
