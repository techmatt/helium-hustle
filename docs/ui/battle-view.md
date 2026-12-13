# Space battle: the view

How the battle and the arrival are drawn (`web/src/ui/BattleView.tsx`, `battleDraw.ts`,
`ArrivalBattle.tsx` by `flock/`). Split from [battle.md](battle.md) in 345: the model, the
types, the counters and how the rules fight the arrival stay there.

## The view

- **Build-up** (the panel opens on it; the game runs on behind). The fleet grows in place
  round Earth as the date runs from the opening year to the arrival (about 2200, [storyline.md](../storyline.md)), a year or five
  a second; ships join with a flash. Readouts: the date,
  the countdown, the fleet by type with what each does, the next ship. At the
  arrival "They are here", and battle is joined.
- **Mock controls** (`BattleView.tsx`): presets, industry, combat strength, the opening
  year, the seed, the unlocked types, the build-up's speed, and **Join battle**, which
  expands the panel to the takeover and freezes the game.
- **Battle** (the mock's): one frame held from start to end, the field to just past the
  leash, a wave entering from beyond its edge (213), ships bigger than the build-up's; each
  type its own silhouette and color, the enemy's in reds; each ability its effect. A damaged
  ship shows a hull bar; the dead burst. **The look (319):** every moving unit leaves a
  glowing engine trail (its own color; the swarm's red) with a glow at its engines, and turns
  smoothly toward its heading; a hit flashes the hull; shots, trails and bursts draw
  additively, so crossing fire brightens; a death is a white flash, a fireball, a shockwave
  ring and debris flying on, and a big ship's or the Resonator's shakes the frame; each enemy
  warps in with a red ring (the Resonator's amber); nebulae behind the stars.
  Pointing at a ship draws its reach circles.
  Readouts: wave N of M, the share destroyed, the next wave's countdown, our ships
  left by type, the enemy on the field, damage and repair a second. The Moon orbits as
  scenery. A fall turns Earth red with the swarm on it; a win scatters the swarm. The end
  panel gives the result's fingerprint (hh-sim's for the same inputs).
- **The arrival's picture (336's prototype, 338; `flock/`, display only):** Picket, Cutter,
  Hornet and Ranger fly as wings of 8 craft, a Drone as a loose cloud of 8, a Lancer as a
  pack of 3; Dreadnought, Carrier, Ark, Tender, the scouts and the Resonator as one ship
  (`world.ts` `P`, fixed: no quality setting). Craft follow hull, so losses show.
  Earth's trails, shots and rings azure, the swarm's orange-red; wings hold a V and peel off
  for strafing runs, half a wing at most; a wing still closing weaves and sends craft ahead
  on runs, a big ship in a fight wheels slowly (no flock idles); the Carrier launches craft that join nearby wings,
  the Tender's repair is a beam, the Resonator releases drones. **A follow camera** (Matt, Dec
  12; 339) frames Earth and every craft, eased (`World.draw`); craft keep their screen size
  (no 1.25×). Scout fights: [space.md](space.md). A wave plays at one speed (`WATCH_SPEED`, a sim second a second) whatever the game's, **Skip**
  ends it; a story page that day shows over it and the wave waits.
- **A ship's size on screen** (for art, 214): its `LOOK` size (`battleData.ts`) times the
  scale, min(width, height) / 2 / zoom (`battleDraw.ts`), never under its `minSize` (times the
  battle's floor); so a small ship's painted detail is mostly lost at rest zoom.

## The Space screen

Where the arrival is fought (250) and the swarm watched before it: [space.md](space.md).

## The battle summary

Shown after each arrival wave (273, 278): [battle-summary.md](battle-summary.md).
