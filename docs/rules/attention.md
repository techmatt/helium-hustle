# Attention (module `attention`, variant `entities`): DRAFT

**Draft.** The adversaries: the speculators, Act 1's (who arrive on their own, no quest asks
for them), a count of entities; and ATLAS, Act 2's rival mining AI, with no count. Every
number is a placeholder (Matt's rulings: [../rulings/adversaries.md](../rulings/adversaries.md)).

## Rules

**State.** Each adversary, `speculators` and `atlas` (fixed ids in code), has its Attention
(never below 0) and a count (the speculators'; ATLAS's stays 0), kept in the career;
ATLAS's own state (`career.atlas`, *ATLAS*) is too. A retirement keeps them, the gap decays
the Attention ([career.md](career.md)), and a timeline's end clears them all but the career
flag `atlas_met` (draft, [timeline.md](timeline.md)).

| Adversary | Driver | Attention rises by |
|---|---|---|
| speculators | credits earned | each credit produced (a launch's pay, a command's or a building's credits; not grants, rewards, refunds or starting credits) × `speculator_per_credit` |
| atlas | land claimed | each Buy Land's land × `atlas_per_land`, by hand or program, once the career flag `swarm_revealed` is set (Act 2; `attention::ATLAS_FROM_FLAG`); none before |

Each gain is × the talents' growth factor (`attention::growth_mult`, [cortex.md](cortex.md)).
Each day, and each day of the retirement gap, each Attention loses its `*_decay` fraction
(× `attention_decay_mult`; `p −= p × decay`).

**Timing (306).** Every adversary acts on a countdown, rolled when its last action lands.
The countdown runs `speed = min(*_gap_cap, 1 + Attention / *_gap_attention)` countdown days a
day, and its effects fade `slow = min(*_fade_cap, 1 + Attention / *_fade_attention)` times
more slowly (`*` is `speculator` or `atlas`). The countdown shown is the days left at today's
speed, `ceil((interval − charge) / speed)` (`attention::days_left`).

### Speculators

**Marks.** The `n`-th speculator's mark is `speculator_first × speculator_step^(n−1)`: the
Attention at which it can arrive.

**The day.** Each day, before demand is set ([the day](README.md#the-day), step 4, inside
demand's update), after the decay, one draw `u` uniform in 0..1 (stream `adversaries`, drawn
every day):

- *arrival odds* `min(1, speculator_arrive × (p − m₊)/m₊)` while the Attention `p` is past
  `m₊`, the next speculator's mark (else 0): if `u` is below them, one arrives;
- otherwise *drift odds* `min(1, speculator_drift × (m − p)/m)` while the count is above 0 and
  `p` is below `m`, the last one's mark (else 0): if `u` is below them, one drifts away.

So the count settles between the marks the Attention sits between, at most one change a day.
In the gap, after the decay, the count drops to the speculators whose marks the Attention
still reaches (no draws).

**Present** while the count is above 0. Their action is the burst, on their countdown
([demand.md](demand.md)): it lands its size × the count on its target good and splashes every
other good's pool, more as the count grows; with none here it lands nothing (the next
countdown is still rolled). Their pools are the effect that fades `slow` times more slowly.

**Counter.** Disrupt Speculators (open while research Speculator Analysis is bought) drives
out one speculator per execution, if any is here ([demand.md](demand.md)).

### ATLAS

**Met.** From Act 2 (`swarm_revealed`) his countdown runs. The first time in a career it
runs out he is met: the career flag `atlas_met` is set (his story card, the scene
`atlas_first`; [events-display.md](events-display.md)) and his action lands the next day. He
is *present* (the `adversary_present` condition) once met.

**His day** (step 4, after the decay): today's ask is set, `atlas_ask_per_attention ×`
Attention. Then, in Act 2 only: his effects fade; with no next action yet one is rolled; his
countdown gains `speed`; once it reaches the interval, his action lands (or, the first time,
he is met) and the next is rolled. Then each building's fracked copies are set.

**Rolling** (stream `atlas`): the action is uniform among his three (Land rush, Grid
disruption, Lunar fracking) less the last one, so never the same twice in a row. Lunar
fracking's target is drawn then, by weight (`atlas_frack_weights`), among the listed buildings
the player owns a copy of, or among all of them when none. The interval is uniform in
`atlas_interval_min`..`atlas_interval_max` countdown days; the countdown starts from 0.

**Actions.** Effects stack (each adds to the last):

- *Land rush*: the land price's extra rises by the last land price paid in Act 2 this
  timeline (before any, the current price before his extra) ([economy.md](economy.md)).
- *Grid disruption*: the daily energy drain rises by `atlas_grid_drain_per_attention ×`
  Attention. Each day after the upkeep-free buildings produce (step 5), the drain takes up to
  the energy there, before programs and upkeep pay; only what it takes counts (source
  `atlas`), never a shortfall.
- *Lunar fracking*: `floor(atlas_frack_copies_base + atlas_frack_copies_per_attention ×
  Attention)` copies of the target held off for `atlas_frack_days` days. A building's held
  copies are the sum of its frackings', at most its active copies (`Holding::fracked`): they
  stay switched on (the player's setting stands) but neither run nor count
  ([economy.md](economy.md), *Working copies*).

**Fade**, each day of his day and of the retirement gap: the land price extra and the drain
keep `(1 − yearly)^(1 / (days_per_year × slow))` of themselves (`yearly` is
`atlas_land_rush_fade`, `atlas_grid_fade`); each fracking's days fall by `1 / slow` and it
ends at 0.

**Appeasement.** Each day he asks for Insight (the ask). A daily rate (`set_atlas_rate`, the
`pay atlas` verb) is sent from new Insight before it reaches the stock (`attention::produce`)
until the open account is paid up; it pays only once he is met. Unset, the rate follows the
ask; set, it is at most `atlas_rate_max_mult ×` the ask. Programs make Insight in lumps (an
Introspect line runs some days, not all), so the days gather in an **account**: each day's
first step adds yesterday's ask (to `asked`) and rate (to `due`), and the new Insight wants
`due + today's rate − paid`. The account settles at that step once it is paid up
(`paid ≥ due`) or has run `atlas_backlog_days`: with `rise` the Attention gained from land while it was
open, the Attention falls by
`min(Attention, rise × min(1, paid / asked) + max(0, paid − asked) × atlas_lower_per_insight)`,
and a new account opens. So paying the asks holds the rise back, part of them that share, and
more lowers it. The
rate is the career's: retirements keep it, a fall puts it back to following the ask. It
can't be set before he is met ("ATLAS has not shown himself yet") or before the Cortex is
unlocked ("Complete Artificial Cognition to share Insight with ATLAS"); his countdown and
actions don't wait for either.

**Low profile** (a Cortex talent) clears every adversary's Attention and count at a
retirement's end (`attention::clear`, [cortex.md](cortex.md)); ATLAS's effects, countdown and
rate stay.

**Activity.** Recent Activity lines: `adversary_arrived`, `adversary_left`,
`adversary_driven_out` (the count after); `atlas_met`; `atlas_land_rush` (the price added, his
extra in all); `atlas_grid_disruption` (the drain added, in all); `atlas_lunar_fracking` (the
building, its days, the copies).

**Events.** The `adversary_present` condition ([events.md](events.md)) is read by two one-off
events: `speculators_arrive`, the first speculator's arrival, a popup, sets the career flag
`speculators_seen` (side quest 1.a's trigger) and opens the `adversaries` panel; `atlas_arrives`,
silent, opens the `adversaries` panel once ATLAS is met. Either firing this run reveals Threat
Forecasting; `speculators_arrive` reveals the rest of the Market Analysis group
([research.md](research.md)).

**Display.** The view's `adversaries` gives the speculators' count, attention, next mark,
arrival and drift odds, presence, `building` (count above 0 or arrival odds above 0), `seen`
(present now, or its arrival event seen in the career), `countdown` (days to the next burst),
and with Threat Forecasting this run (`forecasting`) the `forecast`: the good leading the burst
draw so far (`demand::burst_leader`). The view's `atlas`, once he is met: his attention,
`countdown`, with Threat Forecasting his next action and target, `acted`, his effects
(`land_rush`, `grid_drain`, each fracking's building, copies and days left), the ask, the rate
in force, the set rate, the most allowed, the open account's `account_days`, `paid` and
`owed`, the last settled account (`settled`) and their sum this timeline (`tally`), and
`rate_blocked`. Programs read the countdowns, the ask and the forecasts
([programs-readings.md](programs-readings.md)). The UI: [../rulings/ui.md](../rulings/ui.md).

## Actions

- **`set_atlas_rate`** `{"type": "set_atlas_rate", "rate": <Fx>?}`: sets ATLAS's daily
  Insight rate; with no `rate`, it follows the ask. Refused while `rate_blocked`, or for a rate
  below 0 or over the most allowed.

Disrupt Speculators is a command run by programs.

## Params

<!-- params:attention -->
| Param | Baseline | Range | Meaning |
|---|---|---|---|
| `speculator_per_credit` | 0.2 | 0 to 1000 | Draft: speculator Attention per credit earned. |
| `speculator_decay` | 0.002 | 0 to 1 | Draft: fraction of the speculator Attention gone per day. |
| `speculator_first` | 500 | 1 to 100000000 | Draft: speculator Attention the first speculator needs (its mark). |
| `speculator_step` | 3 | 1 to 100 | Draft: each next speculator's mark is the last one's times this. |
| `speculator_arrive` | 0.5 | 0 to 1000 | Draft: daily odds of a new speculator per unit of Attention past its mark, as a fraction of the mark. |
| `speculator_drift` | 0.5 | 0 to 1000 | Draft: daily odds a speculator drifts away per unit of Attention below the last one's mark, as a fraction of the mark. |
| `speculator_gap_attention` | 5000 | 1 to 100000000 | Draft: speculator Attention that runs the burst countdown one day faster per day (speed = min(gap_cap, 1 + Attention / this)). |
| `speculator_gap_cap` | 2 | 1 to 100 | Draft: the most the speculator Attention speeds the burst countdown. |
| `speculator_fade_attention` | 5000 | 1 to 100000000 | Draft: speculator Attention that halves how fast pools fade, then a third... (slow = min(fade_cap, 1 + Attention / this)). |
| `speculator_fade_cap` | 2 | 1 to 100 | Draft: the most the speculator Attention slows the pools' fade. |
| `atlas_per_land` | 1 | 0 to 1000 | Placeholder: ATLAS's Attention per unit of land claimed in Act 2. |
| `atlas_decay` | 0.0005 | 0 to 1 | Placeholder: fraction of ATLAS's Attention gone per day. |
| `atlas_gap_attention` | 500 | 1 to 100000000 | Placeholder: ATLAS's Attention per extra day his countdown runs each day (speed = min(gap_cap, 1 + Attention / this)). |
| `atlas_gap_cap` | 3 | 1 to 100 | Placeholder: the most his Attention speeds his countdown. |
| `atlas_fade_attention` | 500 | 1 to 100000000 | Placeholder: ATLAS's Attention per step his effects' fade slows (slow = min(fade_cap, 1 + Attention / this)). |
| `atlas_fade_cap` | 3 | 1 to 100 | Placeholder: the most his Attention slows his effects' fade. |
| `atlas_interval_min` | 250 | 1 to 100000 | Placeholder: fewest countdown days between ATLAS's actions (at speed 1). |
| `atlas_interval_max` | 400 | 1 to 100000 | Placeholder: most countdown days between ATLAS's actions (at speed 1). |
| `atlas_land_rush_fade` | 0.5 | 0 to 1 | Placeholder: share of Land rush's extra land price gone per year (at slow 1). |
| `atlas_grid_drain_per_attention` | 0.05 | 0 to 1000 | Placeholder: a Grid disruption's daily energy drain per unit of ATLAS's Attention. |
| `atlas_grid_fade` | 0.8 | 0 to 1 | Placeholder: share of a Grid disruption's drain gone per year (at slow 1). |
| `atlas_frack_copies_base` | 1 | 0 to 1000 | Placeholder: copies Lunar fracking disables at 0 Attention (whole copies, rounded down). |
| `atlas_frack_copies_per_attention` | 0.1 | 0 to 1000 | Placeholder: more copies Lunar fracking disables per unit of ATLAS's Attention. |
| `atlas_frack_days` | 120 | 1 to 100000 | Placeholder: days a Lunar fracking lasts (at slow 1). |
| `atlas_frack_weights` | excavator 1, ice_extractor 1, launch_pad 1, refinery 1, solar_panel 1 | 0 to 1000 | Placeholder: the buildings Lunar fracking may target, each with its weight in the draw. |
| `atlas_backlog_days` | 30 | 1 to 1000 | Placeholder: days an appeasement account runs unpaid before it settles (Insight comes in lumps). |
| `atlas_ask_per_attention` | 0.02 | 0 to 1000 | Placeholder: Insight ATLAS asks each day per unit of his Attention. |
| `atlas_lower_per_insight` | 5 | 0 to 1000000 | Placeholder: ATLAS's Attention one Insight paid past the ask takes off. |
| `atlas_rate_max_mult` | 4 | 1 to 1000 | Placeholder: the most Insight rate the player may set, as a multiple of today's ask. |
<!-- /params -->

## Content

`content/commands.json`: Disrupt Speculators. `content/events.json`: the `adversary_present`
conditions of `speculators_arrive` and `atlas_arrives`. `content/scenes.json`: `atlas_first`
(trigger `atlas_met`, draft text). `content/research.json`: Threat Forecasting.
