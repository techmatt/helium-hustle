# 399: bug hunt of 382-398

Scope: recent changes since 381's hunt (16447020), weighted to the planner's new surfaces:
the Menu (396), the game in play's storage (398), and the Programs load block, Text drafts
and pad commands (393, 395, 398). Started 1:53pm, stopped on yield after thin rounds 2 and 3.
Findings 321-336 in [docs/qa-findings.md](../../../docs/qa-findings.md); the rest in
[qa-deferred.md](../../../docs/qa-deferred.md) and [qa-wont-fix.md](../../../docs/qa-wont-fix.md).

## Rounds

| Round | Lens | Time | User-facing bugs | Wording, polish, checker |
|---|---|---|---|---|
| 1 | The new surfaces: hunt.mjs A-E at 1280 (Menu layout, odd input on loads, storage across reloads and tabs, Text drafts against the Library, files), plus a 4-area code read with adversarial verify (Menu, storage, Programs UI, engine programs) | 1:55-2:35pm | 11 fixed (321-331); 3 deferred; 3 won't fix | 2 fixed (332 cut save names, 333 faked mono italic) |
| 2 | The full qa sweep (3 passes, 37 findings, all checker noise or polish), the Programs editor driven hard (hunt.mjs F: colors vs text scrolled four ways, Tab/Shift+Tab/Ctrl+Z, keystroke draw time, pad forms, Blocks round trip), and an independent review of round 1's fixes | 2:35-3:00pm | 0 new (the review found 9 holes in round 1's own fixes, all fixed before commit) | 334 ("have N" cut), 335 (a quote breaking in All instructions), 336 (qa's audit noise) |
| 3 | hunt.mjs A-G at 1920 dark and 1280 light on the fixed build (G: two tabs opened at once), 396's four save checks, e2e | 3:00-3:15pm | 0 | none: two thin rounds, the hunt stops |

## Holes the review found in round 1's fixes (fixed before commit)

- The early `hh.claim` stopped the playing tab even when the new page then could not open
  IndexedDB and only held the save: now written once the store is open.
- Two tabs opened at once could both stand down: the newer claim wins (ties by page id).
- A page back from the bfcache checked only `hh.save`'s page: it reads the claim too.
- Save as and Overwrite from a stood-down or held page wrote the stand-in game.
- Wipe's `deleteDatabase` on a blocked page could leave the reloaded page's open queued with
  no `blocked` event: the open now gives up on its own clock too.
- The Library's render-time `draftDirty` replaced the editor's parse, defeating the draft-flag
  fix; a header-only draft enabled Save then was refused after setting variables; a Library
  Load in Blocks dropped a kept draft without clearing its flag; a storage-full paged save's
  download notice claimed more than the file holds.

## Checks run on the final build

hunt.mjs A-G at 1280 light and 1920 dark (all pass), 396's saves/paths/files/points checks
(45, 14, 24, 12 of the same), 398's browser and storage checks (25 and 15), qa (3 passes),
e2e, `npm test`.

## Files

- `hunt.mjs`: steps A-G (web/QA.md). `HH_URL=… HH_WIDTH=1920 HH_THEME=dark HH_ONLY=ABCDEFG node experiments/results/399_bug_hunt/hunt.mjs` from the repo root.
