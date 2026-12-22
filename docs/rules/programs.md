# Programs (module `programs`, variant `arc1`)

Program tabs, the processors that run them and the instruction set; what a command does when
run, and overclocks, are in [commands.md](commands.md); when programs run: [the day](day.md).

## Rules

**Programs.** There are `program_count` programs (0-based in actions). Each holds a queue of
lines (one instruction each, below), a pointer (line, and days done on a repeated command
line) and a number of assigned processors. A new run gives every program an empty queue
and puts `start_processors` on the first (436); the rest start free.

**Processors.** All programs together may hold at most the processors the *active* Data
Centers grant (1 each, paid or not) plus the Cortex's `processors_add`. When that drops (a Data Center sold or set inactive),
assignments are cut from the last program first. A processor gained mid-run (a new Data
Center) starts unassigned. Each day at most the processors resource (economy.md: 1 per
*working*, upkeep-paid Data Center) runs: when fewer work than are assigned, the shortfall
comes off the last programs first for that day, and their assignments stay. Processors
repeat, they never speed a program up (430): its pointer moves at most one costed line a day,
and that line runs once per processor running on it (*Running*).

**Instructions** (`state::Op`; flat, `<verb> <target> [amount]`: docs/rulings/programs.md). Every line
but the two text lines, `else`, a passed `else if`, `break` and locked ones (*Locked lines*) costs the program's day, with something
to do or not:

| Line | JSON `op` | What it does |
|---|---|---|
| a command | `command` (`command`, `count`) | Runs it (below) once per running processor, on each of `count` days. |
| `fund <ideology> up to rank K` | `command` (`up_to_rank` K) | A Fund command (431): the same while that ideology's rank is below K; at K or above it is **done**: the day, nothing else (mid-day too: the runs stop at K). Any other command refuses `up to rank`. |
| `build <building>` | `build` (`building`, `up_to` null) | Each run buys one, as the Buy action would (buildings.md); refused there, it fails. |
| `build <building> up to N` | `build` (`up_to` N) | The same while fewer than N are owned; with N owned it is **done**: the day, nothing else (mid-day too: the runs stop at N). |
| `buy land` | `buy_land` | Each run buys land, as the Buy Land action would; unaffordable, it fails. |
| `buy land up to N` | `buy_land` (`up_to` N) | The same while less than N land is owned in all (free plus built on, `economy::land_owned`); at N or more it is **done**: the day, nothing else (388). One purchase adds `land_per_purchase`, so it may pass N. |
| a verb | `act` (`verb`, `target`, `tab`, `amount`) | [programs-verbs.md](programs-verbs.md). |
| `if <condition>` | `if` (`when`) | Its day, nothing else; it never fails. Checked once, when the pointer reaches it, whatever the processors. True: the pointer moves into its body, which then runs whole, whatever the condition does meanwhile. False: the pointer jumps past the whole body at once, however long, on to its chain's next branch when one follows. |
| `else if <condition>` | `else_if` (`when`) | 438: its chain's next branch ([programs-blocks.md](programs-blocks.md), *Else if*): checked as an `if` (its day) when the branch above was false, else **free**, passed with its body. |
| `else` | `else` | **Free**, no outcome: the branches above decide. Reached from one's body (it ran), the pointer passes it and jumps its body. |
| `while <condition>` | `while` (`when`) | Its day when the pointer reaches it, checked once; it never fails (311). False: the pointer jumps past its whole body. True: into its body, which loops ([programs-blocks.md](programs-blocks.md), *Loops*). An empty body is a wait: while true the pointer stays on the `while`, a day each. |
| `until done:` | `until_done` | (374) Its day when the pointer reaches it, a fresh pass; it never fails. Into its body, which runs in passes ([programs-blocks.md](programs-blocks.md), *Until done*). An empty body is done at once: past it. |
| `SET <VAR> = ...` | `set` (`variable`, `value`) | (328) Gives a program variable a number, a reading's value or itself ± N: [programs-variables.md](programs-variables.md). |
| `break` | `break` | (416) **Free**, no outcome, open from the start: the page pauses where a pointer passes it ([programs-blocks.md](programs-blocks.md), *Break*). |
| `# <text>` | `note` (`text`) | **Free**, never runs, no outcome: a comment kept with the program. |
| a line that doesn't read | `unparsed` (`text`) | **Free**, never runs, no outcome: a Text-mode line kept as written until fixed (*Text form*). |

