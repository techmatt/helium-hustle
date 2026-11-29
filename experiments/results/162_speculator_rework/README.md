# 162: speculator rework (rules 55)

Matt's rulings (2026-11-28): speculator pressure per credit earned; no Nationalist burst
cancellation; "funds" become a plain speculator count; a burst splashes the other markets;
an Arbitrage Engine drains 1 from every pool a day.

## What changed

- `attention.speculator_per_credit` (0.2) replaces `speculator_per_unit`. Every credit the
  rules pay out (a launch's pay, a command's or a building's credits) goes through
  `attention::produce`, which adds `credits × speculator_per_credit` to the pressure. Grants,
  rewards, sell refunds and starting credits (`g.add`) and the debug cheat building don't count.
- A burst adds `add = size × growth^bursts × count` to its target (drawn by revenue, as before)
  and `add × min(splash_max, splash_per_speculator × count) × u` to each other good, `u`
  uniform in `splash_share_min..splash_share_max` (0.2..1), stream `speculator_splash`, one
  draw per other good, id order. Params: `splash_per_speculator` 0.12, `splash_max` 0.75.
- `arbitrage_decay_per_engine` 0.04 → 1.
- Nationalist's major rank no longer stops bursts; its major effect is empty (open, Matt's).
- UI: "Speculators: N" on the Adversaries card, tracker, Recent Activity lines; each market's
  pool "Speculators: n"; the burst line adds the splash ("…, M more spill onto the other
  markets"). Prose: Disrupt "Drive one speculator out of your markets."; Arbitrage Engine
  "Clears speculators from every market each day."; the arrival popup "Your earnings now move
  Earth's markets…".
- Scenario `speculator_crowd` (five speculators, four pads, a program that loads and launches)
  and an optional scenario `adversaries` start field.

## Calibrating `speculator_per_credit`

The steady pressure is `income × per_credit / speculator_decay` (decay 0.002), and the n-th
speculator's mark is `500 × 3^(n−1)`, so the count grows as log₃ of income.

| Income (credits/day) | Who | Steady pressure at 0.2 | Speculators it holds |
|---|---|---|---|
| ~4 | Matt, run 1 days 0-600 (146's curves) | ~400 | 0 |
| ~6-10 | sim skilled/handsoff late in a run | 600-1,000 | 1 |
| ~15 | Matt, run 1 days 1,000-1,500 | ~1,500 | 1-2 |
| 100 | a built economy (milestone M6's rate) | ~10,000 | 3-4 (splash 0.36-0.48) |
| 300+ | a long, rich run | 30,000+ | 4-5 (splash 0.48-0.6) |

Read: `trace --at T` (adversary lines added to its output) on seed 4100, 20 retirements, main
against this branch: `main_counts.txt`, `new_counts_*.txt`. On main the skilled player held
at most 1 fund, from run 13 on, and casual never had one. At 0.2 the skilled player's first
speculator comes in run 2 (day 556) and one is usually here late in a run; casual still has none;
handsoff has one in run 3. At 0.05 the skilled player never had one in 20 runs. The sim
economies stay below ~10 credits a day, so none of them reaches the many-speculators regime;
the "critical late" end rests on the income table above.

## The done-when play-through

`tests/attention.rs` `a_crowd_of_speculators_drops_the_target_and_splashes_the_others` plays
`speculator_crowd` (seed 9) with its pads on the four goods until the first burst (day 254:
230 speculators on Circuits, 170 splashed across the other three), then compares the next
day's demand with the same game whose pools were cleared:

| Market | Pool | Demand | Without the burst | Drop |
|---|---|---|---|---|
| Circuits (target) | 228.6 | 0.200 | 0.611 | 0.410 |
| Propellant | 66.9 | 0.209 | 0.495 | 0.286 |
| He-3 | 57.9 | 0.226 | 0.495 | 0.268 |
| Titanium | 44.2 | 0.245 | 0.480 | 0.235 |

In the page (`check.mjs` on `vite preview`, `check.txt`, `markets.json`): the same scenario
with its pads patched in, a day at a time to the first burst (day 217, 150 on He-3, 93.7
spilled). Demand dropped from the burst's eve to the day after by 39 points on He-3, 27 on
Titanium, 13 on Circuits and 14 on Propellant (daily noise and saturation included);
`162_markets_before.png` / `162_markets_after.png`, `162_adversaries_card.png`
("Speculators: 5", each pool "Speculators: n"), `162_activity.png`.

With 5 speculators the splash scale is 0.6, so the other markets drop by different amounts,
each less than the target. `a_nationalist_major_rank_does_not_stop_bursts` checks the same
burst lands identically with Nationalist at its major rank.
