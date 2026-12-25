# 493: bug hunt of 480-492

Scope: recent changes since 478's hunt (9b64ee6a): speculators, demand and Promote (483, 485), one launch
price and the shown numbers (489), project production and the alert level (486, 489), typed variables
(487), `load {}` (491), blank lines and colons (492). Balance left out. Started 5:49pm, Dec 24. Fixed: rows
434-495 of [docs/qa-findings.md](../../../docs/qa-findings.md); left to Matt: the rows marked 493 in
[qa-deferred.md](../../../docs/qa-deferred.md). Rules: revision 202
([docs/rules-history.md](../../../docs/rules-history.md)).

## Rounds

"Normal use" counts bugs an ordinary player would meet; the rest are rare cases, wording and polish.

| Round | Lens | Ended | Normal use | Rare, wording, polish |
|---|---|---|---|---|
| 1 | Eight readers over the changed areas (engine scripts on the built wasm), hunt.mjs, the panels audited | 6:20pm | 5 | 17 |
| 2 | A review of round 1, a new player, the page's code, saves, the `npm run qa` sweep | 6:34pm | 1 | 9 |
| 3 | A review, a mid-career player, automation, the game at its own speed, e2e | 6:52pm | 0 | 2 |
| 4 | Random players on the rendered page, typing in Text, the goals and career pages | 7:08pm | 1 | 9 |
| 5 | Every hover against its row, a review of the whole diff | 7:19pm | 2 | 1 |
| 6 | Every lock and refusal reason, a long career | 7:32pm | 1 | 3 |
| 7 | The in-game help against the engine, Blocks by hand, an ordinary player's sessions, e2e | 7:53pm | 3 (two older than 478) | 4 |
| 8 | The ends of runs and timelines, a review of rounds 6-7 | 8:06pm | 1 (older than 478) | 3 |
| 9 | The changed pages by hand in a browser, `docs/rules/` against the engine | 8:21pm | 0 | 3 |
| 10 | What earlier readers had left uncovered, a review of rounds 6-9, e2e, hunt.mjs | 8:28pm | 0 | 1 |

Rounds 9 and 10 were thin: the hunt stops. Reviews also caught slips in this hunt's own fixes, not
counted: lost keyboard focus in Blocks (round 3), and the Timeline view's gap card, wrong after
round 8's date fix (round 10).

## What ran

- **Engine scripts on the built wasm:** 3,100 random programs over 42,500 days, each line with a variable
  against the same line with the name typed in; 6,200 programs to text and back; about 6,000 days of
  random mid-career play and 3,180 days of random starts with every shown rate, price, breakdown and
  launch figure against the next day; 65 old checkpoints from git (revisions 187-201) loaded and
  played; replays bit-identical.
- **The page's own code rendered in Node** under random players: no crash, no unfilled text.
- **e2e whole**, on the starting build, after rounds 2, 3, 6 and 9 and on the last: 267 checks, no failure.
- **`npm run qa`** (`HH_NEW=1`, three passes): only frame gaps and slow replays, on a loaded machine.
- **A second interpreter** written from the rules pages, against 300 random two-tab programs over 18,000
  days: no difference. Demand, waves and launch pay recomputed from the pages over 400 days: the same.
- **"Your next base will start with":** 396 lists against the run that really began: none differed.
- **The game at its own speed** (458's `realspeed.mjs`): a new game and Act 2's timeline 4, no errors.

## hunt.mjs

`HH_URL=… HH_WIDTH=1280 HH_THEME=dark HH_ONLY=ABCDEFG node experiments/results/493_bug_hunt/hunt.mjs`
against a `vite preview`, about 2.5 minutes; its header lists the steps. Shots and
`result-<steps>.json` go to `out/493_bug_hunt/hunt/`.
