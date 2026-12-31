# Programs: fund lines

Split from [programs-verbs.md](programs-verbs.md) (470; its table has the plain `fund <project>
[N | max]`): a `fund` line's `up to N`, its line for one resource, and a Fund command's `up to rank K`.

**Fund up to N** (466, Matt). A repeatable project (a ship class, the Science Institute Grant, the Orbital Drydock) never
counts as finished, so its line has its own end, the one test (`goal_met`) wherever a goal is read:
- **`fund <project> [N | max] up to N`** is done once the project has completed N times this
  timeline (`projects::completions`). The last to set a rate wins, per resource: the line takes over every rate of
  the project, set by hand or by another line, at the same number too, and they end the day the N-th
  completes, whoever paid for it (`Run.project_until`, by project and resource; `projects::complete`).
  A rate set since, by hand or by a plain `fund` line, replaces it and has no end. Run with N
  complete, the line is done and ends any funding still set on the project (`projects::stop`).
  A rate the line replaced doesn't come back.
- **A plain `fund <project>`** is done once one has completed this timeline, and still sets its rate
  every pass, funding one after another.
- **Refused:** `up to` on a project built once, on a rate of 0 or on another verb, and `up to 0`. A
  variable at 0 for N is done; for the amount it stops the funding.
- **The warning** (`programs::warning`; the view's `warnings`, a parsed line's `warning`: two `line.` rows, a
  short one and the whole): a plain
  line of a repeatable project anywhere inside an `until done:`, but `fund <project> 0`. The line runs.
  (616) The other such warning is a text nothing sets ([programs-variables-text.md](programs-variables-text.md), *Text*).

**Fund one resource** (470, Matt). `fund <project> <resource> <N | max>` (`fund ai consciousness act
helium-3 2`) sets that cost's rate alone (`projects::fund_one`), at most its most a day; 0 stops it.
- **Done** once that cost is paid in full toward the next completion (`projects::funded`) or the
  project is complete (a repeatable one: once this timeline), wherever a goal is read; until then it
  sets its rate every pass. At 0 it is no goal. A project not open is a skip, unless the goal is met.
- **0 on a project not open now** (478; a faction project under its rank keeps its rates), with a
  resource or without: stops them, so none starts again when it reopens.
- **Each rate has its own end** (`Run.project_until`). This line keeps its rate's present end: one an
  `up to N` line set still ends at the N-th. Once that has ended the resource's funding
  (`projects::ended_at`: the entry stays) the line sets nothing and is done, its result's `why`
  saying so ("funding stopped after the 2nd Cutter, ..."; "Credits funding stopped ..." while
  another of the project's costs is still funded), until that rate is set by hand, a
  whole-project line short of its N or any other line with a higher N runs, or the run ends.
- **`... up to K`** (amendment #17447), on a repeatable project: sets that rate and its end, whoever
  set them, the other resources' rates and ends untouched. Done once K are complete, not when the
  cost is paid; run at K, it ends that resource's rate if one is still set.
- **Refused:** a resource the project doesn't cost (the error names those it does), no amount; `up to`
  as on a whole-project line (built once, a rate of 0, `up to 0`).
- *Fund up to N*'s warning is never on it. After a whole-project line in a loop, that line's rate
  holds until this one runs (accepted: Matt).

**`fund <ideology> up to rank K`** (431; a command line, not a verb: `Op::Command`'s
`up_to_rank`). A Fund line may carry a rank: it funds as a plain Fund line while that ideology's
rank is below K and is done at K or above (the day, nothing else), as `build <building> up to
N`; a day's repeats stop at K, and a count's days end there. Text `fund humanists up to rank 2`; Blocks gives a Fund row an "up to rank" box; the instructions
panel lists it with "Show all forms". K is a whole number; any other command refuses it.
