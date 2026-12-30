# 579: the last placeholder pictures and icons (picker `placeholders_r1`)

Picker: `art/pickers/placeholders_r1/manifest.json` (the shared, uncommitted `art/` folder), 4 rows,
19 options, nothing selected; each row's first option is what the game showed then. 583 shipped Matt's picks
(`slips`, `campus`, `streak`, `outline`), so `icons.mjs` now stops: the colors it swaps have moved.

## Recipe

From the repo root (Node 24, Python with Pillow, Codex CLI on Matt's ChatGPT login, Edge or Chrome):

1. `python experiments/results/579_art_placeholder_pictures_and_icons/make_prompts.py`: writes
   `cards/prompts.json` and copies its reference pictures into `art/placeholders_r1/refs/`. The
   style parts are 274's card recipe, plus parts for a yard in orbit and a building on Earth.
2. `node scripts/art/gen.mjs --recipe=experiments/results/579_art_placeholder_pictures_and_icons/cards --round=placeholders_r1`:
   originals into `art/placeholders_r1/raw/<row>-<key>.png`.
3. `node experiments/results/579_art_placeholder_pictures_and_icons/icons.mjs`: the chip glyphs and
   the ship icon sets, with their picker images. The icons are drawn by the game's own
   `battleDraw.ts`, only the colors swapped, so the shapes are today's; it stops if a color it
   swaps has moved.
4. `python experiments/results/579_art_placeholder_pictures_and_icons/picker.py`: cut-outs, 192 px
   card pictures and the manifest, from `captions.json`.

9 draws, none failed or refused. `drydock-slips` was redrawn: its Earth had purple city lights,
copied from a reference picture, and was cut off flat by the frame. The first draw is kept as
`drydock-slips.try1.png`; never ship it.

## Shippable source files, for the wiring item

| Row | Ships as | Source in `art/placeholders_r1/` |
|---|---|---|
| `drydock` | `web/src/assets/projects/orbital_drydock.webp` | `drydock-cage_192.png`, `drydock-earth_192.png`, `drydock-rings_192.png`, `drydock-slips_192.png` |
| `institute` | `web/src/assets/projects/science_institute_grant.webp` | `institute-campus_192.png`, `institute-hilltop_192.png`, `institute-hall_192.png`, `institute-tower_192.png` |
| `speed_200` | `web/src/assets/research/priority_scheduling.svg` | `glyphs/speed_200-rows.svg`, `glyphs/speed_200-growing.svg`, `glyphs/speed_200-streak.svg`, `glyphs/speed_200-disc.svg` |
| `ship_icons` | colors in `web/src/ui/battleData.ts` and `battleDraw.ts` | `ship_icons.json`: `options.deep`, `options.pale`, `options.outline` |

- **Cards:** save the 192 px PNG as WebP, quality 88, method 6 (275's `wire.py`). Never ship the
  picker's images.
  The institute's picture also shows faintly, at 64 px, on the retirement page (`Retirement.tsx`).
- **Glyph:** copy the SVG as it is.
- **Ship icons:** these are not image files. They are the silhouettes the battle's fleet strip draws
  in code. In `ship_icons.json`, `today` gives each part's color now and `options.<key>` its new one.
  `hull` and `trim` are the ship's `LOOK` row in `battleData.ts`; the other parts (`cross`, `spine`,
  `turrets`, `pods`, `lens`, `deck`, `bays`) are literals in that ship's case in `battleDraw.ts`.
  - AEGIS shares the Dreadnought's case, so its spine and turrets would change with it unless the
    colors are split.
  - The same icon is in the battle readouts' forces table (`BattleView.tsx`), drawn at the same scale
    on a 22x16 tile; the picker shows the strip's 22x22. The silhouettes also stand in on the Space
    screen and in the arrival battle until a ship's painted sprite loads.
  - `LOOK`'s comment ("humanity's in cool and green families", the enemy's in reds and ambers) goes
    stale with any pick.

## Which ship pictures are off color

Two pictures of each class exist. The strip's silhouettes are the off-color ones (a green Tender, a
yellow Hornet, a blue Cutter), and this round recolors them. The painted sprites
(`web/src/assets/space/<ship>.webp`, also the ship project cards' pictures) are white or dark gray
hulls with orange or yellow trim whatever their track; they are left alone.

Hues come from `style.css`'s dark `--et-*` tokens, since the icon's tile is near-black on both themes:
Industry `#f5a524` (Tender, Dreadnought), Aerospace `#8ab4f8` (Hornet, Ranger), Society `#62d98b`
(Cutter, Carrier). Tracks: `configs/battle.json`, `ships`.

## Notes for picking

- Every raw draw was looked at whole at 1254 px, and the vents, hull stripes and panels likeliest to
  resemble lettering in `drydock-cage`, `-earth` and `-rings` enlarged: no text or digits.
- At 96 px, `cage` reads clearest as a yard, and `earth` says "in orbit" best. `slips` is the busiest
  and its hulls get small. `cage` and `rings` show no Earth, and `cage` could pass for a hangar.
- `hilltop` is the closest to pictures already in the game (the Telescope's and the Fringe
  Institute's domes), though its green hill sets it apart. `hall` and `campus` are the least like them.
- At 22 px, `growing` and `streak` differ most from the 50x icon; `rows` and `disc` keep its arrows.
- `deep` keeps light and heavy apart best at 22 px; in `outline` the light ships are dim there.
- Industry's orange is near the swarm's: the Lancer's silhouette is `#ff8a3d` and the Scout's
  `#ffb03d`. The shapes and the two sides' separate cards still tell them apart.
