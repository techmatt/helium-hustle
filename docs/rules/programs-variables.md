# Programs: variables

Split from [programs.md](programs.md) (lines, running, blocks; actions: [programs-actions.md](programs-actions.md)); 328, Matt's Dec 10
design, 487 (types), 524 (`var` lines) and 527 (lifetimes). The text forms are in [programs-text.md](programs-text.md); the panel is
[../ui/programs-variables.md](../ui/programs-variables.md); the ruling is
[../rulings/programs-panels.md](../rulings/programs-panels.md), *Variables*.

A program variable is a named value that all `program_count` tabs share: a number, or the name
of an ideology, a resource or a project. One program can set a variable that the others read, so a
"director" tab can steer the rest. There are no general expressions. A list a program writes and the line
that sets a variable from it (`X = LIST[key]`, 496): [programs-lists.md](programs-lists.md).

## Rules

**A `var` line declares a variable** (524, Matt): `var RESERVE = 3000`, `var AXIS = rationalist`,
`var GOOD = titanium`, `var SHIP = picket` (`Op::Var`, JSON `{"op": "var", "name": ..., "value": ...}`, and `"life"` for a longer lifetime, below).
The value is a constant, the variable's start value, and gives its type. The line is the only home of
a start value: it saves, loads, exports and goes unsaved with its program.

- **At the top** of its program, above every other instruction; blank lines and notes may sit among
  them. One lower down is red and says to move it up (`checks::VAR_TOP`). Not in a `load {…}`
  line's braces. A second line for one name in one program is red, naming the first's line.
- **Not a step:** no day, no result, and no pointer, loop, `continue` or restart lands on one
  (`Program::top`): a program of `var` lines and one command runs that command every day.

**Which variables are declared** (`variables::walk`, kept in `Run.declared`): those by the programs
in tabs, and by every saved program their `load "<program>"` lines name, one in a `load {…}`
line's braces too, followed from program to program, each read once, so programs that load each
other end. All programs share them.

- **Load order:** the tabs in order, each one's lines from the top, each `load` followed as it is
  met. The first `var` line of a name gives its start value, type and lifetime; a line that doesn't fit that type is red.
