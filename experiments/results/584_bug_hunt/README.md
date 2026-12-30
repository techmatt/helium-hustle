# 584: bug hunt of 571-583

Scope: recent changes since 570's hunt (c5b1f3ed), 577-583 first. Started 3:24am, Dec 30. Fixed: rows
549-551 of [docs/qa-findings.md](../../../docs/qa-findings.md); left to Matt: the rows marked 584 in
[qa-deferred.md](../../../docs/qa-deferred.md); left as they are: those in
[qa-wont-fix.md](../../../docs/qa-wont-fix.md). No rules change.

## Rounds

"Normal use" counts bugs an ordinary player would meet; the rest are rare cases, wording and polish.

| Round | Lens | Ended | Normal use | Rare, wording, polish |
|---|---|---|---|---|
| 1 | Random programs' reasons in Rust; engine probes of Overclock Boost, Gardens, last-day rewards and a win; hunt.mjs A-F at 1280 light; the sweep's first pass | 3:36am | 2 (both deferred) | 4 (549, 550, two won't fix) |
| 2 | A win that skips four quests, a quest finished by the Retire, Gardens' card, A-F at 1920 dark, the check.mjs of 573, 578, 581, 582 and 583 | 3:48am | 0 | 1 (551, the checker's) |
| 3 | Overclock with the Boost and the talent, short of regolith (G); a drag, a breakpoint and 1x, 10x and 50x in Compact (H) | 3:49am | 0 | 0 |

The sweep (`npm run qa`): three passes on the old build, then seed 11 again with the fixes. It reached
Earth's Armada and left two slow frames of debug tools.

571, 572, 574, 575, 576 and 580 changed no play or page: the sweep and the full tests cover them.

## Scripts

- `hunt.mjs`: the page, steps A-H, ~5 min. Its header says what each step checks and how to run it.
- hh-core's `tests/line_says_fuzz.rs`: random programs edited between days; every reason is a whole
  sentence and names a line that could have given it.
