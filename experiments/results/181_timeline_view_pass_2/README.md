# 181: Timeline view, pass 2 (placeholder data)

Matt's one improvement pass on 179's Timeline mock. Spec: [docs/ui/timeline.md](../../../docs/ui/timeline.md);
ruling: [docs/rulings/ui-views.md](../../../docs/rulings/ui-views.md).

## What changed

| Area | Change | Code |
|---|---|---|
| Milestones | three lanes (Earth Tech unlocks, Research, Projects); quest and act pins gone; a "+N" cluster per lane | `TimelineView.tsx`, `timelineData.ts` (`PIN_LANES`), `kindIcons.tsx` |
| Resources lane | under Earth Tech; selector: credits earned, Helium-3 shipped (cumulative), energy capacity (step, 0 in a gap); hover shows a year's three values | `resourcesAt` in `timelineData.ts` |
| Retirement | Retire (the view's button, or Mid-retirement in any MOCK strip, Options' included) opens the Timeline; the gap grows over 1.5 s with the year ticking; header "back online 2139"; finished run's summary pinned with Continue (restores the state, closes the view) | `viewsMock.ts` (`setViewOpener`, `continueAfterRetirement`), `App.tsx` |
| Runs table | one row per run in this timeline; a click lights the run down every lane and pins it | `RunsTable` |
| Takeover head | `noStrip` on both mock takeovers: title, MOCK, Pause, Close | `Takeover.tsx`, `mockViews.tsx` |

Not built: Timeline comparison (paged, per the prompt).

## Check and shots

`check.mjs` (run from `web/` against `vite preview`, see its header) drives scenario
`late_unlocks` with cheats on: 39 checks, all ok on the final build.

Shots in `shots/` are 1920 x 1080 light unless named `_1280_dark`:

| Shot | State |
|---|---|
| `timeline_lanes` | first timeline: three milestone lanes, the resources lane (credits), the runs table, no stats strip |
| `timeline_resources_hover` | Helium-3 shipped picked, a year hovered: its values in the detail pane |
| `timeline_resources_energy` | energy capacity as a step line, 0 in gaps |
| `timeline_runs_pick` | run 3 clicked in the table: lit on the axis, pinned in the pane |
| `timeline_lane_cluster` | a "+N" in the Earth Tech unlocks lane expanded |
| `earth_tech_no_strip` | the Earth Tech takeover without the strip |
| `timeline_retiring_mid` | mid-retirement: the gap growing, "retiring: back online 2139" |
| `timeline_retired_continue` | done: "back online 2139", run 4's summary pinned, Continue |
| `timeline_retire_from_options` | Mid-retirement clicked in Options from the later timeline: the Timeline opened and played it out (Continue brings the later timeline back) |
| `timeline_1280_dark` | the smallest supported width, dark |
