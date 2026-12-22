# Programs: variables

Split from [programs.md](programs.md) (lines, running, blocks; actions: [programs-actions.md](programs-actions.md)); 328, Matt's Dec 10
design. The text forms are in [programs-text.md](programs-text.md); the panel is
[../ui/programs-variables.md](../ui/programs-variables.md); the ruling is
[../rulings/programs-panels.md](../rulings/programs-panels.md), *Variables*.

A program variable is a named number that all `program_count` tabs share. One program can
set a variable that the others read, so a "director" tab can steer the rest. There are no
general expressions.

## Rules

**The table.** The career holds one table of variables (`Career.variables`): each one's
name and initial value. The table is kept across retirements and timelines, as the library
is. Each run starts every current value (`Run.variables`) from its initial value
(`variables::start_run`, at `career::new_run`). A save carries both; an older save loads
with none. The table holds at most `variable_max` variables (a loaded program's may pass
that, below).

**Names.** A name is capital letters, digits and underscores, starting with a letter, at
least two characters (a single capital letter is a program tab's) and at most
`variable_name_max` characters (`variables::name_ok`). A name may not be a command's,
building's, resource's, research's, project's or Earth Tech track's id or name in any case
(`AEGIS`), nor a word the text form reads where a number goes: a reading (`DAY`, `YEAR`),
`ALL` or (446) `MAX` (`variables::name_ok`), so a line naming one never reads two ways.

**Where a variable stands.** A variable may stand anywhere a number goes:

- on either side of a condition's clause (`if MODE = 2`, `while credits < RESERVE`): on the
  left it is the reading `variable` ([programs-readings.md](programs-readings.md)), on the
  right the clause's `var`, read when the condition is checked; and after its `%`
  (`run day % CYCLE = 0`, the clause's `modulo_var`), whole, rounded down, a value below 1
  reading nothing (the clause is false), as `% 0` does;
- for a line's own number (`Entry.var`): a command's repeat count (its days), `build`'s and `buy land`'s `up to`, a
  verb's amount (`assign processors`, `run`, `set pads ... up to`, `fund`, `send science`,
  `pay atlas`), but not `all`, or a `SET`'s step (`SET X = X + STEP`).

A line's own number is read once a day, when the line takes the day, for all its runs: whole,
rounded down, at least 0 (a `SET`'s step as it is). A count or `up to` of 0 is **done** (the
day, nothing else). `send
science`'s amount is also rounded down to the funnel's step, at most 100.

**`SET`** (`Op::Set`, JSON `{"op": "set", "variable": ..., "value": ...}`): costs the day
and runs once per processor running, as any line (`SET X = X + 1` on three adds 3). It gives its
variable one of these:

| Form | `value` | The variable becomes |
|---|---|---|
| `SET X = 3000` | `number` | the number |
| `SET X = <reading>` | `reading` | the reading's value now: an amount, or a percent with `%` (`SET X = energy%`), or another variable (`SET X = Y`) |
| `SET X = X + N`, `SET X = X - N` | `add`, `sub` | itself plus or minus N (saturating); N a number or a variable |

A reading that reads nothing now (no calendar yet, say) leaves the variable as it was, and
the line **fails**. A `SET` from a researched reading or a Bootstrap reading is locked
until that reading opens, as an `if` reading it would be.

**Checks** (`programs::check_line`). A line naming a variable the table lacks is refused by
`set_program` and the loaders. In the Text mode that line is red and kept as `unparsed`. A
variable on a line with no number of its own is refused too.

**Unlock.** Variables open for the career at the Fringe Institute's first completion. Its
`career_flag` reward sets the flag `program_variables`, which is kept for good, unlike a
project's `flag` reward, which a timeline's end takes away. Cheats on grant it with the other
programming unlocks (`Cheat::ProgrammingUnlocks`). Until then, a line naming a variable, a
`SET` line among them, is locked (passed over free: [programs.md](programs.md), *Locked
lines*), and the Variables panel is hidden while the table is empty. The table itself is
not locked (an executor default): a Text header line or `set_variable` adds a variable
before the unlock, the panel then shows, and the lines naming it stay locked.

**Saved programs.** Saving a program (`save_loadout`) keeps, beside its lines, the initial
values of the variables its lines name (`Loadout.variables`). Loading one, by hand, by
Bootstrap's startup program or by the `load` verb, first adds the variables that the table
lacks, with those values; it never changes a variable the table already holds.

## Actions

| Action | Refused when |
|---|---|
| `set_variable {name, value}` | a new name that isn't allowed (above) or a table already full. It adds the variable or sets its initial value, and its current value takes the new initial value at once. |
| `remove_variable {name}` | no such variable; a line of any program names it |

The fixed program challenge counts either action after the run's first day as a program
edit ([achievements.md](achievements.md)).
