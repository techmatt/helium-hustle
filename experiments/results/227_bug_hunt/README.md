# 227: bug hunt (recent changes since 204: 205-226)

Focus (planner): the calendar, the fall and the temporal reset (216, 219), the Cortex (223),
Earth Tech and Proving Grounds (224), scouts and intel (225), Earth concern (226; on `main`
at launch, Matt's message #7248). Findings rows 180-191 and seven deferred rows:
[docs/qa-findings.md](../../../docs/qa-findings.md).

## Rounds (2026-12-03, local time)

| Round | Lens / area | Time | User-facing bugs | Wording, polish |
|---|---|---|---|---|
| 1 | Recent changes: a code read of 216-226 (engine and web, two read-only agents, each candidate checked), and qa's new Act 2 phase | 6:40-7:05pm | 7 (gap activity lost; Earth Tech popup over modals; a stale Cortex line; replayed First Contact opening Space; summaries closed by a double-click's second click; ideology cut at 1280; faked weights) and 5 deferred | 3 (Cortex tooltip number, "0.0 years" spans, contrast) |
| 2 | Odd input on the fall (`odd_act2.mjs`) and long runs (`drive_act2.mjs`: the live autoplayer at 10x and 200x from 2120 into timeline 2), the baseline and Act 2 sweeps | 6:55-7:45pm | 1 (deferred: a forced retirement under five years before the arrival skips its run summary) | the checker: qa's ending broken since 216, e2e's two false fails, the cheats toolbar at 1280 |
| 3 | Content sweep of Act 2's text (quests, scenes, Earth Tech, Cortex keys against the engine) and the verification sweep | 7:45-8:10pm | 0 | 1 (funnel rate lag, folded into a deferred row) (thin) |
| 4 | Paths not yet driven (`paths.mjs`): the Cortex by mouse, Enter, right click, Respec, reopen, retirement; Story's Scenes replay | 7:55-8:15pm | 0 | 0 (thin) |

Stopped on yield after rounds 3 and 4.

## Read

- **The fall holds against odd input.** A reload mid-battle and on the timeline summary keeps
  both; Space, digits and Esc change nothing; the clock is held throughout; Continue plays
  timeline 2 from 2100 at 1x.
- **A forced retirement in the last five years** (`odd_act2.mjs` E): the gap stops on the
  arrival's eve and the same tick's day falls, so the screens go arrival, the fall's page,
  the timeline summary, with no run summary; a hand retirement (F) shows its summary, then the
  arrival on Continue.
- **The live autoplayer through Act 2** (200x, 8 minutes): 2120 to the fall and timeline 2,
  heap 5-13 MB, DOM 480-1,600 nodes, save to 330 KB, no console error; 2.2 Experiments as a
  Service took it 2125 to 2160 (four runs).
- **qa before this item:** every pass ended "NEVER REACHED THE ENDING" (the autopilot's
  Everything played its budget, ~8 minutes and 56 timelines in `everything.mjs`, against
  2.11 Silenced, unwinnable since 216) and none drove Act 2. After: each pass plays the
  Act 2 phase and stops the autopilot at Silenced; the last full sweep's five findings were
  fixed after it (`act2_final` re-checks the Act 2 phase).
- **e2e** had failed two checks since 216 and 225; green after.
- The First Contact slides show no picture: `draft` art in `content/scenes.json`, not a bug.

## Scripts

- `odd_act2.mjs`: the fall under odd input, A-F (~3 min).
- `drive_act2.mjs`: the live autoplayer through Act 2 (`HH_DRIVE_SPEED`, `HH_DRIVE_MIN`).
- `everything.mjs`: the debug autopilot's Everything, its progress every 10 s.
- `paths.mjs`: the Cortex's controls and Story's Scenes replay (~1 min).

All: `HH_URL=http://localhost:<port>/ node ../experiments/results/227_bug_hunt/<script>` from
`web/`, against `vite preview`; output in `out/227_bug_hunt/`. Their lasting checks are qa's
Act 2 phase (`HH_ACT2=only` alone; web/TESTING.md).
