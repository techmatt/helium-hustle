# 267: over-cap stock

Matt's ruling (Dec 5) replaces the end-of-day clamp: a stock may sit over its cap. Rules
revision 91. The rule: [docs/rules/economy.md](../../../docs/rules/economy.md), *Over-cap
stock*; the ruling and Matt's three answers: [docs/rulings/game.md](../../../docs/rulings/game.md).

## Files

- `cortex_read.md`: `hh-sim cortex-read` (seed 1, skilled) on the final build, with two new
  rows per resource: what a new run holds on day 1 and day 10. Head start (`logistics-head`)
  holds 100 of every basic good on both days (caps 10 to 50), against 0 without it.
- `check.mjs`: the browser check that an over-cap purchase is refused in the game (the second
  Data Center, 12 circuits and 30 titanium against caps of 10 and 20). All six checks pass.
- `timelines2_main.txt`, `timelines2_new.txt`: `hh-sim timelines --timelines 2`, seed 1, on
  main (5c7ac0b) and on this item.

## What the reads showed

- **Cutting production as each unit lands broke the skilled player.** The first build cut
  production as it was added. A day runs Solar Panels before upkeep, so a full Energy bar
  ended each day at 94-96 of 100. The skilled player read that as an energy shortage and
  bought Solar Panels before its Launch Pad from run 1 day 110. Seed 1 then opened the Cortex
  in timeline 21 instead of timeline 2. Matt's answer: energy keeps its old hard cap, and the
  other capped stocks use the end-of-day form, final = max(cap, stock − today's production).
- **The end-of-day form leaves the sim players' games unchanged.** Timeline 1 plays exactly
  as on main (102,869 credits). Timeline 2 earns 310,380 credits against main's 322,847, and
  the Cortex opens as on main. Every sim player's pinned fingerprint (ladder, generalist,
  hands-off, planner) is main's value again, so no player or loadout needed re-tuning.
