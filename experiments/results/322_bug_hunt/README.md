# 322: bug hunt (recent changes since 292)

Scope: recent changes since 292's hunt (`d185f18`, Dec 8) to `8f5b88d`: 293-321, the
planner's named surface first (319's battle overhaul, 311's `while` loops, ATLAS 306-307 and
314, 310's speculators and Act 2 economy, 300's energy costs, 317's sim players) and 321's
achievements, which landed as the hunt started. Findings and what became of each:
[docs/qa-findings.md](../../../docs/qa-findings.md), rows 245-262, and
[docs/qa-deferred.md](../../../docs/qa-deferred.md), the rows marked 322 (the deferred table
moved there: qa-findings.md had passed the docs cap).

## Rounds (Dec 10)

| Round | Lens, area | Time | User-facing bugs | Wording, polish, docs |
|---|---|---|---|---|
| 1 | Code read of 299-321's diffs, 8 areas (35 agents, each finding checked by a skeptic: 22 of 27 held); the qa sweep's baseline pass | 9:52-10:20am | 15: battle strength text, frozen trails, `while` gutter and ↻ after an edit, `else` with tab indents, ATLAS's empty actions, fracking days and copies, Attention vs strength, "Active" badge, by-day windows a day late, 2.50× vs 2.5, Full Roster in a super timeline, a help card over a breakdown, `handsfree --timelines 0` | 7: "Skipped by its if", four stale docs lines, a dropped `--trace` line, capped surplus to projects (deferred) |
| 2 | `hunt.mjs` (1280 light) and the baseline qa pass's 446 captures looked at as a player (6 readers, skeptic-checked: 28 of 55 held); qa's own findings triaged in a browser | 9:55-10:35am | 13: fracked copies shown running, an endless wave's regroup read as "Fighting", waves to come after a loss, boredom shown three ways, Stats' "Nothing moved it", run length a day short, Projects' 1.2 s first open (a fallback glyph), "cap tomorrow" under a forced summary, alert level rounded beside its product, '0/−39', "row above" in Act 1, the fall dated the day before (deferred), locked owned buildings (deferred) | 15: doubled locked note, "Placeholder price.", "2 Solar Panel", Vault's raw refusal, cut notes and layout at 1280, badge hovers, three qa false findings |
| 3 | Code read on what rounds 1-2 pointed at: one value shown two ways, day counts, state that outlives a run (4 readers, skeptic-checked: 12 of 21 held) | 10:22-10:45am | 10: the Timeline view's "Yes, retire" carried into the next run, the Cortex flash after its retirement, "fired k/10" across runs, progress and readouts rounding up to a threshold, Earth Tech's "0 points to go", the status bar's energy, the battle summary's formats, "(now 0%)", "0 years until arrival", ATLAS's first-day Attention (deferred) | 0 |
| 4 | The qa sweep, 3 passes with the new `HH_NEW` phase, and `hunt.mjs` at 1920 dark, on the fixed build | 10:43-11:12am | 0 (frame gaps only: Blocks mode's switch ~550 ms, a scene's first slide, the battle's open; deferred) | 0 new |
| 5 | Content read of 299-321's player text against the rules (5 readers, skeptic-checked: 23 of 29 held) | 10:44-11:15am | 0 | 23: 16 fixed (help lines, "surge"/"burst", singulars, lock reasons, refusals), 7 deferred as Matt's text (achievement and story lines) |

Stopped on yield after rounds 4 and 5, both thin.

## What held up

- The `while` interpreter itself: every nesting, empty body (a wait), exit and round trip
  between Text and Blocks read as programs.md says; only its display lagged.
- 319's battle: no wrong outcome; the odds formula matches arrival.md (its *Measured* line
  was misread, now restated). Frame times stay at 16.7 ms through a resize and a reload.
- ATLAS's notice, countdown, appeasement and calm match atlas.md; only empty actions and
  the card's figures were off.
- 310's economy text and prices matched the configs, but for two stale docs numbers.

## Scripts

`hunt.mjs` against a `vite preview` (`HH_URL`), run from `web/`, `HH_WIDTH`, `HH_THEME`,
`HH_ONLY` (steps A-E, ~4 min); output in `out/322_bug_hunt/hunt-<width>-<theme>/`. The
lasting checks are qa's `HH_NEW` phase ([web/QA.md](../../../web/QA.md)).
