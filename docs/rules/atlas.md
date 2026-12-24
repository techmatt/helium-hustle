# ATLAS (module `attention`): DRAFT

**Draft.** Act 2's rival mining AI, an adversary with no count (the adversaries' state,
activity, view and the params table: [attention.md](attention.md)). Matt set the price a day
(1 to 8 Insight), the six months, the order and the shape; every other number is a placeholder
([../rulings/adversaries.md](../rulings/adversaries.md), *ATLAS*). The code:
`crates/hh-core/src/modules/attention/atlas.rs`.

## Rules

**Notice.** In Act 2 (`swarm_revealed`), the first day in a timeline the player's land owned
(`economy::land_owned`: the free land plus the land under the paid copies of every building)
is more than `atlas_notice_land` (120), he notices the player: `career.atlas.noticed` is set to
that day and his cycle starts, Land rush announced and a full interval away. The first time in
a career he is also met: the career flag `atlas_met` is set (his story card, the scene
`atlas_first`; [events-display.md](events-display.md)). He is *present* (the
`adversary_present` condition) once met. He stays noticed until the timeline ends.

**The cycle.** Land rush, Grid disruption, Lunar fracking, then round again, one action every
`atlas_interval_days` (183: six months). Nothing in it is random, and neither land nor
Attention changes how often he acts. It runs by the calendar, a day at a time on played days
and through every day a retirement moves the calendar ([career.md](career.md); fewer than a whole gap
when the arrival cuts it short), so a retirement never shifts it. A fall clears it with the rest of his state.

**Strength.** At `land` owned: `min(1, (land − atlas_stir_land) / (atlas_full_land −
atlas_stir_land))` × the talents' growth factor (`attention::growth_mult`), at most 1: from 0
at 90 land to 1 at 300. His Attention, which the card shows, is his strength at today's land
as a percent, 0 before he has noticed the player this timeline. It is read, not stored, and has
no decay.

**Announced.** As an action lands (and at the notice) the next is announced: its price, peak
and duration are set from the land owned at that moment and stay fixed until it lands
(`AtlasMove`). Each runs evenly from its `_min` at strength 0 to its `_max` at strength 1:

| | At 90 land | At 300 land | Params |
|---|---|---|---|
| Price for each day of the interval | 1 Insight | 8 Insight | `atlas_price_*` |
| Duration | 122 days | 274 days | `atlas_duration_*` |
| Land rush: added to the land price | +100% | +300% | `atlas_land_rush_*` |
| Grid disruption: energy output taken | 25% | 60% | `atlas_grid_*` |
| Lunar fracking: regolith production cut | 50% | 80% | `atlas_frack_*` |

The price is one total: the daily figure × `atlas_interval_days`. The duration is rounded to
whole days. **Under `atlas_stir_land`** the action has no price, no effect and no Recent
Activity line: his turn passes and the cycle goes on. No land is owned in a retirement gap, so
an action announced there is always one of these. The action announced before the gap keeps
its price and peak, and lands in the gap if its day comes.

**Landing.** He acts in his day (step 4 of [the day](day.md)), before that day's Insight is
made. The action lands at `peak × (1 − atlas_pay_cut × paid / price)`: paid in full, 90%
weaker; half paid, 45%; nothing paid, full strength. Paying never shortens it.

**Effects.** One effect a type, at its size the day it lands and falling evenly to 0 over its
duration (`size × days left / duration`), on gap days too. The longest is over before that
type's turn comes round again (a config check: `atlas_duration_max` is at most three
intervals), so a type never overlaps itself; two types can.

- *Land rush*: the land price × (1 + its share) ([economy.md](economy.md), *Land*).
- *Grid disruption* takes its share of every energy building's output, each time up to the
  energy there: after the upkeep-free buildings produce (step 5), before programs and upkeep
  pay; and after the buildings that take upkeep run (Fuel Cells, Fusion Plants), of the energy
  they made. Only what it takes counts (source `atlas`), never a shortfall.
- *Lunar fracking*: every building's regolith production × (1 − its share), one of the
  resource's output factors ([economy.md](economy.md), *Daily resolution*). Upkeep and bought
  regolith are untouched.

**Appeasement.** The player sets the share of new Insight that goes to him, 0 to 100%, 100%
unless set (`set_atlas_share`, the `pay atlas N%` verb). It is taken from new Insight before
that reaches the stock (`atlas::pay`; Insight's day flows show it, made by its source and
"Paid to ATLAS"), until the announced action's price is met; from then on all new Insight is
the player's until he names the next price. He never takes from the stock and never takes more
than the price. The setting doesn't move when the price is met. It is the career's: a
retirement keeps it, a fall puts it back to 100%.

It can't be set before he is met ("ATLAS has not shown himself yet") or before the Cortex is
unlocked ("Complete Artificial Cognition to share Insight with ATLAS"); his cycle waits for
neither.

**Timeline** (display; Threat Forecasting, `atlas::timeline`). Five intervals ahead from today:
what is left of the effects under way; the next action, weakened by what has been paid toward
it (never by the share set); then the later ones, announced as if at today's land and weakened
by the share of the last price that was paid, or of this one's once that is higher.
