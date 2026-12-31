# Space battle: the view

How the arrival's battle is drawn (`web/src/ui/ArrivalBattle.tsx` by `flock/`, its readouts
and banners `BattleView.tsx`, shapes `battleDraw.ts`). Split from [battle.md](battle.md) in
345: the model, the types and how the rules fight the arrival stay there.

## The view

The game's only battle view is the arrival's replay.

- **Readouts and banners** (`BattleView.tsx`, the arrival takeover's side column): wave N
  of M, the share destroyed, the next wave's countdown, Earth's ships left by type with each
  type's icon, its color's mark and what it does, the enemy on the field, damage and repair a second; a wave's
  size as a banner as it enters; the end panel (Earth falls, the wave beaten or the
  Resonator destroyed) with the result's fingerprint (hh-sim's for the same inputs). On the
  Space screen the end panel is its own (`ArrivalBattle.tsx`).
- **The arrival's picture (336's prototype, 338; `flock/`, display only):** light ships and Pickets
  fly as wings of 8 craft, a Shard as a loose cloud of 8, a Lancer as a
  pack of 3; heavy ships, AEGIS, the Monolith, the scouts and the Resonator as one ship
  (`world.ts` `P`, fixed: no quality setting). Craft follow hull, so losses show.
  Earth's trails, shots and rings azure, the swarm's orange-red; wings hold a V and peel off
  for strafing runs, half a wing at most; a wing still closing weaves and sends craft ahead
  on runs, a big ship in a fight wheels slowly (no flock idles); AEGIS's repair is a beam, the Resonator releases Shards. The Monolith has no
  art yet: `drawUnit`'s silhouette stands in (542). **A follow camera** (Matt, Dec
  12; 339) frames Earth and every craft, eased (`World.draw`); craft keep their screen size
  (no 1.25×). Scout fights: [space.md](space.md). **Skip**
  ends the wave; a story page that day shows over it and the wave waits. **Continue** works from
  the start, in both layouts (Matt via 398; 322's deferred row): pressed while the wave plays
  it skips to the result and goes on at once, landing where a Continue after the replay does
  (the engine already holds the wave's result: the replay is display).
- **The speed bar is the battle's (Matt, Dec 30; 612; `store.battleSpeed`, `battleNow`):** while a wave is on
  screen it reads "Battle Speed" and offers Pause, 1x (a sim second a second) and 3x; Space, 1 and 2 do the same and the
  other speed keys nothing. Every wave starts at 1x, and so does its replay after a reload, unless it was paused (617). Pause stops the ships, shots, effects, camera, Earth's turn, the banner
  and the "arrives in N s" countdown where they are; Skip and Continue work all the same. 3x plays the same fight
  three times as fast. The game's speed is kept (`store.speed`) and is back in the bar when the battle
  is left; after a fall, Speed after retirement decides ([menu.md](menu.md)). Under a beaten wave the calendar plays on
  (`clockSpeed`): stopped while the battle is paused, at 1x at most under a timeline's first wave,
  else at the game's speed (under the autoplayer's Click through too). The bar does nothing while a story page is over the wave.
  Browser check: `experiments/results/612_reinforcements_grow_no_time_limit/check.mjs`.
- **`battleDraw.ts`:** the starfield backdrop and each type's silhouette (`drawBackdrop`,
  `drawUnit`; `drawIcon` for the readouts' icons), for the arrival's picture and the Space
  screen. Colors: `LOOK` in `battleData.ts` (the six ships in their track's hue: [rulings/art.md](../rulings/art.md)).

## The Space screen

Where the arrival is fought (250) and the swarm watched before it: [space.md](space.md).

## The battle summary

Shown after each arrival wave (273, 528): [battle-summary.md](battle-summary.md).
