# The Programs view: the instruction list

The Programs view's All instructions list (334) and the project cards its hover shows. The
view's rows, modes and Library: [programs.md](programs.md). Ruling:
[rulings/programs-instructions.md](../rulings/programs-instructions.md), *All instructions panel*.

## The instruction list

`web/src/ui/Instructions.tsx`, right of the program in both modes (Text and Blocks), the one
place to add a line there: Blocks has no Add bar, nor the right column's at-a-glance program
(348: Build is also a Commands card). The engine lists it (`program_text::instructions`, wasm
`program_instructions`), grouped: Commands, Build, Pads, Buildings on/off, Timeline,
Research and projects, Reserves (663), Metaprogramming (once researched, 452), Control flow; the groups flow in two columns (359), or one where two would wrap an entry (509: below about 1800px, or 2450px with longer forms shown), a
group never split between them.

- **"Show all forms"** (509), a checkbox beside the filter (`hh-programs-all-forms`, a browser
  preference, off): off, each instruction shows its simplest useful form alone; on, its longer
  forms (the engine's `Instruction.forms`) stand indented under it, an `else if` at the cursor under
  `if`. The filter searches every form either way (`instructionRows.ts` `rowsFor`).
- **One entry per instruction shape**, so the list's length doesn't grow with buildings,
  research or projects, an optional part in brackets on its one entry (359):
  `build <building> [up to N]`, `buy land [up to N]` (388: inserts plain `buy land`), `load pads [good]`, `launch pads [good]` (393: each inserts the plain line, every pad),
  `set pads <good | all> N` (569: inserts 2), `prioritize <good>` (560; form: `prioritize <good>, <good>`), `run <building> <N | all>`, `set mass driver <good | no cargo>`,
  `focus <track>` (form: `focus <track>, <track>`), `pick <part>` (664: then each Chorus Tech pick, once it is open), `send science N%`, `pay atlas [N%]`, `pay cipher` (666), `reserve <resource> <N | N%>` and `reserve <on | off>` (663),
  `research <research>` (forms: `research cheapest`; `research cheapest below N`, 523: inserts 500),
  `fund <project>` (inserts the plain line; forms: `fund <project> <N | max> [up to N]`, which inserts `max`, 466: `up to N` on a project that can be built again, and `fund <project> <resource> <N | max> [up to N]`, 470: a choice per project and cost), `load "<program>" into <tab>` (inserts Program A; `this` is typed or picked;
  forms: `load {<lines>} into <tab>`, 410: inserts the first plain command inline, `load {idle} into A`, and `load {} into <tab>`),
  `assign processors <tab> <N | all>` (form: `assign processors <tab> N, <tab> all`), `load talents "<setup>"` (360: once the Cortex
  is open), both listed with an empty library too (391: naming its one dropdown entry,
  `<no saved programs>` / `<no saved talents>`), `set speed <speed | pause>` (its
  choices the speeds the player has), `retire`, `var <NAME> = <value>` (524: inserts `var VARIABLE = 0`, `VARIABLE_2` when that is taken, after the program's last `var` line or as its first, wherever the caret is; forms: `timeline var <NAME> = <value>` and `forever var <NAME> = <value>`, 527, with the same card), `<variable> = <value>` (its card says that `+`, `-`, `*` and `/` change a number by a step: 607) and its forms (496) `<list> = [<entry>, <entry>, ...]` (inserts `LIST = [1, 2, 3]`,
  `LIST_2` when that is taken) and `<variable> = <list>[<number>]` (a choice per variable and list of one type, by `run number`; grayed with none), `if <reading> <comparison> N:`,
  `while <reading> <comparison> N:` (360: no "[and | or …]"; 492: block lines with their colon), `else:` and (438; a form of `if`) `else if <reading> <comparison> N:` (each only where it fits at the caret),
  `until done:` (374), `continue` (always), `break` (463: only where it fits, in a loop), `breakpoint`, `#`. Commands stay concrete, one entry each (a short fixed list), but (393) the pad
  commands, which are the Pads group's two entries, the Buy and Promote groups' one entry each (`buy <resource>`, `promote <good>`; `content/command_groups.json`), and a family's: `overclock <mining |
  factories>` in Commands and `fund <ideology>` (form: `fund <ideology> up to rank K`) beside `fund <project>`, each inserting its
  first command's line (`fund nationalists`). In Blocks a pad row has a good dropdown
  (all, or one good, once program logic is open), a `reserve` row its resource and a box (`100`, `1.5k`, `25%`) or the switch, and a Fund or Overclock row a dropdown
  of its family's commands. The shorter forms Text reads are not listed
  ([rules/programs-text.md](../rules/programs-text.md)).
- **Inserting a shape** adds its line filled with defaults: the first thing it can name,
  preferring one usable now (a building or research affordable, a row's part reached and
  unpicked); counts and amounts 2; `send science` at the funnel's share now; an `if` at
  `> 0`; `while credits < 1k:`; (472) a research item or project `researched` / `complete`, with `not` in a `while`. In Blocks the row's dropdowns pick the rest; in Text, its
  words. A shape with nothing usable to name is left out, as is anything locked this run;
  a locked choice picked in a row is amber as before.
- **The filter box** at the top matches every word typed against shapes' words and things'
  names: "solar" lists `build solar panel`, filled in, each
  inserting itself and hovering its own card. Enter inserts the first match; Escape clears.
- **Colors (387)**: each entry in the Text mode's colors, so the list is their legend. The
  engine cuts a line by look (`program_highlight::tokens`, wasm `program_tokens`): control
  flow, the leading verb or command, named things (a resource in its own color, `--res-<id>`),
  numbers, variables, (616) texts in quotes, a saved name's too, `#` comments; a shape's `<slot>` colors as a thing (`<comparison>`
  plain, as signs are), its `N` as a number. The Variables panel's names take the variable
  color, as the list's `<variable> = <value>` line filled in does.
  In Text mode the text area's text is clear over a colored copy (`codeColors.tsx`); a line
  the last parse left red stays plain. Colors: `--syn-*` and `--res-*` in `style.css`, both
  themes, held to 4.5:1 by `contrast.mjs`.