**Blocks, loops and `until done:`** (311, 374): how lines nest under `if`, `else`, `while` and `until done`, how a `while` body loops and how an `until done` body runs in passes: [programs-blocks.md](programs-blocks.md).

**Verbs** (`act` lines; `state::Verb`): each verb, when it is done, and Bootstrap's lines:
[programs-verbs.md](programs-verbs.md).

**Conditions** (`<reading> <cmp> <number>`, one optional `and` / `or`), every reading, the
panel readings (Ideology rank, Tech level), the researched ones Process Telemetry opens, Bootstrap's and `research cheapest`:
[programs-readings.md](programs-readings.md).

**Variables** (328): named numbers every tab shares, standing anywhere a number goes, set by
`SET` lines, opened by the Fringe Institute: [programs-variables.md](programs-variables.md).

**Startup program** (Bootstrap): one saved program loaded into the first tab at the start of
every run: [programs-verbs.md](programs-verbs.md#startup-program).

**The library** (saved programs, a tab's unsaved edits, and the editor's career-wide lists):
[programs-library.md](programs-library.md).

**Locked lines.** A line whose need this run hasn't met is kept, never refused, by
`set_program`, a loadout or the `load` verb; when run it is passed over free, like a note (a
locked `if` with its whole chain, a locked `while` or `until done` with its body), and runs once unlocked (`programs::locked`; the view's per-line `locked` says why). Needs: program
logic (every line but a command), `if`'s flag (an `else`, `else if` and `while` too: no flag of their own), a researched reading's research, a panel reading's panel (431), the fund
verb's switch, Bootstrap (`focus`, `pick`, `send science`, the readings Run
number and Timeline, any `%`), and the line's command, building (`build`, `run`; the Mass
Driver for `set mass driver`) or research item (shown); not a `fund` line's project (405: it
runs, a wait until the project opens; [programs-verbs.md](programs-verbs.md)). A locked
thing reads "requires X" (401, `programs::thing_locked`, the view's per-line `requires`): a
quest, research item, building or project by name, a flag by the row that grants it, an
event's gate by its condition ("4 shipments"), a hidden research item by the first of its
`visible_when` and group `reveal_when` that fails. Display only (the hover card, ui-cards).

**Unlock.** Every line but a command needs the career flag `program_logic`: set (and logged)
the first day `logic_unlock_processors` processors work, as programs start to run. `if` also
needs its own flag (draft): `logic_if`, the Conditional Logic project's `flag` reward, held
while it counts as completed ([projects.md](projects.md)): a `forever` project since 278, so
for good once done, open only once Programming is owned (348). `while` (311) and `until done` (374) open with it. A loaded `if` or `while`
not open is locked (*Locked lines*). The view's `if_open` says whether it is open.

**Running** (each day; 430, Matt: processors repeat, they never make a program read
faster, so one line is lit a day and a pass can only end at a day's end). Programs in order;
each with a processor running takes one step: its pointer (`Program.entry`; `step`, the days
done on a repeated command line) passes over free lines (notes, `break` lines, unparsed and
locked lines; a locked `if` with its chain; a locked `while` with its body; an
`else` or passed `else if` with its body) to the first line that costs the day. An `if`, `while` or `until done:`
(a checked `else if` too) is checked once, whatever the processors. Any other line runs once per processor running on
the program, one run after another, each paying its own costs: `SET X = X + 1` on three adds
3, a `build` buys three, each at its own price. The runs end early at one that finds nothing
left to do (**done**: an `up to N` at its target, a verb's goal held, no pad left; a `buy`
found full goes on, each run counted), when a run cuts the program's own processors below
the runs done (`assign processors`), or at a `load` into its own tab, whose new lines start
the next day. With no processor running there is no step. The pointer then advances whatever
the outcome: a command line after `count` days on it (`3x` on two processors runs twice a
day for three days); an `if` into its body, or past it (on down its chain); a `while`
likewise (no `else`); any other line at once; then *Loops* applies
([programs-blocks.md](programs-blocks.md)). The pointer wraps from the last line to the
first. A step that passes as many free lines as the program has (one loop) idles. An empty
program does nothing. Each line's outcome today, the tab's tally of the day's runs and each
line's last result this pass (413) are display only: [programs-results.md](programs-results.md).

**Commands.** What one execution of a command does (*Running a command*), overclocks and
when a command is visible: [commands.md](commands.md).

## Actions

| Action | Refused when |
|---|---|
| `set_program {program, entries}` | more than `max_entries` lines; an unknown command, building or resource; a `count` or `up_to` of 0; a line deeper than *Blocks* allows ([programs-blocks.md](programs-blocks.md)); an `else` not at the depth of an `if` it follows (directly or after its body), a second one, or after a `while` or `until done`; a reading of the wrong kind for its resource ([programs-readings.md](programs-readings.md)); a verb with an unknown or missing target (`load`: a blank name; one no loadout has fails when run), a tab or amount it doesn't take or lacks, an amount of 0 (but `assign_processors`, `fund`, `run` and `send_science`), `set_pads ... all`, `run` with no amount, `send_science` off `funnel_step`'s steps, past 100 or `all`; a `%` of 0 or on a reading other than run day, run number and timeline; a note or unparsed text over `line_text_max` characters or with a line break; or no such program. Never on what this run has unlocked (*Locked lines*) |
| `edit_program {program, entries, from}` | what `set_program` refuses; `from` not one per line, or naming an old line out of range or twice |
| `restart_program {program}` (377, the Programs view's Restart) | no such program |
| `set_processors {program, processors}` | no such program, or the other programs' processors plus this number exceed what the active Data Centers grant |
| `save_loadout {program, slot, name}` (`slot` null: a new slot, or the first of that name) | no such program or slot; an empty program; a blank or overlong name |
| `load_loadout {loadout, program}` | no such loadout or program; lines `set_program` refuses |
| `rename_loadout {loadout, name}` / `delete_loadout {loadout}` | no such loadout; a blank or overlong name (deleting moves later slots up) |
| `set_startup {loadout}` (null: none) | before Bootstrap; no such loadout |
| `import_library {library}` (344: the whole library replaced, the web client's copy kept outside the save; the startup mark kept while its slot is held) | a blank or overlong name (a Cortex setup a library from before 360 holds moves to the Talents library, [cortex.md](cortex.md)) |

`set_program` (the UI's Reset) and a load restart the pointer at the top. `restart_program`
does so with the lines unchanged: the pointer to line 1 with no days done, every repeat
line's pass, `until done` mark and this pass's results (413) cleared, so each line runs fresh from the next step
(paused, the next tick); it is no program edit, so the hands-off marker stands
([achievements.md](achievements.md)). `edit_program`
(`from[j]`: new line `j`'s old line, null if new) keeps it on its instruction; a deleted line's
pointer goes to the line after the last kept one above (wrapping). Repeat records,
today's outcomes and this pass's results move with their lines (a line edited into another
has none). A body line carries `"depth": N` (left out at 0; a line
saved before 311 with `"indented": true` reads as depth 1).

## Text form

A program as text (`program_text`: export, parse, the Text view): [programs-text.md](programs-text.md).

## Params

<!-- params:programs -->
| Param | Baseline | Range | Meaning |
|---|---|---|---|
| `program_count` | 5 | 1 to 100 | Program tabs. |
| `start_processors` | 1 | 0 to 1000 | (436) processors on Program A at a run's start, at most those the run has; the rest start free. |
| `command_credit_half` | 3000 | 1 to 1000000000 | Draft (310): credits the run's command sales reach before a command's credits pay half (pay × half / (half + sold)); Act 1 pays in full. |
| `max_entries` | 128 | 1 to 10000 | Most lines in one program. |
| `overclock_base_cap` | 1.5 | 1 to 100 | The most an overclock multiplies output, before research. |
| `logic_unlock_processors` | 2 | 0 to 1000 | Working processors that first open every line but plain commands (a career first). |
| `loadout_name_max` | 40 | 1 to 1000 | Most characters in a saved program's or talent setup's name. |
| `fund_verb` | 1 | 0 to 1 | 1: the `fund <project>` verb is on; 0: off (a line with it is locked: skipped free). |
| `line_text_max` | 200 | 1 to 10000 | Most characters in a note or unparsed line's text. |
| `variable_max` | 32 | 0 to 1000 | (328) most program variables in the table (a loaded program's may pass it). |
| `variable_name_max` | 24 | 2 to 1000 | (328) most characters in a variable's name. |
<!-- /params -->

Content fields for commands: [commands.md](commands.md#content).

## Port notes

- The processor rules are Godot port candidates; everything past commands is new (picks:
  docs/rulings/programs.md). Commands': [commands.md](commands.md#port-notes).
