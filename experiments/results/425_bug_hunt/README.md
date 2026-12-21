# 425: bug hunt of 400-424

Scope: recent changes since 399's hunt (547bce12), weighted to the planner's new surfaces:
program line results (413), breaks (416), buy-at-cap done (417), the Programs tab row and
Adversaries order (418), multi-track `focus` and the instruction hovers (420, 424), the
imported prose (421), panel headers (415) and Ideologies' tally (423). Started 5:46pm.
Findings 338-351 in [docs/qa-findings.md](../../../docs/qa-findings.md); the rest in
[qa-deferred.md](../../../docs/qa-deferred.md).

## Rounds

| Round | Lens | Time | User-facing bugs | Wording, polish, checker |
|---|---|---|---|---|
| 1 | The new surfaces: hunt.mjs A-F at 1280 light, plus a six-area code read (413+417, 416, 415/418/423, 420/424, 421's prose, 402-409) | 5:46-6:18pm | 4 (338-341) | 6 (342-347) |
| 2 | The full qa sweep (3 passes), hunt.mjs at 1920 dark, an adversarial review of round 1's fixes, the items' own checks (413, 416, 417, 418, 420) | 6:18-6:36pm | 1 (348) | 2 (349, 350), and the autopilot's stall (deferred) |
| 3 | hunt.mjs A-F at 1280 light and 1920 dark on the final build | 6:36-6:48pm | 0 | 0 |
| 4 | A qa pass (seed 11, 1280) and e2e on the final build, nothing running beside | 6:51-7:10pm | 0 | 1 (351: three stale e2e checks); qa's 6 findings are the autopilot's stall and its `ending`, three frame gaps of 267-400 ms and a 535 ms speed press: two thin rounds, the hunt stops |

## Holes the review found in round 1's fixes (fixed before commit)

- Ending a break on any speed press also dropped a break raised by that very press (the
  days the page owed are played inside it): the pause those days raise now stands (348).
- Ctrl+S committed a half-typed count by blurring and refocusing its box, which selected
  the whole number: it sends the box's `change` instead, the caret left alone.
- The first line-results fix kept a whole finished pass through the wrap, against 413's
  ruling (a trailing note's wrap clears at once): narrowed to the lines the step itself
  found locked.

## The autopilot's stall (deferred)

qa's end plays the debug autopilot on from the last debug scenario, `fumes_jump`. On all
three passes it stopped at "Stalled (40000 days with no step met) … 5 steps met (last: M4
First Retirement); 19 left", so the later-act panels were not audited. Reproduced alone
(`out/` scratch, the page's `hhDebug.pilot`): the open quest is Artificial Cognition; the
project has only credits set (30 a day; paid 11,820 of 25,000 credits, 20 of 2,000
Science, 39 of 1,000 Titanium, no Circuits), with 180k credits held, one processor and 16
buildings in runs of about 2,460 days. From the `cortex` scenario (that quest done) the
autopilot reaches Earth's Armada in 2 s. Not pinned: which change since 399 it came with,
or whether 399's sweep reached the wall (its report listed no `ending` finding). A native
`hh-sim accelerate --seed 11` from a new game did not finish in 10 minutes.

## Checks run on the final build

hunt.mjs A-F at 1280 light and 1920 dark (all pass); the F check of a break under a speed
press fails on the build before the fix. `check.mjs` of 413, 416, 417, 418 and 420;
`npm test`; `cargo test-all`; e2e (green once its three stale checks read today's game).

## Files

- `hunt.mjs`: steps A-F (web/QA.md). `HH_URL=… HH_WIDTH=1920 HH_THEME=dark HH_ONLY=ABCDEF node experiments/results/425_bug_hunt/hunt.mjs` from the repo root; output in `out/425_bug_hunt/hunt/<width>-<theme>/`.
