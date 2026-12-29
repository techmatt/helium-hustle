# 553: general cleanup (rules 242, unmoved)

Nine readers audited the repo by area; each finding was checked against the code before anything
was edited. 134 findings (144 raw, 10 raised by two readers), 127 carried out; the other 7 are choices, in the
report. No rules, content or config number moved.

## That play is unchanged

| Check | Result |
|---|---|
| `RULES_REVISION`, golden fingerprint and content hash | main's |
| Debug checkpoints, rebuilt (`scripts/checkpoint_diff.py`) | the same 12 games |
| 20 careers (seeds 11 and 12; six players over 2 timelines, skilled in three ideologies and a rank player over 3), old binary against new | the same but for two fields of the `ship_funding` read, below |
| `handsfree --trace`, seed 1, one timeline | the same text but the wall time |
| Native = wasm, the browser check (e2e), one `qa.mjs` pass (seed 11, 1280 px, light), its pace and long modes | pass; qa's findings are frame gaps and slow clicks of 0.27 to 0.54 s, and the 3.4 s one already known |

## Small bugs fixed

| Where | What went wrong | Now |
|---|---|---|
| `crates/hh-core/src/program_hovers.rs` | `set speed 50x` or `pay atlas` inside `load {...}` braces, still locked, gave no reason | The hover gives it, as on a line of its own (a player can see this one) |
| `crates/hh-sim/src/timelines/ship_funding.rs` | A finished copy of a project whose price grows was counted at its first price | Each copy at its own (`copies_paid`). In the 20 careers, 22 timelines' Drydock credits rise, by 157 of 156,827 at most |
| `crates/hh-core/src/content/check.rs` | A flag needed by an event's condition, or inside `all_now`, passed the load check | Checked |
| `scripts/engine_text.py` | Read only the top level of the view's folder, so the text check would have missed moved sentences | Reads the whole tree |

## Files split (moves only)

| Was (lines) | Now | Taken out |
|---|---|---|
| `crates/hh-core/src/state/program.rs` (1,655) | 1,286 | `state/tab.rs`: a tab and what its lines did |
| `crates/hh-core/src/view.rs` (1,348) | 589 | each panel's structs, beside the function in `view/` that builds them |
| `crates/hh-core/src/view/effects.rs` (1,566) | 1,055 | `effects/{keys,sentences,check}.rs` |
| `crates/hh-core/src/tests/arrival.rs` (751) | 502 | `tests/battle_summary.rs` |
| `crates/hh-sim/src/handsfree.rs` (1,409) | 1,033 | `handsfree/{trace,stop_losing,tests}.rs` |
| `crates/hh-sim/src/agents/generalist/fund.rs` (283) | 220 | ship picks to `ships.rs`, grants' worth to `projects.rs`; its header now gives the order in which things get credits |
| `web/src/store.ts` (2,555) | 2,438 | `events.ts` (unread events), `ifHistory.ts` |
| `web/src/ui/App.tsx` (737) | 409 | `StoryModal.tsx`, `RunSummary.tsx`, `WaveBattle.tsx` |
| `web/src/ui/common.tsx` (803) | 625 | `Breakdown.tsx`, `rates.tsx` |
| `web/scripts/qa.mjs` (2,380) | 2,245 | `qa-long.mjs`: the pace and long-run modes |
| `web/TESTING.md` (14,174 B) | 7,776 B | `web/CHECK-SCRIPTS.md`: writing a one-off page check |
| `docs/rulings.md` (14,302 B) | 9,605 B | `docs/rulings-growth.md`: boredom, the Cortex, Earth Tech |

## What 542 to 551 left behind

- **No reader:** the view's `max_program_lines`, `BuildingView.grants`, `CortexView.spent`, the ship card's `kind` and
  `strength`, the `{rate}` fill of event texts, client type fields nothing read and five battle-drawing knobs fixed at 1.
  All removed. `experiments/results/381_bug_hunt/hunt.mjs` reads `cortex.spent`, and would now log nothing for it.
- **Old saves only:** the fight record's `day` was optional for saves from before 528. It isn't now, so a save
  with a fight that old doesn't load (docs/rulings/engine.md, *Saves*).
- **Text:** eight ship classes and the Ark, ships' roles, pair partners in the battle grid, "about one ship a timeline", the
  584-day half-life, the credits record's ×1.53, the Dreadnought's four resources, a Carrier waiting on Circuit Boards.
- **`Generalist::leading`** is `goods_first`, its one meaning since 551. **`Aim::Rank`** lists what `act2_rank` switches on.
- **`at_ratio`** (`tests/arrival.rs`): the one-color case compared ship points from before and after ship tech, which is
  what a `swarm_scale` change broke. The arrival and battle summary tests now pass at 0.5, 0.85, 1.25 and 2
  times today's scale, `strength_scale` refitted. `tests/battle.rs` and `tests/scouts.rs` weren't in that check.
- **Typed prices:** engine tests that typed a research, ship, launch or project price beside their real subject read the row.
  Building prices, talent prices and Cortex point costs are still typed in a few.

## Added so the next item needn't work it out again

- `scripts/farm_pair.py`: farmed reads paired by seed, a column a timeline, any measure, or a project's
  spending or day (`paid:`, `day:`); `win`: each read's first win. It replaces `scripts/tiers.py`, `scripts/shipcal/bars.py`
  and the tables 537, 538, 545, 550 and 551 each wrote for themselves.
- `scripts/battle_arms.py`: battle configs at other swarm scales, `strength_scale` refitted (545 and 551 each wrote one).
- `hh-sim handsfree --trace-days A-B`: the trace's day-by-day lines on any days of a run (532).
- `web/scripts/cdp.mjs`: `retire`, `endRun`, `readScene`, `noticeText` and `padNumbers` on the driver.
- Test helpers `act_2_lines_open`, `four_data_centers` and `research_cost`; the index at the head of
  `crates/hh-core/src/tests/mod.rs` says which fixtures can retire.
- Doc lines: where a `falls[]` field is listed, what `trace --lines` prints, how to farm an old-players arm, what a new
  event condition touches, what survives a run, and Earth Tech rows by name in place of number.
