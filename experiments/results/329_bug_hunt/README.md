# 329: bug hunt (recent changes since 322)

Scope: 323-328 (the timeline records' wave bonus, Alert and the Telescope, the battle
rebalance and its achievements, program variables), plus 322's deferred rows by that hunt's
picks. Findings: [docs/qa-findings.md](../../../docs/qa-findings.md) rows 264-280, new rows in
[qa-deferred.md](../../../docs/qa-deferred.md) and [qa-wont-fix.md](../../../docs/qa-wont-fix.md).

## Rounds

| Round | Lens | Found (user-facing bugs / wording or polish) |
|---|---|---|
| 1 | 322's seven deferred rows; hunt.mjs at 1280 light; code reads of 324-328 by area | 9 / 4 |
| 2 | Screenshot review of round 1's captures; qa `HH_NEW` on the first fixes | 3 / 3 |
| 3 | qa `HH_NEW` and hunt.mjs at 1920 dark on the fixed build; content read of 323-328's text | 0 / 6 (thin) |
| 4 | The full qa sweep (seed 13, 1280 + 1920 light, `HH_NEW=1`) | 0 / 3: two stale qa checks, one overlap under a debug notice (thin) |

Stopped on yield after rounds 3 and 4.

## What the deferred rows turned out to be

- **The slow Blocks switch** (322: ~550 ms): one forced style and layout of ~440 ms. Chrome's
  profile put all of it in font fallback: ⇤ (the indent mark) is the first glyph on the page
  that no bundled font has, and the system font search runs once per page. Laying out one
  hidden span of ⇤↻ while the engine loads moved the switch to ~35 ms. `frames.mjs HH_ONLY=G`
  timed every non-ASCII glyph in `web/src` and `content/`: the first missing one costs
  ~420 ms, every later one ~0 ms, so one warm-up covers the whole set (28 glyphs the bundled
  Plex and Rajdhani subsets lack, by fontTools).
- **The battle's first frame** (~250 ms): long-animation-frame shows ~12-18 ms of script, no
  blocking time and no exotic glyph (only × — ·). The rest is rendering in headless Chrome
  (software GPU). Moved to won't-fix with that evidence.
- **ATLAS's first day:** recomputing his numbers in state at run start overwrote the last
  day's ask before the settle counted it, which changes play. So the fix is in the view only
  (`atlas::card_numbers`, `countdown_at`, `attention::slow_at`). The fingerprint did not move.

## Scripts

Run from `web/` against a `vite preview` of a static build:

- `HH_URL=… [HH_WIDTH=1280] [HH_THEME=light] [HH_ONLY=ABCD] node ../experiments/results/329_bug_hunt/hunt.mjs`
  A: the fall (status bar date, wave line); B: the Alert card and the Telescope; C: variables
  (odd numbers, a full table, the first Blocks switch profiled); D: 322's deferred rows
  (ATLAS on a new run's first day, the `to_projects` mark, a locked building's reason).
  Shots and `log.txt` go in `out/329_bug_hunt/hunt-<width>-<theme>/`.
- `HH_URL=… HH_ONLY=G|B|F node ../experiments/results/329_bug_hunt/frames.mjs`: G times each
  glyph's first layout (`HH_GLYPHS` limits the set); B and F give the long-animation-frame
  breakdown of the battle's opening and the first Blocks switch.

What a later hunt should rerun lives in qa: `HH_NEW` *variables* and *fall* (web/QA.md).
