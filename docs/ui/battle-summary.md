# The battle summary

Split from [battle.md](battle.md) (the battle model, its view and its integration).
Rulings: [rulings/battle.md](../rulings/battle.md), *Nothing wins at random* and *Odds*.

After each arrival wave (273; Matt: nothing wins at random, fleet strength predicts the
battle), the result banner on the Space screen (in the takeover, its side panel) shows a
summary, display only:
hh-core's `view::battle_summary` from the wave's record (`WaveFight`), in the live arrival's
view (`swarm.battle.summaries`) and the ended timeline's (`saga.last_end.battle_summaries`);
`BattleSummary.tsx` words it.

- **Each side's combined strength** as the wave began, by the fleet-strength estimate
  ([rules/arrival.md](../rules/arrival.md), *Fleet strength*; whole numbers, wave 1 about
  100 at rank 0 since 281's rescale, times 327's `swarm_scale`): Earth's ships `Σ s·√q`
  times combat strength (`s` a ship's unit strength, `q` the share of its full hull it
  carried in); the swarm's wave units plus intel's extra ones, times the wave's threat and
  the swarm's strength.
- **The odds** (278): the ratio and what it means, "ahead 1.20× — about 90%" ("behind",
  "even" within 0.005), from `arrival::win_odds` ([rules/arrival-fleets.md](../rules/arrival-fleets.md),
  *Odds*: the battle's own measured spread, 281), to the nearest 5%, "under 5%" and "over
  95%" past them.
- **The multipliers behind it.** Earth: its ships by type and their strength at full hull,
  the hull carried in, combat strength (the config's times ship tech, and ship tech's
  sources), and what built the fleet: full shipyard output a year (before the alert level) and its level multipliers'
  sources ([rules/production.md](../rules/production.md)), the alert level's fill (as a share
  and as the bar's count, "10% · 1,000 of 10,000") and what it gains a day in that count
  (ideology ranks among them). The swarm: its units by type, intel's extra units, the
  threat (when not 1, "Wave strength (threat) ×m", 281), the waves' `swarm_scale` (327; when not
  1, "The swarm's own strength ×m": both count in the units' line, 329) and the intel rank's
  strength. The built-the-fleet lines come from the battle day's swarm
  view: after a wave beaten, the one kept as its battle came (the calendar runs on beneath it,
  338; after a reload the live one), the fallen timeline's last day behind a fall.
- **A loss's likely cause, the largest gap.** The strength ratio splits into four factors
  whose product it is: numbers (the ships' strength at full hull over the wave's units'),
  hull carried in, combat strength over the swarm's, and the wave's own units over them with
  intel's extras. With Earth behind on the estimate, the smallest below 1 is named;
  ahead and lost, the odds left that chance (and the mix, counters and reach count too).
- **What to build** (278, Matt: the cause weighs production-side levers): the fight's
  levers (alert level fill, shipyard output's level multiplier, ship tech, each with the most
  the timeline could still reach: the track levers at every row, the rows not reached,
  shipments' factor at its most). Too few ships names the alert level or shipyard output, a
  strength cause ship tech, whichever has most room (5% or more); any other cause, or
  none of those with room, the one of the three with most (`BattleSummary::build`).
