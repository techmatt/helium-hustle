# 143: the last Solar Panel and Data Center stay; a run starts at 20 energy

Rules revision 50 → 51 (Matt's parked edits P1 and P2, 2026-11-28).

- **Sell floor.** Buildings carry a required content field `min_count` (1 for `solar_panel`
  and `data_center`, 0 for the other 18). `economy::sell` refuses at it; the view's
  `BuildingView` carries `sellable` (owned above the floor) and `sell_blocked` (the
  `last_unsellable` message, "Your last {building} can't be sold.", filled with the name),
  so the client holds no rule: both Sell buttons are disabled with that hover at the floor,
  and Sell All sells only `sellable` copies ("2 of 3 Solar Panel (your last one stays)").
- **Starting energy** 100 → 20 (`configs/baseline.json`, `starting_resources`). A new game
  reads 20 / 100, +2/day with its one panel and Data Center.
- Golden game, the ladder's pins, the hands-off pin and the oracle's moved (`set_golden.py`,
  `set_pins.py`). The hands-off loadout still passes its functional checks (`if` opens within
  5 runs, the run after ships and buys): no re-tune needed.

Browser check: [check.mjs](check.mjs), against `vite preview`; the screenshot
[143_last_solar_panel_unsellable.png](143_last_solar_panel_unsellable.png) shows a new game at
20 energy with both cards' Sell buttons disabled. Its output:

```
energy: "Energy 20 / 100 +2/day"
solar_panel: Sell 1 / Sell All disabled, title "Your last Solar Panel can't be sold."
data_center: Sell 1 / Sell All disabled, title "Your last Data Center can't be sold."
errors: []
```
