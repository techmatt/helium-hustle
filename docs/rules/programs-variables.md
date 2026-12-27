# Programs: variables

Split from [programs.md](programs.md) (lines, running, blocks; actions: [programs-actions.md](programs-actions.md)); 328, Matt's Dec 10
design, and 487 (types). The text forms are in [programs-text.md](programs-text.md); the panel is
[../ui/programs-variables.md](../ui/programs-variables.md); the ruling is
[../rulings/programs-panels.md](../rulings/programs-panels.md), *Variables*.

A program variable is a named value that all `program_count` tabs share: a number, or the name
of an ideology, a resource or a project. One program can set a variable that the others read, so a
"director" tab can steer the rest. There are no general expressions. A list a program writes and the line
that sets a variable from it (`X = LIST[key]`, 496): [programs-lists.md](programs-lists.md).

## Rules

**The table.** The career holds one table of variables (`Career.variables`): each one's
name and start value. The table is kept across retirements and timelines, as the library
is. Each run starts every current value (`Run.variables`) from its start value
(`variables::start_run`, at `career::new_run`). A save carries both. The table holds at most `variable_max` variables (a loaded program's may pass
that, below). Only `set_variable` (the Variables panel) and loading a saved program add one: no
line does, and no program text.

**Types** (`state::VarType`): number, ideology, resource, project (ships are projects). A value
(`VarValue`) carries its type, so the table and the run always agree: JSON `"3000.000000"` for a
number, `{"resource": "titanium"}` for a name. A resource variable holds any resource with an
amount (not land or processors). The view's `variable_types` lists the types and what each may
start at: every ideology, and the resources and projects seen this career (`variables::choices`).

**Names.** A name is capital letters, digits and underscores, starting with a letter, at
least two characters (a single capital letter is a program tab's) and at most
`variable_name_max` characters (`variables::name_ok`). A name may not be a command's,
building's, resource's, research's, project's or Earth Tech track's id or name in any case
(`AEGIS`), an ideology's (`HUMANIST`, `HUMANISTS`), nor a word the text form reads where a number goes: a reading (`DAY`, `YEAR`),
`ALL`, (446) `MAX` or (493) a Buy's word (`POWER`), so a line naming one never reads two ways. A new
variable may not take the name of a list in any tab (496). No id is in capitals, so a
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

**Checks** (`programs::check_line`). A line naming a variable the table lacks, or one whose type
doesn't fit, is refused by `set_program`. In the Text mode that line is red and kept as
`unparsed`, and the page reads it again once the variable is added. A
variable on a line with no number of its own is refused too.

**In a `load {…}` line's braces** (503, Matt) a line names or sets a variable as it would in a
program: the tab gets the line with the name in it, and the value is read whenever the line runs
there, never at the load. The `load` line counts as naming each of them (`Entry::variables_within`):
for removing one or changing its type, for what a saved program keeps, and for an unknown name or a
wrong type, said on the `load` line ("in the braces, line 2: …").

**Unlock.** Variables open for the career with the Metaprogramming research ([programs.md](programs.md),
*Unlock*; 452). Cheats on grant it
with the other programming unlocks (`Cheat::ProgrammingUnlocks`). Until then, a line naming a variable
is locked (passed over free: [programs.md](programs.md), *Locked
lines*), and the Variables panel is hidden while the table is empty. The table itself is
not locked (an executor default): loading a saved program may add a variable
before the unlock, the panel then shows, and the lines naming it stay locked.

**Saved programs.** Saving a program (`save_loadout`) keeps, beside its lines, the start
values, and so the types, of the variables its lines name (`Loadout.variables`; an export carries
them). Loading one, by hand, by
the startup program or by the `load` verb, first adds the variables that the table
lacks, with those values; it never changes a variable the table already holds. Where the table's has
another type, the lines it doesn't fit load as `unparsed`, red with the reason (`variables::fitted`).
(493) A line saved red for want of its variable is read again as it loads, and a load (or an undone
clear) that adds a variable reads every tab's red lines again (`variables::adopt`): no program edit, a
saved tab stays saved.

## Actions

| Action | Refused when |
|---|---|
| `set_variable {name, value}` | a new name that isn't allowed (above) or is a list's in some tab, a table already full, a value of another type than the variable's, or an id its type can't hold. It adds the variable or sets its start value, and its current value takes the new start value at once. |
| `set_variable_type {name, kind}` | no such variable; a line of any program names it; no name of that type seen yet. Its start and current values become the type's default: 0, or its first name. |
| `remove_variable {name}` | no such variable; a line of any program names it |

The fixed program challenge counts any of them after the run's first day as a program
edit ([achievements.md](achievements.md)).
