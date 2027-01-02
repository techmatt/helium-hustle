# Program hovers: what each word is, or comes to now

Point at a word of a program and a hover says what it is, or what it comes to now (Matt, Dec 26; 512).
The Text mode has it on each word; Blocks says the same on its row's boxes, from the same code. The
row's own hover (its card, last result and lock): [programs.md](programs.md), *Program rows keep
their height*.

## What says what

| Point at | It says |
|---|---|
| A building's name (`build`, `run`, `set mass driver`), a research item, a project, a command | Its panel's card, with "Locked: ..." when the line is locked |
| `sell ...`, `buy ...`, `promote ...`, `fund <axis>` | The command's card, with the stock of what it sells or buys (Promote: its demand too; Fund: the rank) as its status line |
| A track, a part or (664) a Chorus Tech pick (`focus`, `pick`) | Its text card; a Focus line's tracks share one |
| A reading in an `if`, `else if` or `while`, or in a variable line | "Industry Tech level: 0 now". `owned`, `researched` and `complete` add the card of what they name |
| A resource with a cap | "Energy: 40 of 100 now, 40% full", whichever unit the line uses |
| `<reading> % N` | "Run day 45; 45 % 7 = 3" |
| `if`, `else if`, `while` | Whether the condition is true now (what its last check read is the row's own hover's, 614); with one part its reading's value, with `and` / `or` each part as "True: ..." or "False: ..." |
| A variable, wherever it stands | Its value now; if it holds a resource or a project the player has met, that card too; (616) on a `load` line, what that text names, or that nothing is saved under it |
| `var`, `timeline var`, `forever var` at a line's start (615) | How long the value of each of the three lasts, `timeline var` left out before Act 2 |
| A list's name | Its entries, and the one in use in a line that looks one up |
| `up to N` | "Have 6 of 10 now", "Rank 2 of 5 now", or "Completed 1 of 3 now" |
| The number of `set pads` (569) | One good's: "Have 3 of 5 now", though a line short of N is done. `all`'s: the split it comes to with the pads there are |
| The number of a `reserve` line, its `on` or `off` (663) | "This line keeps 1,000 Credits in reserve", and that reserves are off while they are; whether reserves are on or off now |
| `load pads` naming no good | That it loads any good, in the loading priority's order, on the command's card |
| `all`, `max` | The number it comes to now: runs, processors, or the daily rate of each cost |
| A good (`set pads`, `load pads`, `prioritize`, `set mass driver`; not its `no cargo`) | Its Resource card, with its stock and its demand |
| A resource a `fund` line names, or a name a variable is set to or compared with | Its card, a resource's with its stock |
| `land` in `buy land` | The land owned in all |
| A program's letter, or `this` | The processors on it; `this` also which tab it means here |
| `load "<program>"` | The saved program's preview, or that no saved program has that name |
| `research cheapest` | The item it would buy now, with its card; with `below N`, that no research below N Science is on sale when only dearer items are |
| The share in `send science N%`, `pay atlas N%` | The share sent now |

Words inside a `load {...}` line's braces have the same hovers. Other words (`else`, `build`, `up to` with no
number read yet) have none.

**A good's demand** is what the Launch Pads panel shows: the number once Market Awareness is
researched, else the tier. The panel leaves speculators out, and the `demand` reading counts them
([programs-readings.md](../rules/programs-readings.md)), so the two can differ during a wave.

**Nothing is given away.** A reading with no value now, or of something the player hasn't met, says so and
why, with no number and no card; `if` and `while` then leave out whether it is true, and a `fund` line's
`max` or `up to N` says no number of a project not met, nor `max` a rate of one not open or done (516). A `research` or `fund`
line's item not met has no card, only the line's reason if it is locked (665; met: `career::research_met`, `project_met`). On a locked line every word but a good or a variable gives the reason in place
of a value.

## How it works

`hh-core`'s `program_hovers.rs` reads one line, on demand, and gives each hover's place in the
text, its part (`role`), its card and its sentences: rows of `content/panels.json` (`now.*`) with
what fills them. The values are the interpreter's own functions and the panels', so nothing
is worked out in the client. It is display only: the view, saves and the sims don't hold it.
`programHovers.ts` writes the numbers as the panels do.

- **Text** (`textHovers.tsx`): the text area takes the pointer, so clear marks lie over the words of
  the line under it, in the colored layer. Only that line is read, again after each day, so a long
  program costs typing nothing. Typing, scrolling, pressing or dragging closes the card; a red line,
  and any line until the text just typed is parsed, has no hover on its words; a red line's note has its
  own ([programs-text-mode.md](programs-text-mode.md), *A red line's fix*).
- **Blocks** (`ProgramLogic.tsx`, `nowTip`): a box names its part of the line (`data-now`), read as the card
  is drawn (`HelpCard.tsx`, `dataOf`), over what the box takes. A line shown as text there has Text's
  own, read while the pointer is on it.
