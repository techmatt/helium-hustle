# 552: bug hunt of 517-551

Scope: recent changes since 516's hunt (Dec 27), newest first: the credits record, launches, the Orbital
Drydock and dearer ships (550, 551), program tabs across runs (549), 548's rules, kept failure notes (543),
three ship colors (542), the opening (544), the stipend and starter projects (536-541). Balance left out.
Started 5:36am, Dec 29, 2026; stopped on yield after round 3 at 6:03am.

Fixed: rows 531-539 of [docs/qa-findings.md](../../../docs/qa-findings.md). Left: the rows marked 552 in
[qa-deferred.md](../../../docs/qa-deferred.md) and [qa-wont-fix.md](../../../docs/qa-wont-fix.md). No rule changed.

## Rounds

"Normal use" counts bugs an ordinary player would meet; the rest are rare cases, wording and polish.

| Round | Area | Ended | Normal use | Rare, wording, polish |
|---|---|---|---|---|
| 1 | 536-551: five readers with engine scripts, each finding then tried by a second reader; hunt.mjs A-F at 1280 light and 1920 dark; 549's and 550's own checks; contact sheets | 5:50am | 5 (rows 531-533, 535, the odds) | 8 |
| 2 | Program tabs through a hand and a program-made retirement, a wave won, unreadable drafts, an undo in the next run, startup programs (hunt.mjs G); 543's check | 5:57am | 0 | 1 (a rare undo) |
| 3 | The opening at 1x and 3x, the stipend above its least, the starter projects and their popups (hunt.mjs H, I); the sweep's sheets of Act 1 | 6:03am | 0 | 0 |

## The battle odds for a one-color fleet

Fleets against wave 1 with no intel, 16 battles each, the percent the page shows beside the wins:

| Fleet | Shown | Won |
|---|---|---|
| 17 Tenders | 79% | 0 of 16 |
| 20 Tenders | over 95% | 1 of 16 |
| 5 Dreadnoughts | 93.5% | 0 of 16 |
| 30 Pickets | 97% | 6 of 16 |
| 20 Cutters | 99% | 11 of 16 |
| 20 Hornets | 99% | 16 of 16 |

Even fleets read right. The strength behind the percent takes a third off a one-color fleet for its
colors; an all-Industry fleet needs more taken off than that (about 56 measured where the rule says 67),
and the percent climbs steeply near an even match, so a small error in strength is a large one in odds.

## What ran

- `hunt.mjs` (its header lists the steps; [web/QA-HUNTS.md](../../../web/QA-HUNTS.md) has the row).
- `npm run qa` with `HH_NEW=1`, on the build before the fixes. Two of its findings were the checker's own
  and are fixed there: an endless wave has nothing under "What would help", and a story popup over the
  Cortex takes the Esc meant to close it.
- 543's, 549's and 550's `check.mjs`. 550's expected the Tender's price from before 551; updated.
