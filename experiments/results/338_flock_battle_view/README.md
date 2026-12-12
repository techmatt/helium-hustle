# 338: the flock battle view

336's prototype (`web/flock.html`) moved into the game as `web/src/ui/flock/`: `world.ts` the
picture, `wave.ts` an arrival wave's replay through `engine.battleSession`, `space.ts` the Space
field's fleet and its staged scout fights. The prototype page, its fixture, pick script and
`npm run flock` are gone. Spec: [docs/ui/battle.md](../../../docs/ui/battle.md), *The arrival's
picture*; [docs/ui/space.md](../../../docs/ui/space.md); rulings:
[docs/rulings/ui-views.md](../../../docs/rulings/ui-views.md), *Flocks*.

## The pace rule tried (not shipped)

Matt (Dec 11): a flock with nothing in range should close at full speed or make runs; a rules
change is fine if the strongest sim player's median first mothership fall stays about where
it was (paired seeds, one read). The cause is the battle line (235, 319): a ship out of reach
advances at the fleet's slowest ship's pace until within `break_off` of its target. The arm,
`field.line_pace` `until_contact`, frees every ship to its own speed at the wave's first
contact.

One paired read, fresh seeds 5099-5122, `handsfree --timelines 8`, the arm at a12188d against
main's rules at f5ec200 (`farm/` not kept: out/338_flock_battle_view/farm):

| read | fell | first fall median (mean) | in t2 | ships w1 / w3 |
|---|---|---|---|---|
| main (`always`) | 21/24 | t4 (5.00) | 1 | 18 / 16 |
| arm (`until_contact`) | 23/24 | t3.5 (4.12) | 0 | 19 / 19 |

Paired first fall −0.88 timelines (SE 0.33, n 24; a career that never fell counts as 9), read
by 337's `paired.py`. The fleet comes in piecemeal again (319's finding), so Earth falls about a
timeline earlier: not "about where it was". The variant stays in the config (`always`
shipped, rules revision unchanged) and the picture does the work instead: a wing still closing
on the enemy weaves across its line and sends craft ahead on runs; a wing in range makes
strafing runs; a big ship in a fight wheels slowly round its place.

## The browser check

`check.mjs` (against `vite preview`, cheats): the field's orbit, a hunted scout's staged fight,
timeline 1's wave 1 (a fall: holds the clock), then timeline 2's wave 1 beaten by 60 ships (no
clock held; the calendar ran a day under it until quest 2.5's page came, which the wave waits
behind), Skip to the ending (the fall's endless wave 0.3 s from the click to its ending, through
`BattleSession.skip_to`; 1.6 s when it stepped a frame at a time in JS), and the frame gaps with the game at 200x: p95 18 ms, worst 18 ms on
the field and in both waves (a 60 Hz display; the farm ran beside the first checks).
