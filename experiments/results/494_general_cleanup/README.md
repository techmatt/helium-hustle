# 494: general cleanup

The whole repo read end to end by eight readers, one an area, then acted on. Rules revision 203
(one fix changes what a saved program may hold: [rules-history.md](../../../docs/rules-history.md)).

## Findings

| Area | Findings | Edits |
|---|---|---|
| Engine (`hh-core`, programs aside) | 25 | 30 |
| Programs | 13 | 40 |
| The view and Rust helpers | 8 | 23 |
| Sim players | 14 | 43 |
| Simulator and its reads | 9 | 23 |
| Page (`web/src`) | 7 | 11 |
| Browser scripts and their docs | 17 | 40 |
| Docs | 11 | 13 |

Two are counted twice (found by two readers). 25 larger ones came beside them.

## Plain bugs fixed

| Where | What was wrong |
|---|---|
| `modules/programs/variables.rs` (`fitted`) | A program with a red line longer than 200 characters lost that line's end when loaded (revision 203) |
| `program_text.rs` | A mistake in a line typed in capitals (`SET MASS DRIVER lead`) was blamed on its verb |
| `content/check.rs` | The check of the ids the engine names left out `mass_driver` |
| Stats page | The research discount said "earlier run"; it counts only this timeline's |
| `hh-sim timelines` | Timeline 1's `runs_land` counted Act 1's run too |
| `hh-sim trace --refusals` | Merged runs with the same number in different timelines |
| `hh-sim trace --lines` | Numbered programs and lines from 0, `--at` from 1; both from 1 now |
| `planner/under/chains.rs` | The expert was never offered Rich Fuel Mix, the one research that scales a whole building |
| `web/scripts/testids.mjs` | Its prefix check could never fail |
| `web/scripts/qa.mjs` | Reported a fault on the speculators' card that wasn't one |
| `web/scripts/e2e.mjs` | The act-band check passed with no act shown |
| `act2_timeline4` checkpoint | Main's was stale: its run dates were from before 493's last fixes |

## Files split (moves only)

| From | To |
|---|---|
| `modules/programs.rs` | `programs/edit.rs`, `programs/checks.rs` |
| `modules/cortex.rs` | `cortex/setups.rs`, `cortex/plan.rs` |
| `program_text.rs` | `program_text/write.rs`, `program_text/names.rs` |
| `content.rs` | `content/events.rs`, `content/projects.rs` |
| `content/check.rs` | the same file, one function a kind |
| `agents/generalist/view.rs` | `generalist/ships.rs`, `generalist/boredom.rs` |
| `web/src/ui/adversaries.tsx` | `SpeculatorsCard.tsx` |
| `web/QA.md` | `web/QA-HUNTS.md` |

## Removed

- Five generalist knobs whose reads were level: `build_line`, `ifs`, `overclock`, `scope_first`,
  `fringe_alone`. The players' pins didn't move.
- The author's build-out rule and `refine()`'s maker checks, which no player reached:
  `axes --reference` on 2 seeds reads the same before and after.
- `AtlasView.forecasting`, a field of the page's view nothing read.

## Sim player change, read apart

The expert's new offer (Rich Fuel Mix): 3 careers of 2 timelines (seeds 1-3), main's build against
this one. The careers are the same; only the corrected `runs_land` differs. Seed 1's career opens
the Fuel Cell Array in both timelines, so the research was on offer there and not taken.

## New tools

- `web/scripts/panels.mjs`: each open panel's text and hover cards, to files.
- `web/scripts/names.mjs`: unused and undefined names in `web/scripts` (part of `npm run unit`).
- qa's play-log check uses the test lanes' `hh-sim` where there is no release build.
- The "career does not fit" failure prints its seed search command.
