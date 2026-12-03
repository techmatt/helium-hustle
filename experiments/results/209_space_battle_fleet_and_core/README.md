# 209: the space battle's fleet and core

The battle model in hh-core (`crates/hh-core/src/battle/`, config `configs/battle.json`), the
fleet function, `hh-sim battle`, and the view rebuilt on them. Spec:
[docs/ui/battle.md](../../../docs/ui/battle.md).

## Files

| File | What |
|---|---|
| `sweep.py` | the mix sweep for one stage: every mix, `hh-sim battle sweep` at equal points, and the pick |
| `sweep_early.json`, `sweep_middle.json`, `sweep_full.json` | each stage's rows (seeds 1-16) and its pick |
| `parity.mjs` | wasm (`BattleSession` stepped as the view steps it, and `battle_play`) against `hh-sim battle play --json`, the three presets on seeds 1-10 |
| `time.mjs` | the engine's time per battle in wasm (Node) |
| `check.mjs` | the browser check and the shots, with the view's result against hh-sim's (`HH_PARITY`) |
| `shots/` | the shots (also `C:\Code\gdrive-sync\helium-hustle\screenshots\209_*.png`) |

## The sweeps (seeds 1-16, the 30-year build-up)

Rule: rank by wins, then enemies destroyed. Among mixes within 0.15 of the best's win rate
and 95% of its destroyed, pick the most ability kinds firing at once.

| Stage | Industry | Mixes | Nearly as good | Pick | Result |
|---|---|---|---|---|---|
| early | 1.5 (10 ships) | 7 | 4 | picket 1 : cutter 1 (kinds 1.42) | lost on wave 3, 16/16 |
| middle | 5 (21 ships) | 161 | 15 | picket 3, cutter 2, hornet 3, tender 3, carrier 1 (kinds 1.84) | lost on wave 4 or 5, 16/16 |
| full | 8 (21-27 ships) | 255 | 177 | picket 2, cutter 1, hornet 2, tender 2, ranger 1, carrier 1, dreadnought 1, ark 2 (kinds 1.86) | won 16/16 in 93 s |

- **Early.** The top mix by kills was picket 1 : cutter 2 (116 destroyed, kinds 1.30). The
  even mix destroyed 111 and shows both weapons more often (1.42), so it is the pick. More
  cutters kill more: their laser hits at full strength while flak splits over four targets.
- **Middle.** No mix of the middle stage wins at 21 ships, or even at 30 (fresh read below).
  The mothership needs the big guns. The pick keeps all five types busy.
- **Full.** 177 of 255 mixes win every seed and destroy every enemy, so here the rule only
  separates on variety. The dullest winner (picket 1, cutter 2, hornet 2, tender 1, ranger 2,
  carrier 2, dreadnought 2, ark 1: kinds 1.59) wins in 78 s; the pick (kinds 1.86) wins in 93 s.
  Variety costs about 15 s of win time (see the report: "a win should feel fast").

## Fresh seeds 3623-3662 (40), after the review fixes

| Fleet | Ships | Won | Lost on | Win s | Ships left |
|---|---|---|---|---|---|
| early, first 10 | 10 | 0 | wave 3: 40 | | |
| early preset (1.5/day) | 10 | 0 | wave 3: 40 | | |
| early, first 20 | 20 | 0 | wave 4: 29, 5: 11 | | |
| full, first 15 | 15 | 0 | wave 4: 11, 5: 29 | | |
| full, first 18 | 18 | 0 | wave 5: 40 | | |
| full, first 20 | 20 | 19 | wave 5: 21 | 97.5 | |
| full, first 22 | 22 | 31 | wave 5: 9 | 96.8 | |
| full, first 25 | 25 | 40 | | 91.4 | 6.2 |
| **full, first 30** | 30 | **40** | | 83.7 | 12.6 |
| Act 2 preset (10.5/day) | 30 | 40 | | 83.8 | 9.6 |
| full, first 35 | 35 | 40 | | 76.2 | 19.2 |
| middle, first 30 | 30 | 0 | wave 5: 40 | | |
| end preset (30/day, ×1.5, from 2160) | 121 | 40 | | 53.2 | 119.2 |

## Parity and time

- `parity.mjs`: all 30 agree (3 presets × seeds 1-10), the session stepped tick by tick, `battle_play`,
  and native `hh-sim battle play`. `check.mjs` compares the view's own end-panel fingerprint
  with hh-sim's for the early and Act 2 presets on seed 1: equal.
- The engine's time per battle, one thread, a quiet box (before the review fixes, which
  don't touch the hot loop):

| Fleet | Ticks | Native (`hh-sim battle sweep --threads 1`, 100 seeds) | wasm in Node (`time.mjs`, 30 seeds) |
|---|---|---|---|
| early 10 | about 396 | 3.4 ms | 9.0 ms |
| full 30 | about 824 | 15.6 ms | 47.8 ms |
| full 60 | about 649 | 25.4 ms | 76.6 ms |
| end 121 | about 530 | 46.6 ms | |

The view steps one tick each 100 ms (at 4×, 25 ms), and a tick costs about 0.06 ms in wasm.
