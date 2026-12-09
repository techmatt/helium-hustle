# 304: Act 2's pictures wired in

Matt's picks from pickers `act2_pictures_r1` (301) and `act2_pictures_r2` (303, Earth's Armada
redrawn; it replaces r1's `launch`), shipped into the game.

- `picks.json`: row to key; `"act2_pictures_r2:wake"` reads that round's draw.
- `process.py`: from the originals in `art/<round>/raw/<row>-<key>.png` (1536x1024), each quest
  picture scaled to 768x512 (080's recipe) as `web/src/assets/quests/<key>.webp`, its quest's
  row in `content/events.json` given `"picture": "<key>"`; each slide the 16:9 center crop at
  1920x1080 (215's) as `web/src/assets/scenes/<row>.webp`, its slide in `content/scenes.json`
  pointed at it. Checks every source, row and stem before writing.
- `check.mjs`: the browser check against `vite preview` (54 checks, all passed 2026-12-08).

| Quest | Picture | From |
|---|---|---|
| The Lunar Frontier | `sent` | r1 |
| Artificial Cognition | `study` | r1 |
| Feed the Yards | `unload` | r1 |
| Earth's Armada | `wake` | r2 |
| First Encounter | `clash` | r1 |
| Silence the Resonator | `listening` | r1 |
| 2.c Know Thyself | `cortex` | r1 |
| 2.d A Ship of Your Own | `gantry` | r1 |

Slides: `a1_retire` gets its own painting (candidate 1; it reused `a1_2`), `a2_end2`'s is
replaced (candidate 2, Dr. Quinn loading the wreck's data), `a2_wake` keeps `a1_3` (picked as
`current`).

`wake` is also the name of the slide `a2_wake`, but quest pictures and scene panels are
separate asset folders and maps (`web/src/ui/art.tsx`), so the two never meet.

The check plays from 2.1's checkpoint with Complete quest: each main quest's picture at the
right panel's foot and as Story's active thumbnail while active, then as its finished beat's
thumbnail; every story popup on the way shows its quest's picture; the side quests' intro
popups (clicked in the right column) show theirs, and their Story thumbnails (45x30, shown once
done; the save patched to mark them done) load; the Act 2 and Act 3 bands replay `a1_retire`,
`a2_wake` (`a1_3`) and `a2_end2`. The side quests' completion popups weren't reached (no cheat
completes a side quest); they show the same `picture` through the same `QuestPicture`.
