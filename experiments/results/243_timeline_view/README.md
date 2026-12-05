# 243: the real Timeline view

One Timeline view replaces the Timeline panel and the 220 mock. The engine records what the
view draws (the *chronicle*, docs/rules/timeline.md); the view only lays it out
(`web/src/ui/timelineData.ts`, `TimelineView.tsx`). Spec: docs/ui/timeline.md.

## Screenshots

Taken by [check.mjs](check.mjs) from the 2.1 checkpoint, played on by the live autoplayer at
200x (Skilled player). Retirements come from both the view's Retire button and the
Retirement panel.

| Shot | What it shows |
|---|---|
| [t1_mid_act2.png](shots/t1_mid_act2.png) | Timeline 1, 2158, mid-Act 2: the Act 1 band, 10 retirements, Earth Tech line, +N clusters, run table |
| [t1_cluster.png](shots/t1_cluster.png) | A +N cluster expanded on hover |
| [t1_retire_preview.png](shots/t1_retire_preview.png) | Hovering Retire: a ghost gap on the axis, and the header's back-online year |
| [t1_ideology_hover.png](shots/t1_ideology_hover.png) | Ideology chart (three lines, fading across gaps), hover card |
| [t1_gap_hover.png](shots/t1_gap_hover.png) | A gap's hover card: its years and what held across it |
| [t2_compare.png](shots/t2_compare.png) | Timeline 2, 2134, with Compare on: timeline 1's bar and curve dashed, what passes down, past timelines |
| [t2_compare_hover.png](shots/t2_compare_hover.png) | Compare's hover card: now against the best past timeline |
| [t2_compare_fleet.png](shots/t2_compare_fleet.png) | Fleet strength with Compare on |

Copies: `C:\Code\gdrive-sync\helium-hustle\screenshots\243_*.png`.

## Notes

- A route that skips time with `hhDebug.jump` plays no actions, so every run earns 0 credits
  and the chart is flat. Screenshots that need real figures use the autoplayer instead.
- In timeline 1 the Act 1 runs have no calendar years: the run table says "Act 1", and run 5,
  which crossed the reveal, says "Act 1–2120".
- The checks the script makes (pin counts with Details on and off, the ghost gap, the header,
  the run highlight, Compare's bar and line, no page errors) all passed.
