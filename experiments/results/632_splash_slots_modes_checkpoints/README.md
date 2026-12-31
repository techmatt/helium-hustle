# 632: the splash screen, save slots, the mode view, checkpoints

As built: [docs/ui/menu.md](../../../docs/ui/menu.md) and [docs/ui/saves.md](../../../docs/ui/saves.md).
`check.mjs` is the browser check of every done-when line, a part at a time (its header).

## Sizes (Dec 31, 2026; rules 283)

Characters of JSON, one byte each on disk before the browser compresses them (`check.mjs late` and `size`,
from Mid-Act 2, Timeline 4):

| What | Size |
|---|---|
| A checkpoint in Act 1's first days | 10 KB |
| A checkpoint in timeline 4 or later: a run's first day | 250 KB (mean of 20) |
| The same, kept in play | 285 KB (mean of 3) |
| Of its state, the run, the career | 94 KB, 37 KB |
| The action list a checkpoint leaves out, there | 29,963 actions, ~1.5 M characters |
| The site with 26 checkpoints (21 runs, 3 kept, 2 quests), as the browser counts it | 3.5 MB |

A full slot late in a career, computed from those: 5 autosaves, 3 kept, 17 main quests, ten runs in each of two
timelines, three timelines' starts and Act 1: 49 checkpoints, ~12 MB of JSON, ~7 MB as the browser stores it. Three
such slots take ~20 MB. With their action lists the same 49 would be ~85 MB a slot.