- **Hover**: beside the list (to its left, else its right), never over it or the hovered
  line: a note, "Insert below the cursor: <the line>", and under it the entry's card. A
  shape with a thing slot shows its verb's own card (420; the engine's `help:<id>`, a title
  and the panels row `programs.<id>_help`): what the verb does, whatever it names, never one
  choice's card; an entry naming no thing with a card (424: `buy land`, `load pads`, `set pads`, `prioritize`, `pay
  atlas`, `load "<program>"`, `assign processors`, `set speed`, `if`, `while`) has one too,
  its filter matches with it. A filled-in line (a plain command, a filter match such as `focus industry`)
  shows the card of what it names (the Commands, Buildings, Research or Projects panel's,
  live; a track's, a part's: `earthTechCards.tsx`). `launch pads` and `set mass driver` keep their one
  card (the command's, the Mass Driver's: the same whatever good is named). Measured after each
  draw and kept inside the window, a tall card near the bottom shifted up
  (`helpPlace.ts`, `besideList`). A project's card is the Projects panel's width, every
  funding button inside it.

## Project cards

`Projects.tsx`'s `Project`, the same card in the Projects panel, the Saga panel and the
list's hover: the building card's layout. The picture under the title beside the effect
lines and the status; the description full width below them; then the funding rows, full
width. Each effect reads as a full sentence the engine writes (`EffectGroup.sentence`,
`view::effects::project`): "Blueprints research you bought earlier this timeline costs 20% less." What a
project makes a day is a production line, as a building's ("+2 Science/day"; 495). The
Ships group's compact cards keep their short form, the same on every surface: the ship's
picture in the same place (its Space screen art; 480), its color and what it beats (542), and how many built, no effect
lines.
