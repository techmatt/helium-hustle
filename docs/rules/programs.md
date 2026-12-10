# Programs (module `programs`, variant `arc1`)

Program tabs, the processors that run them and the instruction set; what a command does when
run, and overclocks, are in [commands.md](commands.md); when programs run: [the day](README.md#the-day).

## Rules

**Programs.** There are `program_count` programs (0-based in actions). Each holds a queue of
lines (one instruction each, below), a shared pointer (line, and runs done of a command line)
and a number of assigned processors. A new run gives every program
an empty queue and puts all processors on the first program.

**Processors.** All programs together may hold at most the processors the *active* Data
Centers grant (1 each, paid or not) plus the Cortex's `processors_add`. When that drops (a Data Center sold or set inactive),
assignments are cut from the last program first. A processor gained mid-run (a new Data
Center) starts unassigned. Each day at most the processors resource (economy.md: 1 per
*working*, upkeep-paid Data Center) runs: when fewer work than are assigned, the shortfall
comes off the last programs first for that day, and their assignments stay. So a program
takes one step a day per running processor, and a false `if` costs a step as a bare line does.

**Instructions** (`state::Op`; flat, `<verb> <target> [amount]`: docs/rulings/programs.md). Every line
but the two text lines, `else` and locked ones (*Locked lines*) costs a processor step, with something
to do or not:

| Line | JSON `op` | What it does |
|---|---|---|
| a command | `command` (`command`, `count`) | Runs it (below) `count` times, a step each. |
| `build <building>` | `build` (`building`, `up_to` null) | Buys one, as the Buy action would (buildings.md); refused there, it fails. |
| `build <building> up to N` | `build` (`up_to` N) | The same while fewer than N are owned; with N owned it is **done**: the step, nothing else. |
| `buy land` | `buy_land` | Buys land, as the Buy Land action would; unaffordable, it fails. |
| a verb | `act` (`verb`, `target`, `tab`, `amount`) | [programs-verbs.md](programs-verbs.md). |
| `if <condition>` | `if` (`when`) | Its step, nothing else; it never fails. Checked once, when the pointer reaches it. True: the pointer moves into its body, which then runs whole, whatever the condition does meanwhile. False: the pointer jumps past the whole body at once, however long, into its `else`'s body when one follows. |
| `else` | `else` | **Free**, no outcome: its `if` decides. Reached from the `if`'s body (it was true), the pointer passes it and jumps its body. |
| `# <text>` | `note` (`text`) | **Free**, never runs, no outcome: a comment kept with the program. |
| a line that doesn't read | `unparsed` (`text`) | **Free**, never runs, no outcome: a Text-mode line kept as written until fixed (*Text form*). |

**Blocks.** A line may be `indented`: it is in the body of the `if` or `else` above it. One
level only: an `if` or `else` is never indented (no nesting, no `else if`), and an indented
line must follow an `if`, an `else` or another indented line. An `else` follows an `if` or
its body directly (an empty body is fine), one per `if`. Any other line (a note too) may sit
in a body.

**Verbs** (`act` lines; `state::Verb`): each verb, when it is done, and Bootstrap's lines:
[programs-verbs.md](programs-verbs.md).

**Conditions** (`<reading> <cmp> <number>`, one optional `and` / `or`), every reading, the
researched ones Process Telemetry opens, Bootstrap's and `research cheapest`:
[programs-readings.md](programs-readings.md).

**Startup program** (Bootstrap): one saved program loaded into the first tab at the start of
every run: [programs-verbs.md](programs-verbs.md#startup-program).

**Loadouts.** The library (`Career.library`, kept across retirements) holds up to
`library_slots` saved programs, each a display name (trimmed, 1 to `loadout_name_max`
characters, duplicates allowed) and its lines. Saving copies a program's lines into a new
slot or over one; loading replaces a program's lines with a slot's, as `set_program` does,
processors unchanged. A saved program keeps every line, locked, note and unparsed ones too.

**Locked lines.** A line whose need this run hasn't met is kept, never refused, by
`set_program`, a loadout or the `load` verb; when run it is passed over free, like a note (a
locked `if` with its whole body and its `else`'s), and runs once unlocked (`programs::locked`; the view's per-line `locked` says why). Needs: program
logic (every line but a command), `if`'s flag (an `else` too: no flag of its own), a researched reading's research, the fund
verb's switch, Bootstrap (`focus`, `pick`, `send science`, `load cortex`, the readings Run
number and Timeline, any `%`), and the line's command, building (`build`, `run`; the Mass
Driver for `set mass driver`), research item (shown) or project (open to funding).

