# The battle summary

Split from [battle.md](battle.md) (the battle model, its view and its integration).
Rulings: [rulings/battle.md](../rulings/battle.md), *Nothing wins at random*, *Strength left, not odds* and
*The battle summary in points*.

After each arrival wave (273; in points since 528) the result banner on the Space screen (in
the takeover, its side panel) shows a summary, display only: hh-core's `view::battle_summary`
from the wave's record (`WaveFight`), in the live arrival's view (`swarm.battle.summaries`)
and the ended timeline's (`saga.last_end.battle_summaries`). The engine computes every number;
`BattleSummary.tsx` words them. Top down:

- **Both sides' strength** as the wave began (the swarm's with its reinforcements, below), whole points and two bars on one scale, by the
  fleet-strength estimate ([rules/arrival.md](../rules/arrival.md), *Fleet strength*).
- **How the wave looked** (555): "This looked like a clear win, with about 75 strength left.", "too close to
  call" or "likely to be lost", from `arrival::strength_left` and `looks`
  ([rules/arrival-fleets.md](../rules/arrival-fleets.md), *Strength left after a wave*). Never a percent
  chance. No line on timeline 1's second wave.
- **Two columns of points, each adding up to its total.** A row is the rounded running total
  less the one before it, so what shows always adds up; a row at 0 doesn't show. Yours: the
  ships at full hull, damaged hulls (below zero), what an uneven fleet costs (below zero, 542; its hover the colors it was short of and the percent it fought at), ship tech. The swarm's: the wave, then intel's
  rank with its multiplier ("Intel rank 2: ×1.10", 599), then **Reinforcements** (605; below). The wave's threat and the swarm's own scale are inside the wave's
  points. Hovers: the ships by class, the multipliers and where ship tech comes from.

**Reinforcements** (605): in timeline 1 the second wave comes again until Earth's fleet is gone
([rules/arrival.md](../rules/arrival.md)), each group 25% stronger than the one before it (612). The row is every
further group that came (`WaveFight.came_again`), each whole at its own strength: the sum of
`swarm.groups` after the first. Its hover: their ships by class, and that each group was 25% stronger. The
column's total, the bar and the big number count them (`swarm.total`). The
strip's Strength card, up while the fight plays, shows the group now there and never a sum
([space.md](space.md), *The arrival*); `swarm.strength` and `ratio` are the first group's own.

After a loss, also:

- **Why,** one sentence by what decided it (`BattleSummary::why`): *chance*, ahead and lost;
  *intel*, even (within 5%) or ahead without the swarm's intel; *damaged hulls*, even or ahead at
  full hull; *the mix* (542), even or ahead had the fleet been even in the three colors, naming the color it
  was shortest of (of these, the one worth more points); else *too few ships*. When the wave came
  again (605): "More of the swarm arrived than your fleet could stop." A fleet lost to that wave's
  first group gets the usual sentence. The summary never says that no fleet could have won.
- **What would help** (never on timeline 1's second wave, where nothing would have been enough), after how many points short of even the fleet was, biggest first, each in
  points, so a small one reads as small. *More ships:* how many like the fleet's average make it
  even. *Less swarm intel:* what it added; the Swarm Jammer and the Vigilance talents are named only
  when the player has met them and wasn't using them. *More of a color:* what even colors
  would have added, naming the color or two the fleet was short of (with none short, just a color), left out below 5% of the fleet's strength. *Ship tech, shipyard output, the alert level:* the most each could still have added in the timeline (ship points made more, as the
  fleet's own points per ship point), left out below 5% of the fleet's strength. Output's is
  the Earth Tech rows not reached by the fight, as if held from the first day (one reached late counts
  as it was): launches have no most, so it leaves them out.
- **Credits unspent:** the credits held as the wave began, when they covered at least the
  credits of the cheapest ship the player could build. Credits a retirement already sent to the
  shipyards aren't held.

**What built Earth's fleet,** folded: full shipyard output a year (before the alert level), its
multiplier's sources, the alert level and what it gains a day.

What the summary says of the day (sources, output, credits, the ways to lower intel) is the
fight's own record (`FightDay`, 528). It used to come from the page's last day before the wave,
which a retirement's gap can leave years behind: an Aerospace row reached in between was in the
ship tech total and missing from its sources. Only the alert level's gains a day still come from
that day's view.

While the summary shows, the strip's Strength card is hidden, and "Waves to come" counts the
waves after this one, fought or not. The replay's `result …` code shows only with `?dev`.
