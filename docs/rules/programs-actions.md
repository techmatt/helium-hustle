# Programs: actions

Part of the `programs` module ([programs.md](programs.md): lines, processors,
*Running*; [programs-locked.md](programs-locked.md): *Locked lines*); split from it in 440. What a variable is:
[programs-variables.md](programs-variables.md).

## Actions

| Action | Refused when |
|---|---|
| `set_program {program, entries}` | more than `max_entries` lines; an unknown command, building or resource; a `count` or `up_to` of 0; a line deeper than *Blocks* allows ([programs-blocks.md](programs-blocks.md)); an `else` not at the depth of an `if` it follows (directly or after its body), a second one, or after a `while` or `until done`; a `break` with no loop; a reading of the wrong kind for its resource ([programs-readings.md](programs-readings.md)); a verb with an unknown or missing target (but `set_pads`: none is `all`, every good; `load`: a blank name; one no loadout has fails when run), a tab or amount it doesn't take or lacks, an amount of 0 (but `assign_processors`, `fund`, `run`, `send_science`, `pay_atlas`, `set_game_speed` and `set_pads`), `set_pads` with the amount `all`, `run` with no amount, `send_science` off `funnel_step`'s steps, `send_science` or `pay_atlas` past 100 or `all`, `set_game_speed` at no speed the game has; a `%` of 0 or on a reading other than run day, run number and timeline; a note over `line_text_max` characters; a note or unparsed text with a line break; or no such program. Never on what this run has unlocked ([programs-locked.md](programs-locked.md), *Locked lines*) |
| `edit_program {program, entries, from}` | what `set_program` refuses; `from` not one per line, or naming an old line out of range or twice |
| `restart_program {program}` (377, the Programs view's Restart) | no such program |
| `retry_line {program, line}` (645, *A broken load run again*) | no such program or line; a block line, a free one or one locked now |
| `undo_clear {program, at}` (443: an emptied tab's lines back, from the top, with the source or inline mark they had: clear `at` of its list, null its latest; that clear and any after it leave the list) | no such program; a tab with lines; no clear to undo ([programs-library.md](programs-library.md)) |
| `set_processors {program, processors}` | no such program, or the other programs' processors plus this number exceed what the active Data Centers grant, less those CIPHER holds ([cipher.md](cipher.md)) |
| `save_loadout {program, slot, name}` (`slot` null: a new slot, or the first of that name) | no such program or slot; an empty program; a blank or overlong name |
| `load_loadout {loadout, program}` | no such loadout or program; lines `set_program` refuses |
| `rename_loadout {loadout, name}` / `delete_loadout {loadout}` | no such loadout; a blank or overlong name, or one another loadout has (620: a rename follows into the `load` lines, [programs-library.md](programs-library.md), *Renaming*; deleting moves later slots up) |
| `set_startup {loadout}` (null: none) | before Metaprogramming; no such loadout |
| `import_library {library}` (344: the whole library replaced, the web client's copy kept outside the save; the startup mark kept while its slot is held) | a blank or overlong name |

A line its program's lists refuse (496: a lookup whose list is gone, say), or (524) one with a variable no program
declares (527: nor has a value that lasts) or of another type, or a `var` line below the top, refuses no action: it is kept as `unparsed`, red
([programs-lists.md](programs-lists.md), [programs-variables.md](programs-variables.md), *Checks*).

`set_program` (the UI's Reset and Clear) and a load restart the pointer at the top; (492) a
`set_program` or `edit_program` that changes blank lines alone keeps the pointer, its days and the pass's results. `restart_program`
does so with the lines unchanged: the pointer to the top (the first line past the `var` lines) with no days done, every repeat
line's pass, `until done` mark and this pass's results (413) cleared, so each line runs fresh from the next step
(paused, the next tick); it is no program edit, so the run stays hands-free
([achievements.md](achievements.md)). `edit_program`
(`from[j]`: new line `j`'s old line, null if new) keeps it on its instruction; a deleted line's
pointer goes to the line after the last kept one above (wrapping). A loop around it may go round
for the edit (458: [programs-blocks.md](programs-blocks.md), *Until done*). A repeat keeps its days done,
unless its count (446: a variable's value then) is now at or under them: the pointer moves on. Repeat records,
today's outcomes and this pass's results move with their lines (a line edited into another
has none). A body line carries `"depth": N` (left out at 0).

## A broken load run again

(645, Matt) `retry_line` runs that line on the program's next step, once per processor, for its day (a line of several days,
all of them), with nothing else moved: the pointer waits where it stands (`Program.retry`), its days done there and an `else if`
waiting with it, and the next step is its own. No loop around the line is checked or gone round for it; failing again inside an
`until done:` the pointer is still in, it holds the block. Standing on the line already, the pointer just runs it. An
edit takes the waiting line along as it does the pointer's, typed over too; deleted, replaced or restarted, it is
dropped. Like `restart_program` it is no program edit.

The page sends it just before the first day played after a break on a load ([rulings](../rulings/programs-status.md), *Breaks*), for each program whose
view has `broke.again` (`programs::broken_line`): the `load` line that failed or was held back on the day just played
(`Today.broke`, never saved), followed through edits and renames, if it was changed (indent and blank lines aside) and takes a
day, or is as it was and would work now.

## The variables' actions

| Action | Refused when |
|---|---|
| `add_variable {program, name, value, life}` | a name that isn't allowed ([programs-variables.md](programs-variables.md), *Names*), is declared already or is a list's in some tab; an id its type can't hold; no such tab; a full program. It writes a `var` line in that tab, after its last one, or as its first line. |
| `set_variable {name, value}` | no program declares it; a value of another type than its own, or an id its type can't hold. It rewrites the `var` line that gives it, and its current value takes the new start value at once. |
| `set_variable_type {name, kind}` | no program declares it; another line of any of these programs names it; no name of that type seen yet. The line and the current value take the type's default: 0, or its first name. |
| `set_variable_life {name, life}` | no program declares it. Lines may use it, and its current value stays. |
| `remove_variable {name}` | no program declares it; another line of any of these programs uses it (named, with its program). It removes the `var` line, and the value unless another program declares the name. |

The line rewritten may be in a tab, which then has unsaved edits as after any edit, or in a saved program no
tab holds, which changes in the Library at once. Any of the five after the run's first day ends a hands-free run (532; [achievements.md](achievements.md)).
