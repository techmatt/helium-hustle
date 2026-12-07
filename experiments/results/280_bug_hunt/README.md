# 280: bug hunt (recent changes since 252)

Scope: recent changes since 252's hunt (`d5c6182`, Dec 5): 253-279, with the planner's
named surface first (the Alert level and Shipyard output renames, the battle summary and its
odds, the new building art, the Dec 5 balance content), then the other recent areas (the
Cortex tree, the Earth Tech grid, over-cap stock, the Sandbox run, Act 2's main quests).
Findings and what became of each: [docs/qa-findings.md](../../../docs/qa-findings.md), rows
212-221, and the deferred and [won't-fix](../../../docs/qa-wont-fix.md) rows marked 280.

## Rounds (Dec 6)

| Round | Lens, area | Time | User-facing bugs | Wording, polish |
|---|---|---|---|---|
| 1 | qa sweep (3 passes); the battle summary (`battle.mjs`), renames grep, art coverage | 3:28-3:55pm | 3: a dead Resume beside a fall's fight; faked bold in the summary; the retire hover's year cut at 1280 | 3: the alert level's units, "Shipyard output" (full), "×9.893" |
| 2 | Sandbox, over-cap cards, every Cortex tip (`round2.mjs`); Earth Tech maxed at 1280 light and 1920 dark (`paths.mjs`) | 3:55-4:05pm | 2: the SANDBOX tag squeezing the bars at 1280; Cortex tip contrast and faked bold | 1: the SANDBOX tag's faked bold |
| 3 | Act 2 at 200x through two timelines (`drive.mjs`, 11 min); reloads mid-fight and mid-fall (`odd.mjs`) | 4:01-4:22pm | 1: the summary in the fight's takeover at 1.6:1 on light | 2: a long breakdown label touching its figure; "1106 launches" |
| 4 | Odd input on the summary (Esc, space, 3, a nav tile, a resize, 720 px high); the qa sweep with the new checks | 4:22-4:48pm | 0 | 1: the dark tip's placeholder note at 4.17:1 |
| 5 | Content read of every text added since 252 (`content/prose.md` diff) | 4:48-4:55pm | 0 | 2 deferred (Matt's text) |

Rounds 4 and 5 were thin: the hunt stopped on yield.

## What held up

- The renames: no player-facing "concern" or "Earth production" left in `content/`,
  `web/src` or hh-core's view labels.
- Every building, project, research, nav and resource row has its art (now a unit check);
  275's cards, nav tiles and slides load in every qa pass (card art 26/26 seen).
- The odds read in their form on every wave seen ("behind 0.44× — under 5%", "ahead 3.65× —
  over 95%"); a loss always named a cause and what to build, a win neither.
- Sandbox: the date and boredom stand at 10x, Retire is refused, it survives a reload, off
  plays on. Over-cap prices refuse with "Needs more Titanium storage".
- Earth Tech maxed (four capstones, keyboard picks) audits clean at 1280 light and 1920 dark.
- The banner's Continue stays reachable at 1280x720 (the banner scrolls).
- Memory over 11 minutes at 200x: heap 8-30 MB, the save 130-780 KB (the deferred
  every-action save row).

## Scripts

All against a `vite preview`, run from `web/` (`HH_URL=http://localhost:<port>/`); output in
`out/280_bug_hunt/`. `battle.mjs`, `paths.mjs`, `round2.mjs`, and 252's `drive.mjs` and
`odd.mjs` rerouted into Act 2 by the driver's `toAct2` (252's own copies set Set current
quest to `qcountdown`, which has no saved checkpoint now). Each listed in
[web/QA.md](../../../web/QA.md), *QA checker*.
