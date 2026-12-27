# 524: player text added or changed

## content/panels.json

| Row | Text |
|---|---|
| `programs.card_var` (new) | Create a variable |
| `programs.var_help` (new) | This line creates a variable and gives the value it starts each run with: var RESERVE = 3000. The value can also be an ideology, a resource or a project: var GOOD = titanium. Every program can use the variable. Put var lines at the top of a program, above its other instructions. They take no time to run. |
| `programs.assign_help` | its last sentence: Create the variable first, with a var line at the top of a program. |
| `term_help.variables` | A variable is a named value that all your programs share: a number, or the name of an ideology, a resource or a project. A line such as var RESERVE = 3000 at the top of a program creates it and gives the value it starts each run with. A line such as RESERVE = 5000 changes it for the rest of the run, so one program can steer the others. |
| `gutter.var` (new) | Var: takes no day; it creates a variable and gives its start value |
| `gutter.continue` | Continue: takes no day; the program goes back to the top of the loop around it, or to the program's top |
| `tabs.restart` | Run Program {program} again from the top, every line fresh |
| `variables.empty` | You have no variables yet. Add one here, or write a line such as var RESERVE = 3000 at the top of a program. |
| `variables.type` | What {name} holds. It can change only while no other line uses or declares {name}, and the start value is then reset. |
| `variables.start` | Changing {name}'s start value rewrites its var line and sets its current value too. |
| `variables.declares`, `uses_none`, `uses_one`, `uses_many`, `also_declares` (new) | {program} declares {name}. / No program line uses it. / {programs} uses it. / {programs} use it. / {program} declares it as {value}. |
| `variables.not_changed` (new) | The variable was not changed: {why} |
| `variables.line_now`, `variables.line_name` (new) | now {value} / Variable's name |
| `variables.remove` | Remove {name} and its var line (only while no other line uses it) |
| `variables.add` | Add the variable as a var line at the top of this program (…the name rule, unchanged) |
| `retirement.carries_over`, `timeline.fall_passes_back` | the variables' item removed; `retirement.carries_variables` is gone |

## The engine's red lines and refusals (all new)

- no variable RESERVE: add var RESERVE = <value> at the top of this program
- var lines go at the top of a program, above every other instruction: move it up
- no var lines in braces: put them at the top of a program
- this program already declares AXIS, on line 1
- AXIS is a number: Program A (BaseStartup) declares it first
- there is a variable AXIS already: Program A declares it
- var <NAME> = <value>: which variable?
- var RESERVE = what? (a number, or an ideology, resource or project)
- "free land" isn't a number, or an ideology, resource or project: a start value is written out
- "reserve": a variable's name is in capitals (RESERVE)
- a variable can't hold Land
- a list takes no var: ONES = [a, b, c]
- LOW is used by Program D, line 2 / LOW is declared too, by Program D, line 1