- **A saved program open in a tab** (the tab's source; the first such tab) counts by the tab's lines, unsaved
  edits and all (`variables::standing`).
- **Read again** (`variables::refresh`) whenever it could change: a program edited, loaded, cleared or saved, by
  hand or by a program; the Library changed; a run starting; a game loading. Every tab's red lines are
  read again with it, in either direction, which is no program edit, and a saved tab stays saved.

**How long a value lasts** (527, Matt; `state::VarLife`) is the word before `var`:

| Line | Its value lasts until |
|---|---|
| `var STEP = 0` | the run ends |
| `timeline var AXIS = nationalist` | the timeline ends, as a timeline project's progress does (so it passes into a super timeline) |
| `forever var PLAN = 1` | never, in this save |

- **The current value** (`Run.variables`) is given the start value once, when the variable first appears
  within that lifetime. After that only an `X = value` line changes it, or an edit of the value on the
  `var` line that gives it (panel, Blocks or Text; a line half typed on the way, then finished with another
  value, too), which sets the current value too. Loading, reloading
  or clearing a program never does, nor a retirement for the last two, nor a fall for `forever`
  (`variables::end`).
- **Any program may name it for as long as it lasts**, whether or not one that declares it is still in a
  tab or loadable (`variables::known`): the line reads, by the type the variable had. `Run.kept` holds the
  last declaration's start value, lifetime and program.
- **Declared again**, it keeps its value and lasts as the new line says from then on; with another type
  it takes the new line's start value.
- **The values are the save's**, never the Library's or an exported program's: a new game starts from
  the lines.
- **To do something once a run** (`COUNT = COUNT + 1`), a line needs a condition: `if run day = 0`, a
  run's first day being day 0, as the startup program's first instruction, which runs that day.

**Types** (`state::VarType`): number, ideology, resource, project (ships are projects). A value
(`VarValue`) carries its type: JSON `"3000.000000"` for a
number, `{"resource": "titanium"}` for a name. A resource variable holds any resource with an
amount (not land or processors). The view's `variable_types` lists the types and what each may
be given in the panel: every ideology, and the resources and projects seen this career
(`variables::choices`). A line's text may name any.

**Names.** A name is capital letters, digits and underscores, starting with a letter, at
least two characters (a single capital letter is a program tab's) and at most
`variable_name_max` characters (`variables::name_ok`). A name may not be a command's,
building's, resource's, research's, project's or Earth Tech track's id or name in any case
(`AEGIS`), an ideology's (`HUMANIST`, `HUMANISTS`), nor a word the text form reads where a number goes: a reading (`DAY`, `YEAR`),
`ALL`, (446) `MAX` or (493) a Buy's word (`POWER`), so a line naming one never reads two ways. **Add**
refuses the name of a list in any tab (496). A name that is only a kept value's (527) is free for a list. No id is in capitals, so a
line's JSON holds a variable where the id would go (`"target": "GOOD"`).

**Where a number goes**, a number variable may:

- on either side of a condition's clause (`if MODE = 2`, `while credits < RESERVE`): on the
  left it is the reading `variable` ([programs-readings.md](programs-readings.md)), on the
  right the clause's `var`, read when the condition is checked; and after its `%`
  (`run day % CYCLE = 0`, the clause's `modulo_var`), whole, rounded down, a value below 1
  reading nothing (the clause is false), as `% 0` does;
- for a line's own number (`Entry.var`): a command's repeat count (its days), `build`'s and `buy land`'s `up to`, a
  verb's amount (`assign processors`, `run`, `set pads ... up to`, `fund`, `send science`,
  `pay atlas`), but not `all`, or the step of `X = X + STEP`;
- for each tab's number on an `assign processors` line of several tabs (509; the share's `var`);
- for a `fund` line's `up to` (466; the line's `up_to`), beside its amount: `fund picket RATE up to
  SHIPS`.

A line's own number is read once a day, when the line takes the day, for all its runs: whole,
rounded down, at least 0 (the step of `X = X + STEP` as it is). A count or `up to` of 0 is **done** (the
day, nothing else). `send
science`'s amount is also rounded down to the funnel's step, at most 100; `pay atlas`'s is at
most 100.