**Unlock.** Every line but a command needs the career flag `program_logic`: set (and logged)
the first day `logic_unlock_processors` processors work, as programs start to run. `if` also
needs its own flag (draft): `logic_if`, the Conditional Logic project's `flag` reward, held
while it counts as completed ([projects.md](projects.md)): a `forever` project since 278, so
for good once done. A loaded `if`
not open is locked (*Locked lines*). The view's `if_open` says whether it is open.

**Running** (each day): programs in order; each running processor of a program takes one
step from the shared pointer. A step passes over free lines (notes, unparsed and locked lines; a locked `if` with its
body and its `else`'s; an `else` with its body) until it reaches a line that costs it: that line runs once and the pointer advances
whatever the outcome (ran, skipped, failed or done): a command line's run count rises and,
at its `count`, the pointer moves on; an `if` moves into its body, or past it (into an `else`'s body); any other line moves on at once. The pointer wraps from the last line to the first. A step that passes as
many free lines as the program has (one loop) idles.
An empty program does nothing. Each line's outcome today (`state::LineOutcome`; a false
`if`'s body, and a passed `else`'s, `jumped` unless it ran earlier that day) is display only. A failed `build` or
`buy land` notes what it was short of, as a command does (a price past its cap: that storage).

**Commands.** What one execution of a command does (*Running a command*), overclocks and
when a command is visible: [commands.md](commands.md).

## Actions

| Action | Refused when |
|---|---|
| `set_program {program, entries}` | more than `max_entries` lines; an unknown command, building or resource; a `count` or `up_to` of 0; an indented line with no `if`, `else` or body line above it; an indented `if` or `else`; an `else` not after an `if` or its body, or a second one; a reading of the wrong kind for its resource ([programs-readings.md](programs-readings.md)); a verb with an unknown or missing target (`load`: a blank name; one no loadout has fails when run), a tab or amount it doesn't take or lacks, an amount of 0 (but `assign_processors`, `fund`, `run` and `send_science`), `set_pads ... all`, `run` with no amount, `send_science` off `funnel_step`'s steps, past 100 or `all`; a `%` of 0 or on a reading other than run day, run number and timeline; a note or unparsed text over `line_text_max` characters or with a line break; or no such program. Never on what this run has unlocked (*Locked lines*) |
| `edit_program {program, entries, from}` | what `set_program` refuses; `from` not one per line, or naming an old line out of range or twice |
| `set_processors {program, processors}` | no such program, or the other programs' processors plus this number exceed what the active Data Centers grant |
| `save_loadout {program, slot, name}` (`slot` null: a new slot) | no such program or slot; an empty program; a blank or overlong name; a new slot with the library full |
| `load_loadout {loadout, program}` | no such loadout or program; lines `set_program` refuses |
| `rename_loadout {loadout, name}` / `delete_loadout {loadout}` | no such loadout; a blank or overlong name (deleting moves later slots up) |
| `set_startup {loadout}` (null: none) | before Bootstrap; no such loadout |

`set_program` (the UI's Reset) and a load restart the pointer at the top. `edit_program`
(`from[j]`: new line `j`'s old line, null if new) keeps it on its instruction; a deleted line's
pointer goes to the line after the last kept one above (wrapping). Repeat records and
today's outcomes move with their lines. A body line carries `"indented": true`.

## Text form

A program as text (`program_text`: export, parse, the Text view): [programs-text.md](programs-text.md).

## Params

<!-- params:programs -->
| Param | Baseline | Range | Meaning |
|---|---|---|---|
| `program_count` | 5 | 1 to 100 | Program tabs. |
| `command_credit_half` | 3000 | 1 to 1000000000 | Draft (310): credits the run's command sales reach before a command's credits pay half (pay × half / (half + sold)); Act 1 pays in full. |
| `max_entries` | 128 | 1 to 10000 | Most lines in one program. |
| `overclock_base_cap` | 1.5 | 1 to 100 | The most an overclock multiplies output, before research. |
| `logic_unlock_processors` | 2 | 0 to 1000 | Working processors that first open every line but plain commands (a career first). |
| `library_slots` | 12 | 0 to 1000 | Saved programs the loadout library holds (career state). |
| `loadout_name_max` | 40 | 1 to 1000 | Most characters in a loadout's name. |
| `fund_verb` | 1 | 0 to 1 | 1: the `fund <project>` verb is on; 0: off (a line with it is locked: skipped free). |
| `line_text_max` | 200 | 1 to 10000 | Most characters in a note or unparsed line's text. |
<!-- /params -->

Content fields for commands: [commands.md](commands.md#content).

## Port notes

- The processor rules are Godot port candidates; everything past commands is new (picks:
  docs/rulings/programs.md). Commands': [commands.md](commands.md#port-notes).
