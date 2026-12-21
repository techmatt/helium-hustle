# 429: the deferred batch

The small calls Matt approved on Dec 20, each at its recorded default, plus his placeholder
text (amendment 14) and 428's calls (amendment 15). No play changed: `RULES_REVISION` stays
164 and the golden fingerprint is unmoved; only the golden content hash moved (text).

## What each part did

| Part | Result |
|---|---|
| 1 Wording lines | Space's intel line, the ship's fund line (`fund_help`, `until_done_help`), `focus_help`'s Focus share, Ice Extractor Tuning's "once you pick". The Fund commands keep their two figures, now filled from the config (part 15 overrode "drop the figures") |
| 2, 3 `break` | Its card says "at the end of any day a program passes it"; `break` inside `load {…}` is allowed by ruling (docs/rulings/programs.md, programs-panels.md), named on the `load` card and in docs/rules/programs-verbs.md |
| 4 Adversaries | The cards' order is frozen while the pointer is over the panel (`web/src/ui/heldOrder.ts`): a card that appears meanwhile goes last, one that leaves drops out, and the sort returns as the pointer leaves |
| 5 Ctrl+S | `web/src/ui/saveKey.ts`: a Latin letter decides (Dvorak's Ctrl+O no longer saves, its S does); the key code decides only where the key types no Latin letter (Cyrillic, Greek) |
| 6 Hands-off marker | See *Browser checks* |
| 7 Import everything | A failed final write reloads to the game in play, paused, with a notice carried over the reload in sessionStorage (`hh.reloadNotice`); the backup's libraries, saves and settings stand |
| 8 Set-aside export | `save.ts` `asideFile`: a paged save's actions are read from IndexedDB and written inline; missing chunks are listed in `actionsMissing` (`[from, to)`), named beside the row, and the file is named `-partial`. Reads only |
| 9 One row | `web/src/ui/ListRow.tsx` (`useRowMenus`, `ListRow`) under the Library, Talents and Saves lists. Saves' "…" menu now closes when focus leaves its row, as the Library's does; its Delete confirm stays |
| 10 Lean watch | `timelines --lean` skips the ship-funding, Earth Tech, market and achievement reads; `ab` passes it to its arms, `ab --full-watch` does not. See *The paired read* |
| 11 `battle_play` | Removed from `hh-wasm` (no caller in `web/` or `scripts/`); the three old write-up scripts that called it carry a note |
| 12 Record rows | Already fixed on main: no row nests parentheses (`web/scripts/unit.mjs` pins the sentence form) |
| 13 Stale docs | docs/principles.md's run 1 bands now point at the milestones file and say the check is paused since 288; the `run3_telescope` row's caution (one sample across seeds) moved to docs/strategies-search.md |
| 14 Placeholder text | The table in the report. Already fine on main: Act 2's objective, Broadcast Tower's card sentence, every event's summary |
| 15 428's calls | Below |

## 428's calls (part 15)

- The tier order assert (`agents::tiers`) is off behind `TIER_ORDER_CHECKED`, with a note
  that 428's Depot stores turned it red and 430 turns it back on. The test's other assert
  (casual's run 1 research) still runs.
- `demand_ceiling` and `boredom_modifiers.base_rate_mult` are gone, key, field and rule. The
  demand ceiling is `max_demand`; boredom's growth has no project multiplier.
- Research cards print "Opens project" and "Opens research" lines (`view/effects.rs`
  `opened_by_research`).
- The Retire list adds "Cortex points and talents" and "Earth Tech progress", each once its
  page is open.
- Fund descriptions fill `{gain}` and `{loss}` from `fund_push` and `fund_cross_penalty`.
- The Research header names the completed projects that keep research (`research_keepers`);
  the view carries the names, the page only prints them.
- Text: the Logistics talent, Blueprint Archive, Earth's Armada's reward line, Dream +50%.

`scripts/effect_audit.json` lost the two dead-key exceptions; `TechWhen::All`'s now says kept.

## The paired read

`hh-sim ab knob:min_gap 1,3 --timelines 2`, 12 fresh seeds (6645-6656), farmed at commit
94f6cb7f, once under the lean watch and once with `--full-watch`: the two tables are the same
line for line (play differed between the arms on 12 of 12 seeds, so the read is not empty).
`ab_lean.txt` and `ab_full.txt` hold them. `the_lean_watch_plays_the_same_game` pins the same
on one career in the fast lane.

Time: one thread, `timelines --seed 4031 --timelines 3`, twice each, a browser check running
beside it: 11.9 and 11.4 s whole, 10.7 and 10.0 s lean (about 11% less). The farmed pair's
wall times are no comparison (the first paid the farm's build).

## Browser checks

`browser_checks.mjs` (against `vite preview`: `HH_URL=http://localhost:PORT/ node
browser_checks.mjs`, `SECTIONS=H1,B1,…` for some; it writes under `out/429_paged_batch/`).
No console error in the whole pass.

- **The hands-off marker (part 6).** `nowrap` alone left Program E on a second row at 1280
  (the tabs had 392 px of the ~461 they need), and the bar's gaps could give back only 64 of
  the 69 px missing. So the tab row's marker is the short "Hands off: N days", the full line
  leading its hover (the Achievements page keeps the full line); the bar's gap is 8 px; and
  under the 1600 layout the row's buttons take 5 px of side padding, which Text mode's extra
  Apply button needed. Read at 1280 and 1600, Blocks and Text, at 1 day and 1,301 days: the
  five tabs on one row, the marker on one line, nothing past the window's edge.
- **The `break` card** reads "A break pauses the game at the end of any day a program passes
  this line, and opens Programs on it. … A break can also go in the braces of a load line."
- **Adversaries:** with the pointer over the panel, ATLAS arriving (it sorts first) was
  appended below the Swarm and the Speculators, and moved first as the pointer left. No
  card changed state under the pointer in 800 days of the checkpoint, so that case is covered
  only by the unit checks of `heldOrder`.
- **Ctrl+S:** `key 's'` on `code KeyO` saves; `key 'o'` on `code KeyS` does not.
- **The three lists:** menus open, close on Esc, on a press outside and on focus leaving the
  row; rename by Enter, cancel by Esc; the Library's armed "Overwrite?"; Saves' Delete confirm.
- **Import everything:** with the final write made to throw, the page reloaded to the game in
  play, paused, under "Loading a backup file failed (…). The backup's saves, libraries and
  settings were restored; the game in play goes on, paused."; the Library held the backup's
  program and still did after 3 s of play.
- **Set-aside export:** a planted paged save missing its middle chunk downloaded as
  `…-partial.json` with 1,501 of 2,501 actions and `actionsMissing [[1000,2000]]`, the row
  reading "Exported without stored actions 1000–1999 (of 2500, counted from 0): they are
  missing from IndexedDB."; with the chunk present, the whole list and no note. Not run: a
  window with no IndexedDB.
- **Research header:** the usual line until Blueprint Archive completed, then "Blueprint
  Archive will preserve research between runs this timeline."
- **Retire list:** "Earth Tech progress" at Act 2's start, "Cortex points and talents" too
  once the Cortex is open.
- **"Dream +50%, at twice the Helium-3"** fits its cell's width, but the grid's two-line
  clamp shows "Dream +50%, …"; the whole name is its hover.

## Diff review

Five lenses over `git diff ae368867ca`, each finding checked by a second reader: 7 found, 6
fixed, 1 rejected. Fixed: `--lean` printed its skipped reads as zeros in the text report (now
`--json` only, the record marked `lean`); two stale doc comments (`research_keepers`' order,
`CommandView.description`); docs/rulings/game.md's Research header line and two index rows
(ui, sim-players) that missed a ruling. Rejected: a ruling line for parts 7 and 8 (review
fixes, recorded in docs/ui/menu.md).

## Text written outside the placeholder table

The report's table lists the placeholders Matt edits (part 14 and the two of part 15). The
other player text this item wrote, all in `content/panels.json` unless named:

- Parts 1-3, 425's lines: `space.intel`, `programs.fund_help`, `programs.until_done_help`,
  `programs.focus_help`, `programs.break_help`, `programs.load_inline_help`, and Ice
  Extractor Tuning's description (`content/research.json`).
- Part 6: "Hands off: N days" (`web/src/ui/Story.tsx`).
- Parts 7, 8: the reload notice (`web/src/saves.ts`) and the two export notes
  (`web/src/save.ts` `asideFile`).
- Part 15, Matt's wording: the Logistics talent ("Every storage cap but Energy's +25%"),
  Blueprint Archive ("research you bought earlier this timeline"), the Retire list's
  "Cortex points and talents" and "Earth Tech progress", and "Opens project" / "Opens
  research" on research cards.

## Left open

- Scene titles "First Fall" and "Earth Falls Again" keep the word (story text, Matt's).
- Three other research rows say "once they reach" a plain Earth Tech row, which is true there.
- The `cortex` debug scenario's land (322) is a number, not text: still in docs/qa-deferred.md.
- 428's two calls Matt did not rule on: `qthe_vault`'s reward line and the `dyson_complete` flag.
