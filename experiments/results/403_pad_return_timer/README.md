# 403: launch pads return (revision 155)

Matt's ruling (Dec 18): after a launch a pad is returning for `launch_cooldown` days (25, a
placeholder): no loading, no launch, it keeps its good, and `idle pads` doesn't count it. New
reading `returning pads`. Edit item: no balance reads were taken.

## Sim players and programs: what changed and why

- **Golden script** (`driver.rs`, `choose_command`): no Load Pads while the first pad is
  returning. Without that the script spent every day on a Load that took nothing, its
  economy stalled, and it never wrote its guard program (`golden_game_runs_its_condition_program`).
- **Generalist**: `agents::pad_takes` leaves out returning pads. So "a good piling at its cap
  with no pad on it short of full" (its rule for buying another pad) now buys one when the only
  pads on that good are returning. The same check feeds the author's and the generalist's
  "every output at its cap" tests. The generalist's Load count still includes a returning pad's
  room. Its program stays in place until its next look (up to `max_gap`), so dropping the Load
  would lose the days after the pad comes back. A Load with no pad able to take cargo is done
  for one step and costs no energy.
- **Author**: its look waits for the soonest returning pad, not the first one found. Its fuel
  guard (`idle pads < pads`) now also buys a launch's propellant while a pad returns. That
  propellant is needed for the pad's next launch, so it is kept and documented.
- **Planner model** (`econ.rs`, `model.rs`): it already read `launch_cooldown` from the
  config. Per-pad throughput stays `cap / (timer + 1)`: an upper bound that assumes the pad
  fills in one day.
- **Hands-off loadout and hands-free set: unchanged.** Their He-3 comes from one or two
  Refineries (1 He-3/day each). By the ruling's relation (pads ≈ 1 + rate × timer / capacity
  = 1 + 2 × 25 / 100 = 1.5), one He-3 pad with a store of 100 still ships it all. The stock
  builds during the return, and the pad loads it on the day it is back. The hands-off pin
  moved. Its test still ships and builds in run 2.

## Checked

In the browser (`vite preview`, the `pad_loading` scenario) after a manual launch, the pad
read "Returning (25 days)" and then counted down. It stayed at 0 cargo for 25 days with
Helium-3 on hand and Load Pads in the program. It read "loading" at day 25 and held 5 cargo
the day after. A manual launch between days loses no day.
