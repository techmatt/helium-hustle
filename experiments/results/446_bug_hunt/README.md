# 446: bug hunt of 426-445

Scope: recent changes since 425's hunt (190998d8), weighted to the planner's surfaces and
their interactions: Programs (430, 431, 436, 438, 441, 442, 443), Earth Tech ×10 and its save
conversion (444), libraries and old saves (435), the Cortex planner, Ideologies' breakdown and
Uptime (432, 434, 437, 445), 440's refactors. Balance left out. Started 12:37am, Dec 22.
Fixed: rows 361-375 of [docs/qa-findings.md](../../../docs/qa-findings.md); left to Matt: the
three rows marked 446 in [qa-deferred.md](../../../docs/qa-deferred.md).

## Rounds

| Round | Lens | Time | Would be hit in normal use | Wording, polish, checker |
|---|---|---|---|---|
| 1 | Seven code readers over the changed areas; hunt.mjs A-G at 1280 light; nine items' own checks | 12:37-12:55am | 13 | 9 |
| 2 | A review of round 1's fixes, four more reads, hunt.mjs A-H, contact sheets | 12:55-1:11am | 5 (one a regression of round 1's own fix, caught before its commit) | 5 |
| 3 | A review of the commit and three reads (interplay, Earth Tech and the Cortex, texts); hunt.mjs D-H at 1920 dark | 1:11-1:27am | 0 | 5 |
| 4 | Four fresh reads (the fixes, old saves, views at their edges, programs at run boundaries); the full qa sweep (seeds 11-13, both widths, both themes); hunt.mjs A-H at 1280 dark | 1:23-1:44am | 0 | 5 (two of them qa's own checks) |

Two thin rounds in a row: the hunt stops.

## hunt.mjs

`HH_URL=… HH_WIDTH=1280 HH_THEME=dark HH_ONLY=ABCDEFGH node experiments/results/446_bug_hunt/hunt.mjs`
against a `vite preview`, about 4 minutes; its header lists the steps, shots and `result.json`
go to `out/446_bug_hunt/hunt/`.

## What the sweep read

16 findings over three passes: on each, frame gaps of 340-450 ms (three) with Rust builds
running beside, the forced retirement's date (qa's own check, stale since 445) and a ship's
"1,260 / 1,260" wrapped in its bar (fixed); on one, the speculators' pools read on two days
(qa's own). The autopilot now reaches Earth's Armada on every pass, so 425's deferred stall
at Artificial Cognition didn't recur (its row is gone from the deferred list; which change
ended it was not looked for) and the late panels were audited.

A last pass on the final page (seed 11 at 1920, beside e2e and the Rust tests) had none of these
three text findings; the autopilot's quest step at the Telescope timed out once, the stall
already on the deferred list (381).

A review of rounds 3-4's fixes found an `else` whose own `if` had run could run too, once, after
the chain waiting beside it was deleted: fixed, tested. Left alone: a tab whose lines change and
change back inside one fast redraw keeps its older days in "fired k/10".

441's own `check.mjs` step "4: B saved" fails on this build: 443 made an emptied tab lose its
source, so the script is stale, not the game.
