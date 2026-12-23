# 450: general cleanup

A whole-repo audit (eight readers by area, each area's findings then tried by a second reader:
104 findings), then every clear fix. No rule changed: `RULES_REVISION`, the golden fingerprint
and every pinned game are unmoved. The debug checkpoints are rebuilt because comments in the
sim players' sources changed.

## Bugs fixed

| What was wrong | Now | Where |
|---|---|---|
| A running autopilot put up "The autopilot is playing: Stop it first." at every save, once five minutes had passed since the last autosave | The check has no side effect | `web/src/store.ts` `save` |
| A save of this rules revision but another config got no "older version" mark, so its Load failed only on the click | Checked like one from another revision; a unit check covers it | `web/src/saves.ts` `checkOlder` |
| `hh-sim vs-human` accepted a log that used the debug timeline's warships or jump to the arrival | One list of accelerators, which the engine, the play log and `vs-human` share | `hh-core/src/cheat.rs` `accelerates` |
| Cargo the Mass Driver gives back (a new good picked, or it sold) was missing from the day's breakdown | It shows as the Mass Driver's; display only | `modules/shipments.rs` |
| A project locked on a flag said "Needs" and the raw flag id | It names what sets the flag | `view/projects.rs` |
| `hh-sim odds --waves` read any typo as `own` | A usage error | `hh-sim/src/odds.rs` |

## Removed

- `cortex::adopt_legacy` and `Loadout.cortex` (449's note). Only data written before 360 needs
  them, and the page rewrote the browser's library at its first load since. A save that old in a
  browser not opened since is set aside, never deleted (*Breaking changes*,
  docs/rulings/engine.md).
- View fields no client reads: `target_all`, the `optional` amount, `active_spent`, `free_now`,
  `passive_per_day`, `passive_tracks`, `act_name`, `strictly_above`, a wave achievement's
  `placeholder`, ATLAS's `tally` (`hh-sim trace` reads the state's own).
- In the page: nine Cortex glyphs, `togglePause`, `waitingUpgrades`, `retireYears`, four
  component props nobody passes, two "have N" branches that never drew.
- `act1.webp` and `act2.webp` (127 KB). 176 kept them as fallbacks; Acts 1 to 3 always show
  their scene's card, so neither can appear. Acts 4 and 5 still use theirs.
- `audit.mjs`'s check for a color swatch alone on its line: no element has had its class for a
  long time. The headers no longer promise it.

## One home each

| What | Home |
|---|---|
| The test lanes' `hh-sim` build and Cargo's target folder (three scripts) | `scripts/simbuild.py` |
| "A, B and C" (three copies) | `web/src/format.ts` `andList` |
| A stale checkpoint's label (two copies) | `web/src/store.ts` `staleText` |
| The sum of positive ideology ranks (four copies) | `ideology::positive_ranks` |
| "Humanist rank 2" as a math factor (four copies) | `view/stock.rs` `rank_factor` |
| Program-test helpers `put_ok`, `at`, `at_step`, `build`, `when`, `until` (six files) | `hh-core/src/tests/support.rs` |
| A cost map priced in credits (four copies) | `agents::generalist::priced` |
| Knobs added to a player's spec (four copies) | `agents::add_knobs` |

## Tests that now check what they say

- The Lunar Land Grant's bigger starting land was described and never checked: it is asserted.
- Two bounds allowed 1% for a Placeholder row that is gone; both are exact now, and hold.
- Two tests guarded or widened an assert so it could pass without checking anything.

## A tool

`talents=` is a knob of the generalist (449 needed a temporary table row for each arm):

    hh-sim timelines ... --knobs "talents=logic-root+logistics-head+rhetoric-income"

`<id>#1` takes a split's part 1. An order whose entry nothing before it opens is refused, naming
the entry.

## Docs

About forty lines that no longer matched the code: a new run's order in `career.md`, saves from
another revision (four pages), what a timeline's end keeps, how to reach an arrival, which
players fund the rank-5 projects. New lines cache what 449 had to work out: what a timeline
spends in talent points (`docs/scaffold-cortex.md`), what a farm pays at each commit switch
(`docs/farming.md`), which check holds the Cortex's layout to its content
(`docs/rules/cortex.md`).

## Left for a decision

In the item's report: Boomtown counting granted copies twice, `RunStats.atlas_paid`, the unused
`Case::Never`, Ctrl+Z in the Menu's shortcuts, the old ship cost fit's anchor, and whether
`references/feedback/` stays in git.
