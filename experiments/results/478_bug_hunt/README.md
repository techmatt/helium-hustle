# 478: bug hunt of 461-477

Scope: recent changes since 458's hunt: the program language (463-472), Pause on popups (475), "New
game from…" with a startup program (476) and above all ATLAS's redesign (477). Balance left out.
Started 9:19pm, Dec 23. Fixed: rows 405-432 of [docs/qa-findings.md](../../../docs/qa-findings.md);
left to Matt: the row marked 478 in [qa-deferred.md](../../../docs/qa-deferred.md).

## Rounds

"Normal use" counts bugs an ordinary player would meet; the rest are rare cases, wording and polish.

| Round | Lens | Ended | Normal use | Rare, wording, polish |
|---|---|---|---|---|
| 1 | Eight readers over the changed areas (engine scripts on the built wasm), hunt.mjs A-D, the panels audited | 9:43pm | 3 | 15 |
| 2 | The new features against each other, a review of round 1's fixes, the game at its own speed | 10:03pm | 0 | 4 |
| 3 | A review of the whole diff, the pages naming ATLAS, the Blocks rows, hunt.mjs at two more sizes and themes, e2e, the sweep's screens | 10:17pm | 0 | 8 (four were gaps in this hunt's own fixes; one left to Matt) |

Rounds 2 and 3 were thin: the hunt stops.

## What ran

- **Engine scripts:** 1,200 random programs over 48,000 days of loops, `continue` and `break` against a
  second reading of the rule; ~4,100 random lines to text and back; 812 random games reloaded daily,
  ending on the same fingerprint; ATLAS's cycle through 22 retirements, falls and arrivals. No engine
  bug but `fund P 0` on a closed project (revision 192).
- **hunt.mjs:** below, all passing at 1280 light and 1920 dark; A, C and D again at 1280 dark on the last build.
- **`npm run qa`:** see the report's Checker section for its passes. Its contact sheets had shown only
  their first ~150 shots (Chrome repeats a capture past 16,384 px); they are now pages of 100.
- **The game at its own speed:** 458's `realspeed.mjs` on Act 2's timeline 4: no errors.

## hunt.mjs

`HH_URL=… HH_WIDTH=1280 HH_THEME=dark HH_ONLY=ABCD node experiments/results/478_bug_hunt/hunt.mjs`
against a `vite preview`, about 1-3 minutes; its header lists the steps, shots and `result-<steps>.json` go
to `out/478_bug_hunt/hunt/`.
