# 301: Act 2's quest pictures and three scene paintings (picker `act2_pictures_r1`)

Picker: `art/pickers/act2_pictures_r1/manifest.json` (the shared, uncommitted `art/` folder),
11 rows, 47 options (44 new candidates and the 3 scene images in use now), nothing selected.
Nothing is wired: a later item ships Matt's picks.

## Recipe

From the repo root (Node 24, Python with Pillow, Codex CLI on Matt's ChatGPT login):

1. `python experiments/results/301_art_act2_pictures/copy_refs.py`: the reference pictures into
   `quests/refs/` and `scenes/refs/` (two shipped quest pictures as style refs, the Proving
   Grounds' picked card painting, the canonical Telescope and Dr. Quinn, the shipped sprites:
   Earth's warships and the swarm as one sheet each, the Picket, Dreadnought and Resonator alone,
   and the slides `a1_2`, `a1_3`, `a2_end2`, `s2_5`).
2. `node scripts/art/gen.mjs --recipe=experiments/results/301_art_act2_pictures/<quests|scenes> --round=act2_pictures_r1 --pool=4`:
   originals into `art/act2_pictures_r1/raw/<row>-<key>.png` (1536x1024). Quest style parts are
   adapted from 079's: the preamble widened to the fleet and swarm, its people ban made a part so
   Artificial Cognition can show people, `painterly` and `no_text` reworded to the slide recipes'
   (Moon-or-space light, no anime; no digits or labels), `framing` aimed at Story's 60 px
   thumbnail (080's) rather than 079's guessed 72, and 079's `earth` pair split into `earth_no`
   and `earth_yes`. Scene parts are 274's word for word, Dr. Quinn with
   `scripts/art/README.md`'s age wording and no cane.
3. `python experiments/results/301_art_act2_pictures/build_picker.py`: runs `scripts/art/picker.py`
   for each recipe (quests whole, scenes as the game's 16:9 crop with `current` first) and merges
   them into one manifest. Each quest option carries a strip with the picture at Story's
   thumbnail size, 1x and 2x (60x40; the side quests' 45x30, `style.css` `.side-title`), so the thumbnail read can be judged in the picker.

51 draws, 30-61 s each at 4 at once, none failed, refused or hit a usage limit
(`art/act2_pictures_r1/raw/log.jsonl`).

## Cuts and redraws

| Draw | Why |
|---|---|
| `resonator-strings` | a near copy of `rings` (Resonator centered among drones; its threads didn't show). Replaced by `behind` |
| `a2_wake-4`, first draw (`.try1`) | a near copy of `a2_wake-1` (rack, panel, sunrise); redrawn as the new base from above |
| `a2_end2-1`, first draw (`.try1`) | the three Resonators sat in the top band the 16:9 crop cuts; redrawn lower |
| `armada-launch`, `resonator-listening`, `resonator-strike`, `a2_end2-3`, first draws (`.try1`) | drawn without a ref their subject needs (the fleet sheet, a quest style picture, the swarm sheet, the Resonator; diff review): the waiting ships came out generic, the drones as gray cubes, the far Resonators as violet shards. Redrawn with the refs; the `fleet` ref's text was also corrected (some hulls are tan, some engines amber), so the other fleet draws ran on the older wording |

## Notes for picking

- No digits or readable text in any draw (checked at full size on the likeliest: holograms,
  bunkers, the shipyard).
- Ship looks follow the sprites: warships are Dreadnought, Carrier and Picket shapes; the swarm
  is cyan drones and violet Lancers/Scouts; the Resonator is the cyan dark-glass lattice
  everywhere (the shipped `a2_end1` paints it violet; these follow the sprite).
- `own_ship` paints the player's ship as a Picket: the class is whatever the player builds, and a
  small class reads best as a first hull from the Moon.
- The Telescope follows its canonical look where it is large (`a1_retire-3`, `a2_wake-3`,
  `a2_end2-1`, `resonator-listening`); distant glimpses are a small crater mirror.
- Dr. Quinn (`a2_end2-2`, `-3`) matches the first-fall slide `s2_5` rather than reading as
  unmistakably eighty-five; no cane in either.
- Weak at thumbnail size: `thyself-quiet` (reads as just the base), `frontier-sent` (busy).

## Shippable source files, for the wiring item

Every option's original is `art/act2_pictures_r1/raw/<row>-<key>.png` (1536x1024; the picker
image of the same stem is a JPEG preview, not a source).

| Row | Slot | Sources | Ships as |
|---|---|---|---|
| `frontier` | quest The Lunar Frontier | `frontier-{track,crates,rig,sent}.png` | `web/src/assets/quests/<key>.webp`, 768x512 (080's `process.py`); `"picture"` on the quest row |
| `cognition` | quest Artificial Cognition | `cognition-{network,bedside,study,mirror}.png` | same |
| `yards` | quest Feed the Yards | `yards-{dock,launch,stream,unload}.png` | same |
| `armada` | quest Earth's Armada | `armada-{formation,review,launch,measure}.png` | same |
| `encounter` | quest First Encounter | `encounter-{clash,break,watch,holds}.png` | same |
| `resonator` | quest Silence the Resonator | `resonator-{listening,rings,behind,strike}.png` | same |
| `thyself` | side quest Know Thyself | `thyself-{cortex,inward,mirror,quiet}.png` | same |
| `own_ship` | side quest A Ship of Your Own | `own_ship-{liftoff,gantry,join,rise}.png` | same |
| `a1_retire` | scene `a1_retire` (now reuses `a1_2`) | `a1_retire-{1,2,3,4}.png` | `web/src/assets/scenes/a1_retire.webp`, 1920x1080 16:9 center crop |
| `a2_wake` | scene `a2_wake` (now reuses `a1_3`) | `a2_wake-{1,2,3,4}.png` | `web/src/assets/scenes/a2_wake.webp`, same |
| `a2_end2` | scene `a2_end2` | `a2_end2-{1,2,3,4}.png` | replaces `web/src/assets/scenes/a2_end2.webp`, same |

A quest picture's stem is a word, never a quest number (docs/rulings/story-ui.md): two keys
repeat across rows (`launch` in yards and armada, `mirror` in cognition and thyself), so if
both of a pair are picked the wiring item names one differently (e.g. `salvo`). None clashes with
a shipped `web/src/assets/quests/` stem.
