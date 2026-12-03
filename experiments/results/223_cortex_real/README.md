# 223: the Cortex made real

Phase 2's F (Matt, 2026-12-03): the Cortex mock becomes the real tree, its shape kept and every
talent a placeholder. Rules: [docs/rules/cortex.md](../../../docs/rules/cortex.md); rulings and
this item's defaults: [docs/rulings/cortex.md](../../../docs/rulings/cortex.md). Rules 66 → 67.

## What was built

- **Engine** (`crates/hh-core/src/modules/cortex.rs`): Insight (a resource), Introspect (a
  command, so a program line), points a·rⁿ of Insight held, the tree from
  `content/cortex.json` (5 sectors, 50 nodes, 6 Theorems), effects from
  `content/cortex_effects.json` (every row `"placeholder": true`), setups in library loadouts
  (`save_cortex`, `load_cortex`), retirement keeps / fall wipes, the third timeline record.
- **Web**: `web/src/ui/Cortex.tsx` (the mock, `git mv`'d, wired to `View.cortex`; geometry in
  `cortexLayout.ts`, a unit check holds its ids to content's), Insight's meter in Resources,
  the Insight record in the Timeline view's strip.
- **Sim**: three rows in the generalist's table (fund Introspection, Introspect on about a quarter
  of the earning steps, a talent path); `hh-sim timelines` prints a `cortex:` line per timeline.
- **Debug**: scenario `cortex` (Act 2, Introspection done, 1,500 Insight).

## Sim read: two timelines

Fresh seeds 3711-3718 (`hh-sim timelines --timelines 2`, the generalist skilled, release):
[fresh_read_3711-3718.txt](fresh_read_3711-3718.txt). Every seed passes every clause of the
done-when:

| | Timeline 1 | Timeline 2 |
|---|---|---|
| Insight at the fall (from Introspect) | 1,865-2,069 | 3,079-3,095 |
| Most points spent | 24 | 27 |
| Retirements with a setup that kept it and the Insight | 11-13 of 11-13 | 16 of 16 |
| After the fall | setup wiped; next timeline starts with 93-103 Insight, 5% of it exactly | wiped; 154-155 due next (5% of the new best) |
| Credits earned | 62,434-71,254 | 29,285-29,531 |

Timeline 2 makes more Insight than timeline 1 (17 runs against 14, from day 0 rather than the
reveal, and it starts with the carry; not traced further). A sim career of two timelines takes ~1.6 s here
(timed under load).

Dev seeds 5 and 6 ([tl2_dev.txt](tl2_dev.txt)): timeline 1 ends with 2,069 Insight, 24 points
spent, 13 retirements with a setup all kept it and the Insight; the fall wipes the setup and
timeline 2 starts with 103.45 Insight (5% of 2,069). Timeline 2 ends with 3,095; timeline 3 would
start with 154.75 (5% of 3,095, the new best).

**Balance note (reported, not chased):** Introspect's steps cost the generalist credits:
timeline 1 earns 62,961 credits against 68,671 before (seed 5, the pre-223 build), timeline 2
29,298 against 39,372. The placeholder talents it buys (Insight yield first) don't make it
up.

## Browser check

[check.mjs](check.mjs) (scenario `cortex`, 25 checks, all ok): Resources' meter, the button, 22
points from 1,500 Insight, buy / partial / full rank / children open, a refused removal with its
reason, a right-click refund, a locked node's tip, a split's part, two end nodes → two Axioms →
a Theorem, the yield in the bar, respec, Esc. Shots in [shots/](shots/) (also
`gdrive-sync/.../screenshots/223_*.png`).

![built](shots/cortex_built_1280_dark.png)
