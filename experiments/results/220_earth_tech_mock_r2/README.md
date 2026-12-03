# 220: Earth Tech mock, round 2 (Matt's rulings of 2026-12-03)

The Earth Tech view (still UI only, on placeholder data behind cheats) reworked to the new
rulings and drawn in the Cortex mock's visual language. Spec:
[docs/ui/earth-tech.md](../../../docs/ui/earth-tech.md); ruling line:
[docs/rulings/ui-views.md](../../../docs/rulings/ui-views.md).

## Code

| File | What |
|---|---|
| `web/src/ui/earthTechData.ts` | the types (branches: `parts`, `picked`; `gaveYear`; ranks, active sources), the income rule once (`income`, `focusShare`), branch helpers (`isWaiting`, `heldBy`, `waitingBranches`), the labeled placeholder |
| `web/src/ui/EarthTechView.tsx` | three tiles, emblem checkboxes, Cortex sockets and "Pick one" sockets, hover cards, time-to-go, the folded breakdown |
| `web/src/ui/viewsMock.ts` | `picks` (reset per state; the later timeline's own), `maxIdeology`, `pickBranch`, `earthTechWaiting` |
| `web/src/ui/Left.tsx` | the Earth Tech tile's green dot (`dot-ready`) while a branch waits |
| `web/src/ui/timelineData.ts` | the Timeline mock's Earth Tech lane takes the four categories (Fringe at 0) and new node names |
| `web/src/style.css` | `--et-<category>` from the Cortex's sector colors; the `et-` block with `--et-*` tokens copied from the Cortex's `--cx-*`, light and dark |

## Check and shots

`check.mjs` (run from `web/` against `vite preview`; see its header): 29 checks, all ok on the
final build, covering every done-when row (four categories; emblems lit and unlit by the
checked state; the three tiles; Industry's unpicked 1,300 socket with the nav's green dot; the
breakdown folded, then open). Also: a pick clears the dot and moves the next node on, the
later timeline arrives with its pick and Space's branch waiting, mid-retirement keeps the
ending timeline's pick (picks are kept per placeholder timeline), Focus 60% at 20/20/20, and
nothing checked shows the hint.

Shots in `shots/` (1920 x 1080 light unless named `_1280_dark`), also in the screenshots
folder as `220_*.png`:

| Shot | State |
|---|---|
| `earth_tech_first` | first timeline: all ??, Industry's 1,300 waiting, green dot |
| `earth_tech_hover_held`, `_unknown`, `_reached`, `_branch` | hover cards: a node a branch holds, an unseen node, a reached one (what it gave and when), the waiting branch |
| `earth_tech_breakdown` | the income breakdown open |
| `earth_tech_picked` | after picking Regolith Glass: dot gone, the next node counts down |
| `earth_tech_later` | later timeline: names seen before, Space's 1,200 waiting |
| `earth_tech_nothing_checked` | every emblem unlit: the hint, Active over all open |
| `earth_tech_first_1280_dark`, `earth_tech_branch_1280_dark` | 1280 x 800, dark |

179's `check.mjs` drove the old view's DOM (`et-feed`, `et-next`, the row checkboxes) and no
longer passes against this one; it stays as 179's record.
