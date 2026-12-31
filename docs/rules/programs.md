# Programs (module `programs`, variant `arc1`)

Program tabs, the processors that run them and the instruction set; what a command does when
run, and overclocks, are in [commands.md](commands.md); when programs run: [the day](day.md).

## Rules

**Programs.** There are `program_count` programs (0-based in actions). Each holds a queue of
lines (one instruction each, below), a pointer (line, and days done on a repeated command
line) and a number of assigned processors.

**Across runs** (549, Matt). A new run, however the last one ended, keeps every tab: its lines, how they
stand against the Library, its source or inline mark, its draft flag and its undoable clears. Each program starts
from its top (`Program::rewind`: no days done, no pass results or notes), `start_processors` go on
the first (436) and the rest start free. A kept line this run has locked is skipped as any locked line.

**Processors.** All programs together may hold at most the processors the *active* Data
Centers grant (1 each, a Cryo Data Center 3, paid or not) plus the Cortex's `processors_add`. When that drops (a Data Center sold or set inactive),
assignments are cut from the last program first. A processor gained mid-run (a new Data
Center) starts unassigned. Each day at most the processors resource (economy.md: 1 per
*working*, upkeep-paid Data Center, 3 per Cryo Data Center) runs: when fewer work than are assigned, the shortfall
comes off the last programs first for that day, and their assignments stay. Processors
repeat, they never speed a program up (430): its pointer moves at most one costed line a day,
and that line runs once per processor running on it (*Running*).

**Instructions** (`state::Op`; flat, `<verb> <target> [amount]`: docs/rulings/programs.md; every file a new
kind of line touches: [../extending-programs.md](../extending-programs.md), *A new program line kind*). Every line
but the two text lines, a `var` or list line, `else`, a passed `else if`, `continue`, `break`, `breakpoint` and locked ones (*Locked lines*) costs the program's day, with something
to do or not:

