# 516: bug hunt of 494-515

Scope: recent changes since 493's hunt (c6441a0b): ideology's effects and the Mining Charter (515), the
Retirement page (514), one-pad loading, Buy Power, the Mass Driver's states and the Earth Tech grid (513),
program text hovers (512), `assign processors` (509), project funding (504, 506), lists and lookups
(495, 496). Balance left out. Started 12:01am, Dec 27. Fixed: rows 496-527 of
[docs/qa-findings.md](../../../docs/qa-findings.md); left to Matt: the row marked 516 in
[qa-deferred.md](../../../docs/qa-deferred.md). Rules: revision 218
([docs/rules-history.md](../../../docs/rules-history.md)).

## Rounds

"Normal use" counts bugs an ordinary player would meet; the rest are rare cases, wording and polish.

| Round | Lens | Ended | Normal use | Rare, wording, polish |
|---|---|---|---|---|
| 1 | Seven readers over the changed areas (engine scripts on the built wasm), hunt.mjs, contact sheets, real speed, the `npm run qa` sweep | 12:16am | 4 | 11 |
| 2 | Funding under the new rule, commands and markets, the gap and the calendar, random long careers | 12:44am | 0 | 2 |
| 3 | Lists, the rewritten texts against the engine, Act 1 as a new player; then a review of the whole diff | 12:50am | 1 | 6 |
| 4 | An Act 2 player on the page, every fix checked again, whole circles of runs by numbers | 1:04am | 1 | 2 |
| 5 | The pages round 4 left out (Library, program hovers, Earth Tech, Cortex, Timeline, Space, real speed), one more qa pass | 1:23am | 3 | 3 |

Round 2's long-career finder ran on until 1:11am; its one find (row 525) is counted in round 5. Round 5
was not thin: the hunt stopped by its clock.

The diff reviews also caught slips in this hunt's own fixes, not counted: two project texts still telling
the old split, and the breakdown's rank note judged by the wrong lines.

## What ran

- **Engine scripts on the built wasm:** 137 random funding games, about 16,700 short lines against the rule;
  10,068 command checks (cost, output, boredom, hover figures against the day's flows); 300 days one at a time
  against one jump, through retirements; 158 random careers (24 on the final build), 1.1 million days, every start and scenario (no crash, no negative stock, each shown price, rate and preview against
  what came, but for row 525); before/after careers on seeds 1-3, the same but for time.
- **In the browser:** hunt.mjs at 1280 light and 1920 dark (68 checks at the end), no failure; e2e whole, no failure;
  458's `realspeed.mjs`, a new game and Act 2, no errors.
- **`npm run qa`** (`HH_NEW=1`, three passes): frame gaps and slow replays on a loaded machine; "Esc doesn't close the
  Cortex" was the checker's own fixed 300 ms wait (now it waits for the close). On seed 13 the debug
  autopilot stopped before the ending. One more pass on a late build (seed 21): frame gaps, and row 524.

## kit.mjs and hunt.mjs

`kit.mjs` is the built engine in Node: start a saved start or a scenario, act, play days, read the view.
`HH_WASM=<folder>` keeps a script on a frozen copy of `web/src/wasm` while the page's is rebuilt.

`HH_URL=… HH_WIDTH=1920 HH_THEME=dark HH_ONLY=ABCDEFGH node experiments/results/516_bug_hunt/hunt.mjs`
against a `vite preview`, about a minute; its header lists the steps. Shots and `result-<steps>.json`
go to `out/516_bug_hunt/hunt/`.
