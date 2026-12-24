# 479: general cleanup

A whole-repo audit (eight readers by area, each area's findings then tried by a second reader),
then every clear fix. No rule changed: `RULES_REVISION`, the golden fingerprint and every pinned
game are unmoved. The debug checkpoints are rebuilt because sim player sources changed; they
hold the same games (`python scripts/checkpoint_diff.py`).

## Bugs fixed

| What was wrong | Now | Where |
|---|---|---|
| The Side Quests fold could read "2,000 / 2,000" for a goal at 1,999.6 | It reads "1,999.6 / 2,000" | `web/src/ui/Right.tsx` |
| Naming a missing program tab told the player to type `program A`, which doesn't read | The error names forms that do | `hh-core/src/program_text.rs` |
| The play record counted a project that completes on a run's last day for the next run | Counted for the run that ended; a test covers it | `hh-sim/src/playrecord.rs` |
| A quest's progress on ATLAS's presence read the speculators' count (no row asks it today) | It reads ATLAS's | `modules/events.rs` `progress` |
| qa's summary called Earth's Armada 2.3 | 2.4 | `web/scripts/qa.mjs` |

qa also had checks that passed while comparing nothing (ATLAS's action, "0 waves"). They now
fail when they read nothing, and ATLAS's reads `data-` attributes, not the card's wording.

## Removed: names no content uses

- Conditions `resource_cumulative`, `project_completed_any`, `event_not_fired`, `days_survived`,
  `credits_earned`, `timelines_ended`; the requirement `quest`; the visibilities
  `boredom_above`, `building_count`, `panel_open`; a quest's `on_start`; the hands-free
  `Case::Never`.
- Kept: `quiet_days` (Signal Detected, [docs/arc.md](../../../docs/arc.md)), `all_of` and its
  sub-objectives (Matt's call), a project's `min_days` (Matt's ruling allows it).
- Of the old ATLAS: the generalist's `appease=-1`, and the last lines that named his grid drain
  or his Attention decaying.
- The planner model's parameters nothing passes, the scored builder the author kept for one
  yes/no, and 33 page exports used only in their own file.

## New tools

| Script | What it answers |
|---|---|
| `scripts/unused_web.py` | Which view fields and CSS classes no page code uses |
| `scripts/checkpoint_diff.py` | Whether rebuilt checkpoints hold the same games |
| `scripts/effect_audit.py`, `kind-unused` | Now also a condition, trigger, requirement or visibility kind no row uses |

## One home each

| What | Home |
|---|---|
| "A page holds the clock" (six copies) | `web/src/store.ts` `held` |
| Day counts, multipliers and share percents as text | `web/src/format.ts` |
| The "up to" box (three copies) | `ProgramLogic.tsx` `UpTo` |
| Fitting a canvas to its box | `battleDraw.ts` `fitCanvas` |
| `hh-sim`'s whole-number options (ten copies) | `hh-sim/src/lib.rs` `number` |

The rest is stale comments and doc lines, corrected in place.
