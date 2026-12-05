# 241: the Space view rework

Matt's rulings (2026-12-04; design doc, Storyline tab, Act 2 build table, row G):
[docs/rulings/act2.md](../../../docs/rulings/act2.md), *The Space view and random points*.

## What changed

- **Rules (revision 80).** Scouts dwell at random points round Earth and dart to new ones; no
  named sites (`configs/battle.json`'s `sites` gone). A point is drawn in whole field units from
  the box `area_half_width` × `area_half_height` round Earth, at least `area_clear` from its
  center, `dart_min` from the scout's last point and `scout_spacing` from the other scouts'
  (64 tries, then a relaxed pick). Warships with no scout go home to Earth (the origin), where
  new ones are built; a ship fights only the scout it hunts, at rest at that scout's point.
  [docs/rules/scouts.md](../../../docs/rules/scouts.md).
- **The screen** (`web/src/ui/SpaceView.tsx`, `spaceDraw.ts`): one fixed framing of the whole
  point box, Earth in the middle, the Moon upper right, the picked sprites; a dwelling scout
  drifts round its point (drawn), darts with a trail; ships park in turning rings round Earth,
  fly out, ring the scout they fight and fire in their type's color. Side panel: years to the
  arrival, concern bar, fleet as art with counts, scouts here; a Details checkbox for intel,
  production, counts and the scouts gone. [docs/ui/battle.md](../../../docs/ui/battle.md).
- **Sprites:** `cut_sprites.py` cuts the picks with 240's `compose.py` `cutout()` into
  `web/src/assets/space/<id>.webp` at twice 240's display size. Picks: Earth 4, Moon 3, Picket a,
  Cutter c, Hornet b, Tender a, Ranger a, Carrier c, Dreadnought b, Ark a (`space_art`); Drone b,
  Lancer d, Mothership b, Scout a, Surveyor b (`swarm_art`). The view draws units 1.15 × 240's
  ratio to Earth.

## The scout timing (225's bar)

225's read (`HH_SCOUTS_READ=1 cargo test -p hh-core --release scouts::read -- --ignored
--nocapture`), seeds 1-40, timeline 1, this branch against main (0bfd630, built from
`out/baseline/0bfd630`): [scouts_read_241.txt](scouts_read_241.txt),
[scouts_read_main.txt](scouts_read_main.txt).

| Wave | main: destroyed / scouts (median years) | 241 |
|---|---|---|
| 1 | 0 / 40 | 0 / 40 |
| 2 | 16 / 106 (5.0) | 14 / 103 (5.6) |
| 3 | 39 / 114 (5.1) | 27 / 108 (4.9) |
| 4 | 36 / 105 (4.9) | 31 / 100 (4.4) |
| 5 | 41 / 102 (4.2) | 38 / 91 (4.7) |

The first scout escapes on every seed; a later one that falls does so in about 5 years, as
before. Fewer later scouts fall (110 of 402 against 132 of 427): a wave's first hunt starts
from Earth (ships with no scout go home) rather than from the last fight's site, and darts
land farther away (`dart_min`) than main's site-to-site jumps. Most
later scouts escaping is main's too (239's fewer, dearer ships).

## Screenshots

`shots.mjs` (a `vite preview`, cheats on, from 2.1's checkpoint to First Contact, then small
steps reading `hhDebug.swarm()`): [shots/calm.png](shots/calm.png) (no scout, the fleet parked
round Earth), [shots/chase.png](shots/chase.png) (two scouts: one fought, one darting with its
hunter on the way), [shots/first_scout.png](shots/first_scout.png). Copied to the shared
screenshots folder as `241_*.png`.
