# Rulings: metaprogramming lines

Part of Matt's standing rulings ([index](../rulings-programs.md): what **locked** and **default**
mean). Split from [programs.md](programs.md) in 430, since that part was at the size margin.
The lines as implemented: [rules/programs-verbs.md](../rules/programs-verbs.md).

- **Metaprogramming lines (Matt, Dec 14; 359).** Locked until the Metaprogramming research since
  452 ([programs.md](programs.md), *Three researches*). `load "<program>" into <tab>` (360: the
  word "program" dropped), **`load talents "<setup>"`** (360: as the
  Cortex's Load button; refused before the Cortex opens or with no such setup; sim players
  that set talents may use it, their play otherwise unchanged), **`assign processors <tab> N`**
  (360, parked P1: up to N using spare processors, never taking from other programs; was
  refused when fewer were free),
  `retire` and **`set speed <speed | pause>`** (393: was `set game speed`): only the speeds the
  player has (50x and 200x with Accelerated Scheduling, as the buttons); `pause` is a
  breakpoint (the game pauses on the line's day, the player resumes by hand, the program
  going on from its next step; amendment #13469). The story's drops to 1x (355) still win;
  the line speeds up again when it next runs. Sim players ignore it (no play effect). Program
  names are **quoted** in text (a name with a comma reads).
- **Several tabs in one `assign processors` line (Matt, Dec 26; 509).** `assign processors E 1, C
  all`, a comma between tabs. It pools the listed tabs' processors with the free ones, gives the
  numbers first, then `all` gets the rest of the pool; tabs not listed are never touched, the running
  tab included. At most one `all`, in any position; without one the rest stays free. A pool too
  small serves the tabs listed first. The same result on every pass and in any order; done when every
  listed tab holds its share. One day. N may be 0 or a number variable, a tab `this`; a tab named
  twice is red; works in `load {…}`. The one-tab line keeps its meaning. **`all - 1` is not added:**
  its error gives the comma form. Blocks shows the line whole in a text box. `this`
  beside the running tab's own letter fails that day, moving nothing, its hover saying why.
- **`all` and `max` (Matt, Dec 26; 509).** **`all`** is for things you have and could count
  (processors, copies of a building, pads); **`max`** is the highest setting the game allows
  (funding rates). Each line is written with its one right word, and a line typed with the other
  reads and is written back right (`fund picket all` → `fund picket max`, `run smelter max` → `run
  smelter all`). `up to N`, `send science N%` and `pay atlas N%` stay. A new line that takes
  everything picks its word by this.
- **Processors at a run's start (Matt, Dec 21; 436).** "At the start of every new run, one
  processor is on Program A and the rest are free." Every new run: after a retirement (by
  hand, forced or by a program's `retire`), a fall, a won timeline, and Act 2's first run. A
  program that wants more takes them itself with its own `assign processors A <N>` line (the
  startup program's first line, say). Processors gained during a run are placed as before
  (free). Saved programs are not converted. Before: every processor on Program A, which put
  the +3 processors talent's four on it after a retirement. *Defaults (436):* the count is
  the config's (`programs.start_processors`); a scenario's start is not a run start (its
  processors go to Program A, so its programs run at once); the sim players keep every
  processor at work from a run's first day, each its own way (the hands-free sets by their
  hypervisor's lines, the hand leaving one on A as the game does).
- **Inline code in `load` (Matt, Dec 19; 410).** `load {introspect; fund nationalists} into
  B` beside the quoted Library form: braces hold plain lines (commands, verbs and, Matt, Dec 20, 429, `breakpoint`), `;`
  between; no `if`, `while`, `until done:` or other block line (an error on the `load`
  line); each inner line checked as a normal line when written, its error on the `load` line.
  Otherwise a Library load: the unsaved-work guard (395/398), done when the tab already holds
  those lines; no Library source, labeled "Program B (inline)", Ctrl+S to Save-as (402).
  Blocks: the Load row's program picker gains "code…", a text box. *Defaults (410):* no
  notes or nested braces inside, nor more lines than a program
  holds; stored as each line's text joined by `; ` (verb `load_inline`); the mark
  kept through edits ("(inline*)"), cleared by a Library load, Save or Save-as; a line done
  because the tab holds its lines marks the tab inline unless its source holds them; the
  instruction list's entry inserts the first plain command (`load {idle} into A`); Blocks'
  box applies on Enter or leaving it, code that doesn't read kept there ("doesn't read",
  the reason in its hover, the row one line high).
- **Variables in a `load` line's braces (Matt, Dec 26; 503).** An inline line may name or set a
  variable anywhere the same line could in a program (`load {fund AXIS up to rank 5} into B`, `load
  {MODE = 2} into this`). The loaded line keeps the name, and the variable is read each time that
  line runs, never frozen at the load. Whatever finds a line's variables looks in the braces too
  (removing one, its type, saving and loading, errors on the `load` line, highlighting). Done when
  the tab holds those lines as written, names and all. Lists stay out, an `X = LIST[key]` line too,
  as do block lines, notes, `continue`, `break` and nested braces. *Default (503):* in Blocks such a
  line stays editable in its code box.
- **Empty braces clear a tab (Matt, Dec 24; 491).** `load {} into B` (or `this`) clears the tab, as
  an emptied tab is a cleared one (443, [programs-tabs.md](programs-tabs.md)), and sets its
  processors to 0, free for other programs; `this` ends the program's runs for that day. Done when
  the tab is empty with 0 processors; an empty tab that still holds some has them set to 0. A tab
  with unsaved edits is left alone, processors included, as with any `load`. A later `load` into
  the tab still assigns none, and the Clear button still leaves them. Same unlock as the other
  `load` lines. *Defaults (491):* `{;}` stays an error; in Blocks' "code…" box, just picked,
  Enter applies an empty box and leaving it doesn't, so opening the box never makes a clearing
  line; an inline load's empty box reads "clears the tab".
- **`this`, the tab a line runs in (Matt, Dec 21; 442).** "Where a program line names a tab,
  `this` means the tab the line is running in": `load {promote helium-3} into this`, `load
  "<program>" into this`, `assign processors this <N | all>` (every line that takes a tab), so
  a saved program acts on its own slot whichever tab it is loaded into. Resolved when the line
  runs; the text, the saved program and the Library keep `this`, never rewritten to a letter.
  Nested, in `load {load "X" into this} into D`, `this` is D. Otherwise exactly as naming that
  tab's letter (the unsaved-edits block and 441's break on it included); notices and reasons
  name the actual tab. Blocks' tab picker offers it, Text reads and colors it, the line's card
  says in a full sentence what it means; no unlock of its own. A new run's start is unchanged
  (tabs empty, then the startup program). *Defaults (442):* a new line still starts on
  Program A; a line whose braces hold `this` says which tab that is.
