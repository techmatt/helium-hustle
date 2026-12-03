# 208: the space battle mock

The Act 2 space battle as a mock takeover behind cheats (Options → Debug → Cheats → Space
battle), on a placeholder model and shapes, wired into nothing. Spec:
[docs/ui/battle.md](../../../docs/ui/battle.md); ruling:
[docs/rulings/ui-views.md](../../../docs/rulings/ui-views.md).

**Stale since 209**, which moved the model into hh-core and rebuilt the view: `time.mjs`
imports the removed `web/src/ui/battleModel.ts` and `check.mjs` drives 208's controls. Both
run only at 208's commit (37e932b); 209's own are in `../209_space_battle_fleet_and_core/`.

## Code

| File | What |
|---|---|
| `web/src/ui/battleModel.ts` | the pure seeded model: types, `BATTLE_PLACEHOLDER`, `DEFAULT_START`, `newBattle`, `stepBattle`, `playBattle` |
| `web/src/ui/BattleView.tsx` | the takeover: field (SVG), readouts, MOCK controls; `BattleSource` (today the controls) |
| `web/scripts/unit.mjs` | the model's checks: repeatable, the even-spread relation, default falls early, strong wins |
| `check.mjs` | the browser check and the shots below (run from `web/` against `vite preview`) |
| `time.mjs` | the timing read below |

## The pure model's cost

`node experiments/results/208_space_battle_mock/time.mjs 200`: Node, one thread, seeds 1-200
after a warm-up, a quiet box (Dec 2, 5:10pm, the final model: focus fire).

| forces | outcomes | ticks/battle | ms/battle | µs/tick |
|---|---|---|---|---|
| default (3 stations, 5 frigates, ×1) | lost w3 194, lost w4 6 | 597 | 5.92 | 9.9 |
| double (8, 12, ×1.25) | lost w4 12, lost w5 188 | 973 | 10.96 | 11.3 |
| strong (12, 18, ×1.5) | lost w5 29, won 171 | 1425 | 11.87 | 8.3 |

A whole battle costs about 6-12 ms (run to run it moves by ~15%): one battle per run is free for a sim player, a sweep of
thousands is seconds. The step allocates per-tick arrays and scans every cell per mover;
typed arrays and a per-cell list would cut it several-fold if it ever matters.

## Shots

`check.mjs`: 15 checks, all ok. Shots in `shots/` at 1920 × 1080, light theme (the field is
dark in both), also in the Drive screenshots folder as `208_*.png`.

| Shot | What |
|---|---|
| `default_wave2` | default forces, wave 2: a counted swarm (40) on a station, the Moon's long beam into another |
| `default_moon_reach` | paused, the Moon base pointed at: its twelve reach cells outlined, "firing on the weakest of N" |
| `default_fall` | the fall on wave 3: Earth red, the field reddened, wave reached, share destroyed, earlier waves still up |
| `split_fall` | the same battle under split fire: wave 3, 0% destroyed, 45 of wave 2 still up |
| `strong_wave4_arrival` | Strong preset, wave 4 arriving under its banner |
| `strong_mothership` | wave 5: the mothership stalking in at the outer ring, crowded cells counted |
| `strong_win` | the mothership destroyed at 140 s |
