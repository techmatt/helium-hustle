# The Programs view: instruction list and rows

The Programs view's All instructions list and its Blocks rows (334). Rulings:
[rulings/programs-editor.md](../rulings/programs-editor.md), *All instructions panel* and
*Program rows*. The Variables panel above both modes: [programs-variables.md](programs-variables.md).

## The instruction list

`web/src/ui/Instructions.tsx`, right of the program in both modes (Text and Blocks), the one
place to add a line there: Blocks has no Add bar (the right column's at-a-glance program
keeps its own). The engine lists it (`program_text::instructions`, wasm
`program_instructions`), grouped as before: Commands, Build, Pads, Buildings on/off,
Timeline, Research and projects, Programs, Control flow.

- **One entry per instruction shape**, so the list's length doesn't grow with buildings,
  research or projects: `build <building>`, `build <building> up to N`, `buy land`,
  `load pads all`, `launch pads all`, `set pads <good> up to N`, `run <building> N`,
  `set mass driver <good>`, `focus <track>`, `pick <part>`, `send science N%`,
  `pay atlas N%`, `load cortex <setup>`, `research <research>`, `research cheapest`,
  `fund <project> N`, `load <program> into program <tab>`,
  `assign processors program <tab> N`, `retire`, `if <reading> <comparison> N`,
  `while <reading> <comparison> N`, `else` (only where it fits at the caret), `#`.
  Commands stay concrete, one entry each (a short fixed list).
- **Inserting a shape** adds its line filled with defaults: the first thing it can name,
  preferring one usable now (a building or research affordable, a row's part reached and
  unpicked); counts and amounts 2; `send science` at the funnel's share now; an `if` at
  `> 0`; `while credits < 1000`. In Blocks the row's dropdowns pick the rest; in Text, its
  words. A shape with nothing usable to name is left out, as is anything locked this run;
  a locked choice picked in a row is amber as before.
- **The filter box** at the top matches every word typed against shapes' words and things'
  names: "solar" lists `build solar panel` and `build solar panel up to 2`, filled in, each
  inserting itself and hovering its own card. Enter inserts the first match; Escape clears.
- **Hover**: beside the list (to its left, else its right), never over it or the hovered
  line: a note, "Insert below the cursor: <the line>", and under it the card the entry
  names (the Commands, Buildings, Research or Projects panel's, live). Measured after each
  draw and kept inside the window, a tall card near the bottom shifted up
  (`helpPlace.ts`, `besideList`). A project's card is the Projects panel's width, every
  funding button inside it.

## Project cards

`Projects.tsx`'s `Project`, the same card in the Projects panel, the Saga panel and the
list's hover: the building card's layout. The picture under the title beside the effect
lines and the status; the description full width below them; then the funding rows, full
width. Each effect reads as a full sentence the engine writes (`EffectGroup.sentence`,
`view::effects::project`): "Blueprints research you bought before costs 20% less." The
Ships group's compact cards keep their short form (no picture or effect lines).

## Program rows keep their height

A row never changes height for its status, running or paused, so editing never moves rows
under the pointer: in Blocks and in the right column's list alike (`ProgramLines.tsx`), no
reason line under the row. A failed, unparsed or locked row is tinted in place (red, red,
amber) and its reason is a compact slot on the row's own line, cut short with an ellipsis: a
build's "have N" slot becomes "needs <icon> 154", a command's name is followed by
"· needs <icon> 154", an unparsed line says "not valid here", a locked one "locked". The full
message ("needed 154 Credits, had 100", the engine's lock reason) is in the row's hover.
In the narrow right column the slot keeps 3.5em on every row that can fail, and a longer
reason gives way before the editors do, so they wrap the same whatever it says (341).

**Over the cap.** When the need passes that resource's storage cap (the view's `need` and
`cap`, compared for display: `programEdit.ts`, `capUnderNeed`), waiting never meets it: the
slot reads "needs <icon> 30 · cap 20", the row is tinted amber instead of red, and the hover
adds that the storage holds at most 20, so it needs more storage, not waiting.

## Mode and conditions

The view opens in **Blocks** for a new player and whenever no mode is stored; it remembers
the last mode picked (`hh-programs-mode`, a browser preference), Text one click away.

An `if` or `while` row is edited in Blocks even when it names a variable: its reading
dropdown lists the program variables (the view's `variables`, e.g. PHASE) after the built-in
readings, and its value box and `%` box take a variable's name as well as a number
(`credits < RESERVE`, `run day % CYCLE`; any case, sent as the clause's `var` or
`modulo_var`), as the Text mode reads them. A name the table lacks is refused and reverts.
