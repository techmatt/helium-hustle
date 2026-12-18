# Space battle: the view

How the arrival's battle is drawn (`web/src/ui/ArrivalBattle.tsx` by `flock/`, its readouts
and banners `BattleView.tsx`, shapes `battleDraw.ts`). Split from [battle.md](battle.md) in
345: the model, the types, the counters and how the rules fight the arrival stay there.

## The view

The game's only battle view is the arrival's replay: the Space battle mock (208, a build-up
and a battle on placeholder controls from the Cheats menu) is deleted (Matt, 372: wired into
nothing).

- **Readouts and banners** (`BattleView.tsx`, the arrival takeover's side column): wave N
  of M, the share destroyed, the next wave's countdown, our ships left by type with each
  type's icon and what it does, the enemy on the field, damage and repair a second; a wave's
  size as a banner as it enters; the end panel (Earth falls, the wave beaten or the
  Resonator destroyed) with the result's fingerprint (hh-sim's for the same inputs). On the
  Space screen the end panel is its own (`ArrivalBattle.tsx`).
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
  ends it; a story page that day shows over it and the wave waits. **Continue** works from
  the start, in both layouts (Matt via 398; 322's deferred row): pressed while the wave plays
  it skips to the result and goes on at once, landing where a Continue after the replay does
  (the engine already holds the wave's result: the replay is display).
- **`battleDraw.ts`:** the starfield backdrop and each type's silhouette (`drawBackdrop`,
  `drawUnit`; `drawIcon` for the readouts' icons), for the arrival's picture and the Space
  screen. The mock's own field renderer went with it (372).

## The Space screen

Where the arrival is fought (250) and the swarm watched before it: [space.md](space.md).

## The battle summary

Shown after each arrival wave (273, 278): [battle-summary.md](battle-summary.md).
