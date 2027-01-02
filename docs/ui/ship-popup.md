# A finished ship's popup

What opens as the player's own warship is finished (667). The ruling: [rulings/story-popups.md](../rulings/story-popups.md), *A finished
ship*. The record it reads: [rules/projects-ships.md](../rules/projects-ships.md), *The Ships group*.

- **When.** `story.ts` `tellPages`: a project completion with a `ship` opens a page only when it is the class's first in the timeline (its
  `completion` is 1); a later one counts as told. Its Events line opens the same popup (`projectPages`), with the numbers of the day it joined.
  A ship finished before revision 297 has no record, so its Events line opens the ordinary project popup.
- **What** (`ui/ShipScene.tsx` `ShipDone`, in `StoryModal.tsx`): the scene, the name, the row's `story`, "This is Hornet number 2 of this
  timeline." (a flagship: "You can build one AEGIS in each timeline, and this is it."), the ships in Earth's fleet, and its strength before → after. The
  words are the `ship_done.*` rows of `content/panels.json`. OK and Pause are any popup's.
- **The scene** (`ShipScene`, one canvas across the popup's top, edge to edge; the same dark space in light and dark): the Space screen's backdrop, its
  turning Earth small at the upper right, the top of the Moon below, and the ship, nose a little up, with a flame added at each of its
  painted nozzles (`ENGINES`: where they are in each painting, and blue or gold as it is painted). Ship and Moon drift by slow sines. With reduced
  motion it is one still picture.
- **The pictures** are the Space screen's paintings cut larger, in `web/src/assets/space/large/` (ships 840 px, AEGIS 1040, the Moon as large as it was
  painted), by `experiments/results/667_funding_limits_and_ship_popup/cut_large.py`; the small one stands in until the large one has loaded.
- **Larger** (`flagship`, the engine's: a Ships-group row that doesn't repeat): a popup up to 980 px wide and a taller scene. A flagship of Act 3's needs its
  row, its large painting and its line in `ENGINES`.
