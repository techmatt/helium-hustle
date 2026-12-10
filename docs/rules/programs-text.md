# Programs: the text form

Split from [programs.md](programs.md) (lines, steps, `if`, readings, actions).

`program_text` (`to_text`, `parse`; wasm `program_text`, `parse_program_text`): the
Programs view's Text mode and copy/paste import and export, read by the sim's loadout files
too. One line a program line in the Blocks mode's words (display names, lowercase when
written), an indent for a body line (written two spaces a level; read: a line indented more
than the one above is a level deeper, one back at a width seen above is at that level, a tab
counts two spaces), `#` for a note, `else` alone on its line, `while <condition>` as `if`'s,
a command as `[Nx] <name>`, its repeat count first; a trailing number is always an
argument (a verb's), so `sell cloud compute 10` is red:

```
if propellant < 20%
  10x buy propellant
else
  while credits < 3000
    sell cloud compute
launch pads all
```

Reading is case-insensitive with any spacing. `20%` is a `percent` reading, `20` an
`amount`. Each line is checked as `set_program` would: one that doesn't read, or can't stand
where it is, is **red** and kept as an `unparsed` line (an indent deeper than it can hold
stays in its text, two spaces a level); one that reads but is locked is **amber**; blank lines are dropped. A `#` after a
statement is red (a comment goes on its own line). **Aliases:** an id for a name
(`solar_panel`); `≥`, `≤` for `>=`, `<=`, `==` for `=` (comparisons are symbols only); a count as `NX`, `N×`, `N*` or `N x`; `launch` for `launch pads all`;
`set pads <good> N` for `up to N`; a program tab (lettered A to E) as `program b`, `tab b`,
`b`, or by number `program 2`, `p2`, `2`;
`days since purchase` for `days since a purchase`. Written: `assign processors program B
<N | all>`, `load <saved program> into program B` (the name keeps its case).

**Verbs** ([programs-verbs.md](programs-verbs.md)), written: `run <building> <N | all>` (the
count required), `set mass driver <good>`, `focus <track>`, `pick <option>` (a part's name
or id; the row is inferred), `send science <N>%` (the `%` optional), `pay atlas` or `pay
atlas <N>%` (the `%` optional), `load cortex <saved
program>` (the name kept as written). A command's name is tried before the `run` verb, so
`run simulations` and `3x run simulations` are the command. An old `pause ...` or `resume
...` line is red: "pause is gone: run <building> <N | all> sets how many run". A saved
program from before 293 holding one loads it as an `unparsed` line of its words ("pause data
center 1"), so its program and the library still load; any other unreadable saved line is
still refused.

**Readings** ([programs-readings.md](programs-readings.md)), written: a resource's name (`20%`
a percent, `20` an amount), `free processors`, `free land`, `idle pads`, `<resource> per day`,
`days since a purchase`, `<building> owned` (or `owned <building>`), `run day` (or `day`),
`year`, `years to the arrival` (or `years to arrival`), `alert level` (a percent, its `%`
optional), `<axis> rank` (`humanist rank`), `<good> demand` (a percent, its `%` optional), `speculators`,
`speculators countdown`, `atlas countdown`, `atlas ask`, `atlas next <action>` (`atlas next
land rush`, `grid disruption`, `lunar fracking`), `burst target <good>`,
`run number` (or `run`), `timeline` (or `timeline number`). A count with `%` is
red. `<reading> % N` before the comparison is the remainder (`if run day % 7 = 0`); red on
another reading or with no number. `research cheapest` reads as the cheapest-on-sale target.
