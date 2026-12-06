# 273: pending rulings, renames, battle summary

`check.mjs` is the browser check of the battle summary (docs/ui/battle.md, *The battle
summary*) against a `vite preview`: into Act 2 by `toAct2()`, four warships by the cheat and
the calendar to the arrival, wave 1 lost on the Space screen; in the next timeline 60
warships, wave 1 won. Its run on the final build (Dec 6, 10:04am):

| Wave | Earth | Swarm | Ratio | Cause shown |
|---|---|---|---|---|
| 1, lost | 316 (4 ships, combat strength ×1) | 1,524 (41 units, intel rank 0) | ×0.207 | Too few ships: 316 against the wave's 1,524 |
| 1, won | 6,562 (60 ships) | 1,524 | ×4.306 | none |

Every check passed (fought on the Space screen, the summary in the result banner, both
sides' strength and multipliers, a cause only on the loss). Screenshots stayed in
`out/273_pending_rulings_renames_battle_summary/shots/` (executor checks only).

The lost wave's "what built the fleet" lines read 0 (shipyard output, alert level 0%):
timeline 1's alert bar starts with the first scout, and the cheat's fleet came before any.
