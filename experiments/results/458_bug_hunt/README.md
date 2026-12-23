# 458: bug hunt of 447-457

Scope: recent changes since 446's hunt (f8e31b58), weighted to the planner's surfaces and their
interactions: the Cortex (449, 455), the three language researches (452), `until done:` over
skipped goals (456), Earth Tech (447, 448), Boomtown (453). Balance left out. Started 11:59pm,
Dec 22. Fixed: rows 376-400 of [docs/qa-findings.md](../../../docs/qa-findings.md); left to Matt:
the rows marked 458 in [qa-deferred.md](../../../docs/qa-deferred.md); left alone:
[qa-wont-fix.md](../../../docs/qa-wont-fix.md).

## Rounds

"Normal use" counts bugs an ordinary player would meet; the rest are rare cases, wording and polish.

| Round | Lens | Ended | Normal use | Rare, wording, polish |
|---|---|---|---|---|
| 1 | Readers over the changed areas, two new fuzz tests, hunt.mjs A-F at both widths | 12:40am | 4 | 10 (two old-save leftovers left alone) |
| 2 | A review of round 1's fixes and more reads | 12:50am | 5 | 6 (one left to Matt) |
| 3 | A second review, hunt.mjs A-G, e2e, the qa sweep started | 1:13am | 4 (one a crash in round 2's own fix) | 1 |
| 4 | The fixes again, and the new features against each other | 1:18am | 0 | 4 (hovers and hints) |
| 5 | A player's path through Act 2, Blocks edits, the Cortex page | 1:28am | 3 | 6 (a Theorem's undo left to Matt) |
| 6 | The program edits, Cortex and Earth Tech pages | 1:36am | 2 (both gaps in this hunt's own fixes) | 2 |
| 7 | The whole diff, saves and summaries, the panels; the qa sweep read | 1:56am | 0 | 2 (wording) |
| 8 | The last fixes, the view changes | 2:04am | 0 | 2 (a result's text, a rare edit) |

Rounds 7 and 8 were thin: the hunt stops. Every fix of this hunt's own fixes was made before
the first commit.

## What the sweep read

`npm run qa`, seeds 11-13, both widths and themes: 22 findings. Eight are the saved
checkpoints reading "stale: rules 178" (the page was built before they were rebuilt for revision
179); two are the debug autopilot's quest step at the Telescope timing out on seed 12, the stall
already on the deferred list (381); the rest are frame gaps of 250-700 ms and a slow replay check
with Rust builds running beside. It ran on round 3's page; the later fixes were driven by hunt.mjs and e2e.

## The game at its own speed

`HH_URL=… HH_PLAY=new|act2 node experiments/results/458_bug_hunt/realspeed.mjs`, about 3 minutes
each: a first game bought by hand, and Act 2's timeline 4 with an `until done:` program, no jumps or
autopilot. The clock kept 1x, 3x and 10x (1, 2.9 and 10 days a second), no page errors, and no frame
gap over 50 ms but one of about 0.3 s in the 1x tour of Act 2's pages. The new player read the
story, bought the second Solar Panel on day 91 and never got to research. With the contact sheets it
gave two polish findings, both left to Matt: two Earth Tech names and the right column's "need…", at 1280.

## hunt.mjs

`HH_URL=… HH_WIDTH=1280 HH_THEME=dark HH_ONLY=ABCDEFG node experiments/results/458_bug_hunt/hunt.mjs`
against a `vite preview`, about 3 minutes; its header lists the steps, shots and `result.json` go
to `out/458_bug_hunt/hunt/`. 115 checks, all passing at 1280 light and 1920 dark.
