# 292: bug hunt (recent changes since 280)

Scope: recent changes since 280's hunt (`9715db0`, Dec 6): 281-291, the planner's named
surface first (290's Cortex loadouts, points, gauges, `research cheapest` and wave
achievements; 289's effect lines, Earth Tech rows, Fringe and cheats' reveals; 288's Act 1
as one run and its handoff; 281-283's battle summary, achievements grid and milestones).
Findings and what became of each: [docs/qa-findings.md](../../../docs/qa-findings.md), rows
225-240, and the deferred rows marked 292.

## Rounds (Dec 8)

| Round | Lens, area | Time | User-facing bugs | Wording, polish |
|---|---|---|---|---|
| 1 | Code read of 281-290's diffs (6 readers, each finding checked by a skeptic: 10 of 24 held); the qa sweep (3 passes) | 1:47-2:25am | 6: the Cortex plan's "next", demand's unit, Earth Tech's popup and the Timeline pins after 289's trims, Act 2's first run "Act 1–now", run-length entries a day late; faked italics | 3: alert readout's `%`, the strip's boredom rate, a stale rules line; 4 checker false positives |
| 2 | The captures looked at as a player (6 readers over pass 11 and 13's shots); `hunt.mjs` on the old and new build | 2:25-2:35am | 3: achievement rows scrolling sideways at 1280, Earth Tech labels running together, the strip dated "Year 1" over the calendar | 5: Funnel's cut sentence, "1 FREE POINTS", "1 days", "Plan: 0 to take", Broad Front's "row 5" |
| 3 | Code read of the web side for stale state and odd input (4 readers, skeptic-checked: 6 of 10 held) | 2:35-2:50am | 3: Act 2's first run at Act 1's speed after the Telescope, a clicked Cortex node taking Space (bought a rank), an Earth Tech part's stuck hover | 1: "cap tomorrow" under a full bar |
| 4 | The qa sweep (3 passes) and `hunt.mjs` (1280 light, 1920 dark) on the fixed build | 2:48-3:16am | 0: known banners over controls, known "Year 1" dates, frame gaps under load | 1: the funnel check still misfiring (the science row's amount and rate run together) |
| 5 | Content read of 281-290's new text (achievements, Earth Tech rows, events, story) against the rules | 3:00-3:15am | 0 | 6: "single day", "any Earth Tech track", "−40%", the Armada goal, "over 0.6", "Fixed programs" |

Stopped on yield after rounds 4 and 5, both thin.

## What held up

- Battle odds and the summary (281-283), ideology milestones and the rank-5 projects: no
  finding in any round.
- The Cortex's ordered loadouts and auto-spend take points in list order; only the plan's
  "next" was wrong (now `cortex::next_take`, the same test the spend uses).
- Act 1's handoff: the save, the chronicle and Recent Activity agree once the run mark starts
  on 2120's day 1.
- Effect lines against the rules: every Earth Tech row and Pick one part matched its content
  after 289's trims; only the popup and the Timeline pins had lost them.

## Scripts

`hunt.mjs` against a `vite preview` (`HH_URL`), run from `web/`; output in
`out/292_bug_hunt/hunt-<width>-<theme>/`. Listed in [web/QA.md](../../../web/QA.md).
