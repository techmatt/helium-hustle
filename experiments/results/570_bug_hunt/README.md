# 570: bug hunt of 553-569

Scope: recent changes since 552's hunt (3b4b3984). Balance left out. Started 4:32pm, Dec 29. Fixed: rows
541-547 of [docs/qa-findings.md](../../../docs/qa-findings.md); left to Matt: the row marked 570 in
[qa-deferred.md](../../../docs/qa-deferred.md). Rules: revision 251
([docs/rules-history.md](../../../docs/rules-history.md)).

## Rounds

"Normal use" counts bugs an ordinary player would meet; the rest are rare cases, wording and polish.

| Round | Lens | Ended | Normal use | Rare, wording, polish |
|---|---|---|---|---|
| 1 | Readers over pads, quests, battle and the web diff; engine.mjs; hunt.mjs A | 4:41pm | 3 (541, 542, 545) | 2 (543, 544) |
| 2 | Quest box and teaching quests (hunt.mjs B, C), the `npm run qa` sweep and its contact sheets | 4:53pm | 2 (546, 547) | 1 (deferred) |
| 3 | Battle view (555's check.mjs, D), Act 1 research and speeds (E), hands-free markers (F), all of it at 1920 dark, a new game at real speed (552's step I) | 5:00pm | 0 | 0 |

## Scripts

- `engine.mjs`: no browser, ~12 s. Random `set pads` and `load pads … above` games against a second reading
  of the rules, text round trips, completion, what ends a hands-free run.
- `hunt.mjs`: the page, steps A-H, ~3 min. Its header says what each step checks and how to run it.
