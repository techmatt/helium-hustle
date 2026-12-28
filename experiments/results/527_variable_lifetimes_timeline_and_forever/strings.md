# 527: player text added or changed

## content/panels.json

| Row | Text |
|---|---|
| `programs.var_help` | This line creates a variable and gives the value it starts with: var RESERVE = 3000. The value can also be an ideology, a resource or a project: var GOOD = titanium. Every program can use the variable. A var line's value lasts until the run ends, a timeline var line's until the timeline ends, and a forever var line's from then on, through every timeline. Loading a program never starts a value over. To count your runs, put COUNT = COUNT + 1 under if run day = 0, as your startup program's first instruction. Put var lines at the top of a program, above its other instructions. They take no time to run. |
| `term_help.variables` | A variable is a named value that all your programs share: a number, or the name of an ideology, a resource or a project. A line such as var RESERVE = 3000 at the top of a program creates it and gives the value it starts with. A line such as RESERVE = 5000 changes it, so one program can steer the others. The value lasts until the run ends, or longer when its line starts with timeline var or forever var. |
| `retirement.carries_over` | gains a `{variables}` bullet |
| `retirement.carries_variables` (new) | Timeline and forever variables |
| `timeline.fall_passes_back` | gains "forever variables" |
| `variables.life` (new) | {name} keeps its value until the run ends, until the timeline ends, or forever. Changing this rewrites its var line and leaves its value now as it is. |
| `variables.life_of` (new) | How long {name} lasts |
| `variables.new_life` (new) | New variable's lifetime |
| `variables.undeclared` (new) | No loaded program declares {name}. |
| `variables.declared_before` (new) | {program} declared it before. |
| `variables.now` | {name} now, as your programs have set it{type}. |
| `variables.remove` | Remove {name}'s var line; if no other program declares it, its value goes too (only while no other line uses it) |

## On the page

- The Variables panel's column "Lasts"; its options, also in Blocks: Run, Timeline, Forever.
- All instructions: `timeline var <NAME> = <value>`, `forever var <NAME> = <value>`.
- The engine's refusal of an edit to an undeclared row: "no loaded program declares AXIS".
