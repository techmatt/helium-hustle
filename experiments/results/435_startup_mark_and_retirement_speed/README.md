# 435: the startup mark is the library's; Speed after retirement

Two web-client changes (Matt, Dec 21, 2026). No engine rule changed: `RULES_REVISION` and
the golden game are as they were. How each works now: `docs/rules/programs-verbs.md`
(*Startup program*) and `docs/ui/menu.md` (*Speed after retirement*, *Libraries*, *Files*).

## What was built

- **The startup mark** is kept beside the page's library copy (`hh.library.startup`) and
  put back on every game the page loads with one `set_startup` (`store.ts`
  `keepStartupMark`). A game with no Bootstrap takes none, so the mark waits, moved by the
  page when a slot is deleted (`startupMark.ts` `markAfterChange`), and is sent once
  Bootstrap holds. The libraries file names the marked program; a backup carries its slot.
- **Speed after retirement** is a Settings select: Pause (the default), Keep previous, and
  the speeds offered now. The run summary's Continue, the timeline summary's Continue and
  Act 1's end take it (`store.ts` `newRunSpeed`).

## What the prompt had differently

The prompt says a retirement keeps the game's speed today. It did not: the run summary's
Continue played the new run at 1x (ruling 117), and only the autoplayer's Click through
resumed the speed before. The setting replaces that 1x; the summary still shows.

## The check

`check.mjs`, against `vite preview`, through the page's own controls: 35 checks, all
passing on the last run (4:15pm, Dec 21).

```sh
HH_URL=http://localhost:59913/ node experiments/results/435_startup_mark_and_retirement_speed/check.mjs
```

| Done-when row | What the check saw |
|---|---|
| Mark X, load an older save whose mark was Y or none: X still tagged | After loading each save the engine's mark, the stored mark and the one tagged row were all X, the game paused |
| ...and X loads at the next run's start | After a forced retirement Program A held X's lines |
| Pause: lands paused on the new run's first day | Speed 0, day 0, no action and no day in the 1.3 s after Continue |
| 200x: runs at 200x | The 200x button pressed, speed 200 |
| Keep previous: keeps the speed it had | 10x after a forced retirement at 10x; 3x after a retirement by hand at 3x |

Also checked there: the select's default and choices; a chosen 200x with 50x and 200x not
offered plays at 10x and stays listed; Restart this run keeps the mark; a game with
Programming and no Bootstrap shows the waiting tag, moves it up when the slot before is
deleted, keeps it through a rename, hands it to the game once Bootstrap holds, and can
unmark it; Export libraries names the marked program, Import libraries moves the mark only
when its program is overwritten, and Import everything restores the backup's mark.

Not checked in a browser: a fall's or a won timeline's Continue, Act 1's end, a program's
`retire` line, and the autoplayer's exemption. They reach the same `newRunSpeed` (read in
the code and by the diff review); the pure choice is unit-checked (`scripts/unit.mjs`).

## The browser lanes

`cdp.mjs` `launch` stores the setting as 1x where a script stores none, so e2e, qa and the
older write-up scripts play on after a summary's Continue as before. e2e's section 1 (the
forced retirement and its Continue) passed with it.
