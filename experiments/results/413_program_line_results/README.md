# 413: program line results this pass

The program editor tints each row's ⠿ drag handle by the line's last result since the
pointer last wrapped to the top: green success, amber partial or skipped, red failed, grey
none. Rules: [docs/rules/programs.md](../../../docs/rules/programs.md), *Running*; the
ruling: [docs/rulings/programs-panels.md](../../../docs/rulings/programs-panels.md), *Line
results this pass*.

## Browser check (2026-12-20)

[check.mjs](check.mjs), against a `vite preview` of this commit, a fresh game, paused, one
processor, stepping a day at a time. Program A (Text mode): `idle`, `build data center`
(unaffordable: its circuits pass their cap), `sell cloud compute`.

| Day | Idle | Build Data Center | Sell Cloud Compute | Pointer |
|---|---|---|---|---|
| 0 | none | none | none | line 1 |
| 1 | success | none | none | line 2 |
| 2 | success | failed ("failed: needs more Circuit Boards storage (it holds at most 10)") | none | line 3 |
| 3 | success | failed | success | line 1 (wrapped; the pass still shown) |
| 4 | success | none | none | line 2 (the new pass's first step cleared the rest) |

Every row's box (334 px wide; 31, 55 and 31 px tall) and every grip's (14 px) measured the
same on days 0 to 4: no reflow, no width change. The grip's hover card read the failure
reason; the Programs view's Blocks mode showed the same tints.

Shots (the right column, 2×): [rows-0-none.png](rows-0-none.png) (before any line ran),
[rows-1-red-green.png](rows-1-red-green.png) (day 3), [rows-2-cleared.png](rows-2-cleared.png)
(day 4).
