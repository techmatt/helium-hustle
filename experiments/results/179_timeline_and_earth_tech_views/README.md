# 179: Timeline and Earth Tech views (UI on placeholder data)

Both views are built as finished UI behind cheats, fed by placeholder data through one typed
source each. Specs: [docs/ui/timeline.md](../../../docs/ui/timeline.md),
[docs/ui/earth-tech.md](../../../docs/ui/earth-tech.md). Ruling:
[docs/rulings/ui-views.md](../../../docs/rulings/ui-views.md).

## Code

| File | What |
|---|---|
| `web/src/ui/timelineData.ts` | `TimelineData`, `TimelineSource`, pure helpers (scale, header, clustering), the placeholder |
| `web/src/ui/earthTechData.ts` | `EarthTechData`, `EarthTechSource`, pure helpers (rate split, ETA, labels), the placeholder |
| `web/src/ui/viewsMock.ts` | placeholder state (scenario, toggles, checked, fired) and today's two sources |
| `web/src/ui/TimelineView.tsx`, `EarthTechView.tsx` | the views; they read only their source |
| `web/src/ui/MockBar.tsx`, `mockViews.tsx`, `kindIcons.tsx` | the MOCK state strip, tiles and takeovers, kind icons |

Wiring in a real system means writing a source whose `read()` builds the same type from the
engine's view, then passing it in `mockViews.tsx`.

## Check and shots

`check.mjs` (run from `web/` against `vite preview`, see its header) drives scenario
`late_unlocks` with cheats on: 33 checks, all ok on the final build. Among them: the spec's
header line verbatim, the ghost gap present only while Retire is hovered, the previewed
header, cluster expansion, the live gap growing, both tiles hidden in Act 1, and no sideways
scroll at 1280.

Shots in `shots/` are at 1920 x 1080 light unless named `_1280_dark`:

| Shot | State |
|---|---|
| `timeline_first` | first timeline: Act 1 band, extrapolated arrival, header |
| `timeline_retire_hover` | Retire hovered: ghost gap, "back online" marker, previewed header and detail |
| `timeline_cluster` | a "+N" cluster expanded, one pin previewed in the detail pane |
| `timeline_gap_pinned`, `timeline_run_hover`, `timeline_tech_hover` | detail pane: gap (pinned), run, Earth Tech year |
| `timeline_later` | later timeline: no Act 1 band, observed arrival |
| `timeline_three` | Act 4's rows (debug toggle): current highlighted, vault deposits |
| `timeline_retiring` | mid-retirement: the live gap, header "retiring: back online" |
| `earth_tech_first` | first timeline: every unreached node ?? |
| `earth_tech_hover_next`, `earth_tech_hover_unknown` | node hover tips |
| `earth_tech_later` | later timeline: names seen in timeline 1, muted |
| `earth_tech_nothing_checked` | nothing checked: the spread hint |
| `earth_tech_unlock_popup` | an unlock fired: feed line and blueprint popup |
| `act1_hidden` | Act 1: both tiles gone |
| `timeline_first_1280_dark`, `earth_tech_later_1280_dark` | the smallest supported width, dark |
