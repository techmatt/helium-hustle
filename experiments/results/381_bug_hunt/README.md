# 381: bug hunt of 342-380

Scope: recent changes since 341's hunt (18db68f9), weighted to the planner's new surfaces
(376's Cortex draft and career-wide pickers, 377's Restart, 378's generalist). Started 11:42pm,
stopped on yield 1:25am after thin rounds 5 and 6. Findings 305-312 in
[docs/qa-findings.md](../../../docs/qa-findings.md); the rest in
[qa-deferred.md](../../../docs/qa-deferred.md) and [qa-wont-fix.md](../../../docs/qa-wont-fix.md).

## Rounds

| Round | Lens | Time | User-facing bugs | Wording, polish, checker |
|---|---|---|---|---|
| 1 | The new surfaces: Cortex draft, pickers, Restart, every tile (hunt.mjs A-D, 1280 and 1920), plus a code read of 376-377 | 11:45pm-12:08am | 3 fixed (305-307) | 4 deferred (nav name, Earth Tech breaks, a status cut, a paused retire's unlocks) |
| 2 | The generalist: the live autoplayer at 200x through a fall into timeline 2 (280's drive.mjs, 10 min), one seed per tier natively (8 timelines, strong and casual); the full qa sweep | 12:05-12:22am | 1 fixed (308) | qa blind since 293 and 357 (309-311); Act 2 names squeezed (deferred) |
| 3 | Paths not yet driven: the page without `?dev` (372), Start from, Autoplay Off; odd input on the draft (Space mid-Cortex, mashing) and Restart (under a story page, a dirty buffer) | 12:22-12:25am | 0 | 2 won't fix |
| 4 | The fixed qa sweep (run 1 played again, Act 2 to First Contact, the fall and timeline 2) and e2e | 12:25am-1:15am | 1 fixed (312, from 328) | e2e stale twice (372, act2 flag); Act 1's first command cut, Stats after Act 1, a flaky autopilot stall (deferred) |
| 5 | Text Apply against the Variables panel (hunt.mjs G: headers, a panel change under a clean and an edited text, Restart after Apply) | 1:20am-1:35am | 0 new (312's first fix showed a stale header; fixed before commit) | none |
| 6 | hunt.mjs A-G at 1920 dark on the build with every fix | 1:22am-1:25am | 0 | none: two thin rounds, the hunt stops |

## What the checker missed, and why

qa had stopped checking two of its three big stretches without saying so:

- **Run 1 was never played** (since 293, Dec 8): Cheats are on by default and own every
  programming unlock from day 0, and run 1's loop ends when the Programs tile shows. Each
  pass logged "run 1's end" at 0:09. It now switches Cheats off before its new game.
- **Act 2 never reached First Contact** (since 357): `toFirstContact` matched the slide's
  "nobody built", which 357 rewrote; and when the hand retirement's return opened on First
  Contact, it read it away unseen. Now by scene id (`data-scene="scouts_first"`), stopping there.
- Its grammar program used the pre-360 forms (`program B`).

e2e failed twice on stale expectations (Achievements' `act2` flag counted as Act 1's;
`#check-replay` behind the Developer section since 372), then red on a real one (312): since
328 a Text Apply rewrote the typed text to the engine's at once.

## The generalist (378)

The live autoplayer (strong, wasm) played from 2120 through timeline 1's fall into timeline
2 (2186) in 10 minutes at 200x with no page error, heap 11-27 MB, save 1.1 MB. Natively, seed
5951 played 8 timelines as strong (152,344 ticks, 87 s) and casual (103,675 ticks, 12 s) with no
panic or stall. `farm-seeds` was not on this item's PATH, so the planned 16-seed farm did not
run (seeds 5951-5966 taken, only 5951 played).

## Files

- `hunt.mjs`: steps A-G (README in web/QA.md). `HH_URL=… HH_ONLY=ABCDEFG node ../experiments/results/381_bug_hunt/hunt.mjs` from `web/`.
- The page's debug hook gained `hhDebug.view()` (read only).