| Line | JSON `op` | What it does |
|---|---|---|
| a command | `command` (`command`, `count`) | Runs it (below) once per running processor, on each of `count` days. |
| `fund <ideology> up to rank K` | `command` (`up_to_rank` K) | A Fund command (431): the same while that ideology's rank is below K; at K or above it is **done**: the day, nothing else (mid-day too: the runs stop at K). Any other command refuses `up to rank`. |
| `load pads [good] above <N \| N%>` | `command` (`above`) | (561) Load Pads, never taking a good below its reserve: [programs-pads.md](programs-pads.md). |
| `build <building>` | `build` (`building`, `up_to` null) | Each run buys one, as the Buy action would (buildings.md); refused there, it fails. |
| `build <building> up to N` | `build` (`up_to` N) | The same while fewer than N are owned; with N owned it is **done**: the day, nothing else (mid-day too: the runs stop at N). |
| `buy land` | `buy_land` | Each run buys land, as the Buy Land action would; unaffordable, it fails. |
| `buy land up to N` | `buy_land` (`up_to` N) | The same while less than N land is owned in all (free plus built on, `economy::land_owned`); at N or more it is **done**: the day, nothing else (388). One purchase adds `land_per_purchase`, so it may pass N. |
| a verb | `act` (`verb`, `target`, `tab`, `amount`; a `fund` line's `up_to`, `resource`) | [programs-verbs.md](programs-verbs.md). |
| `assign processors <tab> N, <tab> all` | `assign` (`shares`) | (509) Shares processors among two tabs or more: [programs-verbs.md](programs-verbs.md). |
| `if <condition>:` | `if` (`when`) | Its day, nothing else; it never fails. Checked once, when the pointer reaches it, whatever the processors. True: the pointer moves into its body, which then runs whole, whatever the condition does meanwhile. False: the pointer jumps past the whole body at once, however long, on to its chain's next branch when one follows. |
| `else if <condition>:` | `else_if` (`when`) | 438: its chain's next branch ([programs-blocks.md](programs-blocks.md), *Else if*): checked as an `if` (its day) when the branch above was false, else **free**, passed with its body. |
| `else:` | `else` | **Free**, no outcome: the branches above decide. Reached from one's body (it ran), the pointer passes it and jumps its body. |
| `while <condition>:` | `while` (`when`) | Its day when the pointer reaches it, checked once; it never fails (311). False: the pointer jumps past its whole body. True: into its body, which loops ([programs-blocks.md](programs-blocks.md), *Loops*). An empty body is a wait: while true the pointer stays on the `while`, a day each. |
| `until done:` | `until_done` | (374) Its day when the pointer reaches it, a fresh pass; it never fails. Into its body, which runs in passes ([programs-blocks.md](programs-blocks.md), *Until done*). An empty body is done at once: past it. |
| `var <VAR> = <value>` | `var` (`name`, `value`) | (524) **Free**, at the top of a program only: declares a variable and gives its start value, lasting the run; `timeline var` and `forever var` (`life`, 527) last longer: [programs-variables.md](programs-variables.md). |
| `<VAR> = ...` | `set` (`variable`, `value`) | (328) Gives a program variable a number, a reading's value, itself ± N or a name: [programs-variables.md](programs-variables.md). |
| `<LIST> = [a, b, ...]` | `list` (`name`, `entries`) | (496) Free: a list only this program reads: [programs-lists.md](programs-lists.md). |
| `<VAR> = <LIST>[key]` | `lookup` (`variable`, `list`, `key`) | (496) Gives a variable one entry of the list, counted from 1. |
| `continue` | `continue` | (463) **Free**, no outcome: round the innermost loop around it, or to the program's top ([programs-blocks.md](programs-blocks.md), *Continue and break*). |
| `break` | `break` | (463) **Free**, no outcome: out of the innermost loop around it; an error with none (the same section). |
| `breakpoint` | `breakpoint` | (416) **Free**, no outcome, open from the start: the page pauses where a pointer passes it ([programs-blocks.md](programs-blocks.md), *Breakpoint*). |
| `# <text>` | `note` (`text`) | **Free**, never runs, no outcome: a comment kept with the program. |
| a line that doesn't read | `unparsed` (`text`) | **Free**, never runs, no outcome: a Text-mode line kept as written until fixed (*Text form*). |

**Blocks, loops and `until done:`** (311, 374): how lines nest under `if`, `else`, `while` and `until done`, how a `while` body loops and how an `until done` body runs in passes: [programs-blocks.md](programs-blocks.md).

**Verbs** (`act` lines; `state::Verb`): each verb, when it is done, and Metaprogramming's lines:
[programs-verbs.md](programs-verbs.md).

**Conditions** (`<reading> <cmp> <number>`, one optional `and` / `or`), every reading, the
panel readings (Ideology rank, Tech level), Metaprogramming's and `research cheapest`:
[programs-readings.md](programs-readings.md).

**Variables** (328; 487; 616): named values every tab shares, a number, ideology, resource, project or text,
standing where such a value goes, declared by `var` lines at the top of a program, set by `X = value` lines, opened by Metaprogramming: [programs-variables.md](programs-variables.md).

**Startup program** (Metaprogramming): one saved program loaded into the first tab at the start of
every run, unless that tab has unsaved edits (549): [programs-startup.md](programs-startup.md).

**The library** (saved programs, a tab's unsaved edits, and the editor's career-wide lists):
[programs-library.md](programs-library.md).

**Locked lines.** A line whose need this run hasn't met is kept, never refused, by
`set_program`, a loadout or the `load` verb; when run it is passed over free, like a note (a
locked `if` with its whole chain, a locked `while` or `until done` with its body), and runs once unlocked (`programs::locked`; the view's per-line `locked` says why). Needs: program
logic (every line but a plain command; *Unlock*, below), Conditional Logic (the blocks, their readings, `research
cheapest`), Metaprogramming (*Unlock*, below), a panel reading's panel (431), the fund
verb's switch, and the line's command, building (`build`, `run`; the Mass
Driver for `set mass driver`), research item (shown) or Earth Tech track (`focus`, 495: every one named open); not a `fund` line's project (405: it
runs, a wait until the project opens; [programs-verbs.md](programs-verbs.md)). A locked
thing reads "requires X" (401, `programs::thing_locked`, the view's per-line `requires`): a
quest, research item, building or project by name, a flag by the row that grants it
("Rapid Cycling (Earth Tech)" where that row shares the thing's own name, 521), an
event's gate by its condition ("4 shipments"), a hidden research item by the first of its
`visible_when` and group `reveal_when` that fails. Display only (the hover card, ui-cards).

**Unlock.** Every line but a plain command (a pad line naming a good or `above` isn't one), a text line and `breakpoint` needs the career flag `program_logic`: set (and logged)
the first day `logic_unlock_processors` processors work, as programs start to run, or held
with Conditional Logic. Two researches open the rest, each a career flag kept for good (452;
[research.md](research.md)). A block line or one of Metaprogramming's names its research
from the start, whatever else it waits for:
- **Conditional Logic** (`logic_if`): `if`, `else if`, `else`, `while`, `until done:`, `continue`, `break`, every
  reading but the run and timeline numbers, and `research cheapest`. Reason: "requires
  Conditional Logic".
- **Metaprogramming** (`metaprogramming`, `programs::meta_open`): the lines `load "<program>"`,
  `load {...}`, `load talents`, `assign processors`, `set speed`, `retire`, `focus`, `pick`
  and `send science` (`Verb::meta`), a `var` line, a variable anywhere in a line, the readings Run
  number and Timeline (`Reading::meta`), any `%` on a reading, and the startup program.
  Reason: "requires Metaprogramming". Owned in Act 1 (563), `retire`, `focus`, `pick`, `send
  science`, `timeline var` and a line reading Timeline stay locked until Act 2 ("requires Act 2",
  `checks::ACT_2_LOCKED`) and `load talents` until the Cortex; the editors list none of them there,
  nor Run number (the view's `variable_lives` leaves out the timeline). The rest run.

The view's `if_open` says whether Conditional Logic is open.

**Running** (each day; 430, Matt: processors repeat, they never make a program read
faster, so one line is lit a day and a pass can only end at a day's end). Programs in order;
each with a processor running takes one step: its pointer (`Program.entry`; `step`, the days
done on a repeated command line) passes over free lines (notes, `var` and list lines, `breakpoint` lines, unparsed and
locked lines; a locked `if` with its chain; a locked `while` with its body; an
`else` or passed `else if` with its body; a `continue` or `break` sends it on from where it leads) to the first line that costs the day. An `if`, `while` or `until done:`
(a checked `else if` too) is checked once, whatever the processors. Any other line runs once per processor running on
the program, one run after another, each paying its own costs: `COUNT = COUNT + 1` on three adds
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

Each action, when it is refused, and what an edit, a Reset or a Restart does to the pointer:
[programs-actions.md](programs-actions.md).

## Text form

A program as text (`program_text`: export, parse, the Text view): [programs-text.md](programs-text.md).

## Params

<!-- params:programs -->
| Param | Baseline | Range | Meaning |
|---|---|---|---|
| `program_count` | 5 | 1 to 100 | Program tabs. |
| `start_processors` | 1 | 0 to 1000 | (436) processors on Program A at a run's start, at most those the run has; the rest start free. |
| `max_entries` | 10000 | 1 to 10000 | Most lines in one program (492: a failsafe, not a rule of play). |
| `overclock_base_cap` | 1.3 | 1 to 100 | The most an overclock multiplies output and materials used, before research. |
| `logic_unlock_processors` | 2 | 0 to 1000 | Working processors that first open every line but plain commands (a career first). |
| `loadout_name_max` | 40 | 1 to 1000 | Most characters in a saved program's or talent setup's name. |
| `fund_verb` | 1 | 0 to 1 | 1: the `fund <project>` verb is on; 0: off (a line with it is locked: skipped free). |
| `line_text_max` | 200 | 1 to 10000 | Most characters in a note or unparsed line's text. |
| `variable_name_max` | 24 | 2 to 1000 | (328) most characters in a variable's name. |
<!-- /params -->

Content fields for commands: [commands.md](commands.md#content).

## Port notes

- The processor rules are Godot port candidates; everything past commands is new (picks:
  docs/rulings/programs.md). Commands': [commands.md](commands.md#port-notes).