**Where a name goes** (487, Matt), a variable of its type may: in a line's target (`fund AXIS up
to rank 5`, `promote GOOD`, `buy GOOD`, `launch pads GOOD`, `load pads GOOD`, `set pads GOOD up to 4`,
`set mass driver GOOD`, `fund SHIP 10 up to 2`, `fund SHIP GOOD 5`) and in a reading (`GOOD
demand`, `AXIS rank`, `GOOD per day`, `GOOD speculators`, `wave target GOOD`, `SHIP complete`, `SHIP completed`; `GOOD`
alone is its stock, `GOOD%` its fill). **One rule:** the line does exactly what the same line
would with the name typed in, whatever it is asked: locks, skips, failures, costs, `up to`,
rates, whether an `until done:` counts it done (`variables::named` puts the names in, read as the line
runs). What an earlier pass set stays when the variable changes: a rate on the first project keeps
running. `fund X` alone funds an ideology or a project, by X's type.

- **The wrong type** (`promote AXIS`, `AXIS = 5`) is an error in the line
  (`variables::type_error`), naming the variable's type.
- **The right type, the wrong value** (`promote GOOD` while GOOD is energy) **fails** as it runs:
  one failed run that day, whatever the processors, at no cost, its result's `why` the reason
  (`variables::value_error`). In a condition the clause is false, and the view says why.

**Comparing names:** `if GOOD = titanium` (the clause's `name`), `if AXIS = OTHER` (its `var`), by
`=` alone. A resource variable left of a number (or a number variable) is its stock.

**`X = value`** (`Op::Set`, JSON `{"op": "set", "variable": ..., "value": ...}`): costs the day
and runs once per processor running, as any line (`COUNT = COUNT + 1` on three adds 3). X's type says
what the right side means:

| Form | `value` | The variable becomes |
|---|---|---|
| `X = 3000` | `number` | the number |
| `X = <reading>` | `reading` | a number: the reading's value now, an amount, or a percent with `%` (`X = energy%`), or another variable (`X = Y`; a resource variable's stock) |
| `X = X + N`, `X = X - N` | `add`, `sub` | a number: itself plus or minus N (saturating); N a number or a variable |
| `X = titanium` | `reading` | a number: titanium's amount; a resource: titanium itself |
| `X = humanist`, `X = picket` | `name` | the ideology or project |
| `X = Y` | `reading` | what Y, of the same type, holds now |
| `X = LIST[key]` | its own `Op::Lookup` | that entry of the program's list ([programs-lists.md](programs-lists.md)) |

A reading that reads nothing now (no calendar yet, say) leaves the variable as it was, and
the line **fails**. A line reading a panel's gauge is locked
until that panel opens, as an `if` reading it would be.

**Checks.** A line naming a variable no program declares and no value is kept of, or one whose type doesn't
fit, is kept as `unparsed`, red with the reason: for the first, to add a `var` line (`variables::fitted`). It
reads by itself once one declares it. A variable on a line with no number of its own is refused
(`programs::check_line`).

**In a `load {…}` line's braces** (503, Matt) a line names or sets a variable as it would in a
program: the tab gets the line with the name in it, and the value is read whenever the line runs
there, never at the load. The `load` line counts as naming each of them (`Entry::variables_within`):
for removing one or changing its type, and for an unknown name or a
wrong type, said on the `load` line ("in the braces, line 2: …").

**Unlock.** Variables open for the career with the Metaprogramming research ([programs.md](programs.md),
*Unlock*; 452). Cheats on grant it
with the other programming unlocks (`Cheat::ProgrammingUnlocks`). Until then a `var` line, and a line naming a variable,
is locked (passed over free: [programs.md](programs.md), *Locked
lines*). What `var` lines declare is there all the same: the Variables panel shows while it lists any.

**Listed** (`VariableView.listed`): the declared variables, and (527) each that lasts though none of these
programs declares it, where one of them names it. One none of them mentions keeps its value unlisted in the
panel; Blocks and completion still offer it.

**The view** (`VariableView`): each variable's name, type, lifetime (`life`), start and current value; `by`, the program whose
line gives it (a tab or a saved program; none when no program declares it); and `programs`, by name: the one that declares it, or
last did (`declared`), those with other lines that use it, and any that declare it with another value (its whole line where the lifetime differs).

## Actions

| Action | Refused when |
|---|---|
| `add_variable {program, name, value, life}` | a name that isn't allowed (above), is declared already or is a list's in some tab; an id its type can't hold; no such tab; a full program. It writes a `var` line in that tab, after its last one, or as its first line. |
| `set_variable {name, value}` | no program declares it; a value of another type than its own, or an id its type can't hold. It rewrites the `var` line that gives it, and its current value takes the new start value at once. |
| `set_variable_type {name, kind}` | no program declares it; another line of any of these programs names it; no name of that type seen yet. The line and the current value take the type's default: 0, or its first name. |
| `set_variable_life {name, life}` | no program declares it. Lines may use it, and its current value stays. |
| `remove_variable {name}` | no program declares it; another line of any of these programs uses it (named, with its program). It removes the `var` line, and the value unless another program declares the name. |

The line rewritten may be in a tab, which then has unsaved edits as after any edit, or in a saved program no
tab holds, which changes in the Library at once. The fixed program challenge counts any of the five after the run's first day as a program
edit ([achievements.md](achievements.md)).
