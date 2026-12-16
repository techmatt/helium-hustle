# Attention (module `attention`, variant `entities`): DRAFT

**Draft.** The adversaries: the speculators, Act 1's (who arrive on their own, no quest asks
for them), a count of entities; and ATLAS, Act 2's rival mining AI, with no count. Every
number is a placeholder (Matt's rulings: [../rulings/adversaries.md](../rulings/adversaries.md)).

## Rules

**State.** Each adversary, `speculators` and `atlas` (fixed ids in code), has its Attention
(never below 0) and a count (the speculators'; ATLAS's stays 0), kept in the career;
ATLAS's own state (`career.atlas`, *ATLAS*) is too. A retirement keeps them, the gap decays
the speculators' Attention ([career.md](career.md)), and a timeline's end clears them all but
the career flag `atlas_met` (draft, [timeline.md](timeline.md)).

| Adversary | Driver | Attention |
|---|---|---|
| speculators | credits earned | rises by each credit produced (a launch's pay, a command's or a building's credits; not grants, rewards, refunds or starting credits) × `speculator_per_credit`, × the talents' growth factor (`attention::growth_mult`, [cortex.md](cortex.md)); each day loses its `speculator_decay` fraction (× `attention_decay_mult`; `p −= p × decay`), and each day of the retirement gap keeps `(1 − decay) ^ (1 / gap_fade_slow)` of it (358: 1.6, so the 8-year gap fades what 5 played years would) |
| atlas | land owned (307) | set each day from his strength (*ATLAS*): the land owned past a share of his notice mark, once he has noticed the player this timeline (Act 2 only, `attention::ATLAS_FROM_FLAG`), less the calm the player's Insight bought; no decay |

**Timing (306).** Every adversary acts on a countdown, rolled when its last action lands.
The countdown runs `speed = min(*_gap_cap, 1 + Attention / *_gap_attention)` countdown days a
day, and its effects fade `slow = min(*_fade_cap, 1 + Attention / *_fade_attention)` times
more slowly (`*` is `speculator` or `atlas`). The countdown shown is the days left at today's
speed, `ceil((interval − charge) / speed)` (`attention::days_left`).

### Speculators

**Marks.** The `n`-th speculator's mark is `speculator_first × n^speculator_mark_power`: the
Attention at which it can arrive (310: a power, not 155's geometric step, so the count keeps
growing with credits earned and holding them takes ever more Arbitrage Engines).

**The day.** Each day, before demand is set ([the day](day.md), step 4, inside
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

**Counters** ([demand.md](demand.md)): Arbitrage Engines drain every pool a flat amount a day,
each the same; Promote wins back demand on its good, less the more speculators are here
(Speculator Analysis softens that). No counter removes a speculator (310 removed Disrupt
Speculators): the count follows the Attention alone.

### ATLAS

His notice, strength, actions and appeasement (307): [atlas.md](atlas.md). His state, activity, events and view are below; his params are in the table here.

**Low profile** (a Cortex talent) clears every adversary's Attention and count at a
retirement's end (`attention::clear`, [cortex.md](cortex.md)); ATLAS's effects, countdown and
rate stay, and his Attention is set again from the land owned the next day.

**Activity.** Recent Activity lines: `adversary_arrived`, `adversary_left` (the count after);
`atlas_met` (he noticed the player, each timeline; the land owned); `atlas_land_rush` (the price added, his
extra in all); `atlas_grid_disruption` (the share added, in all); `atlas_lunar_fracking` (the
building, its days at the day's slowing, as his card shows them, the copies). An action that
changes nothing (Attention 0; no copies of its target running) writes no line (322).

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
`noticed` (this timeline), `notice_land` (the mark, shown to the player), `land_owned`, his
`strength` (as his day set the Attention and ask: the ask over `atlas_ask_per_attention`) and
`calm`, `countdown`, with Threat Forecasting his next action and target, `acted`, his effects
(`land_rush`, `grid_drain`, each fracking's building, copies it holds off now and days left), the ask, the rate
in force, the set rate, the most allowed, the open account's `paid` and
`owed`, the last settled account (`settled`: days, asked, paid, the calm it set) and their
sum this timeline (`tally`, the last calm), and
`rate_blocked`. Programs read the countdowns, the ask and the forecasts
([programs-readings.md](programs-readings.md)). The UI: [../rulings/ui-adversaries.md](../rulings/ui-adversaries.md).

## Actions

- **`set_atlas_rate`** `{"type": "set_atlas_rate", "rate": <Fx>?}`: sets ATLAS's daily
  Insight rate; with no `rate`, it follows the ask. Refused while `rate_blocked`, or for a rate
  below 0 or over the most allowed.

## Params

<!-- params:attention -->
| Param | Baseline | Range | Meaning |
|---|---|---|---|
| `speculator_per_credit` | 0.2 | 0 to 1000 | Draft: speculator Attention per credit earned. |
| `speculator_decay` | 0.002 | 0 to 1 | Draft: fraction of the speculator Attention gone per day. |
| `speculator_first` | 500 | 1 to 100000000 | Draft: speculator Attention the first speculator needs (its mark). |
| `speculator_mark_power` | 1.5 | 0.1 to 10 | Draft: the n-th speculator's mark is first × n^this (310: 1 makes the count grow in step with the Attention). |
| `speculator_arrive` | 0.5 | 0 to 1000 | Draft: daily odds of a new speculator per unit of Attention past its mark, as a fraction of the mark. |
| `speculator_drift` | 0.5 | 0 to 1000 | Draft: daily odds a speculator drifts away per unit of Attention below the last one's mark, as a fraction of the mark. |
| `speculator_gap_attention` | 5000 | 1 to 100000000 | Draft: speculator Attention that runs the burst countdown one day faster per day (speed = min(gap_cap, 1 + Attention / this)). |
| `speculator_gap_cap` | 2 | 1 to 100 | Draft: the most the speculator Attention speeds the burst countdown. |
| `speculator_fade_attention` | 5000 | 1 to 100000000 | Draft: speculator Attention that halves how fast pools fade, then a third... (slow = min(fade_cap, 1 + Attention / this)). |
| `speculator_fade_cap` | 2 | 1 to 100 | Draft: the most the speculator Attention slows the pools' fade. |
| `gap_fade_slow` | 1.6 | 1 to 100 | How many times more slowly the speculators' Attention and ATLAS's effects fade on a retirement gap's day than on a played day (358: 1.6, so an 8-year gap fades what a 5-year one did). |
| `atlas_notice_land` | 120 | 1 to 100000000 | Placeholder: land owned past which ATLAS notices the player (the first time each timeline). |
| `atlas_wake_share` | 0.5 | 0 to 1 | Placeholder: share of the notice land past which ATLAS's strength starts once he has noticed. |
| `atlas_attention_scale` | 100 | 0 to 1000000 | Placeholder: ATLAS's Attention per notice land's worth of land owned past the wake share of it. |
| `atlas_gap_attention` | 20 | 1 to 100000000 | Placeholder: ATLAS's Attention per extra day his countdown runs each day (speed = min(gap_cap, 1 + Attention / this)). |
| `atlas_gap_cap` | 3 | 1 to 100 | Placeholder: the most his Attention speeds his countdown. |
| `atlas_fade_attention` | 20 | 1 to 100000000 | Placeholder: ATLAS's Attention per step his effects' fade slows (slow = min(fade_cap, 1 + Attention / this)). |
| `atlas_fade_cap` | 3 | 1 to 100 | Placeholder: the most his Attention slows his effects' fade. |
| `atlas_interval_min` | 150 | 1 to 100000 | Placeholder: fewest countdown days between ATLAS's actions (at speed 1). |
| `atlas_interval_max` | 250 | 1 to 100000 | Placeholder: most countdown days between ATLAS's actions (at speed 1). |
| `atlas_land_rush_per_attention` | 0.06 | 0 to 1000 | Placeholder: Land rush's extra land price per unit of ATLAS's Attention, as a multiple of the last land price paid. |
| `atlas_land_rush_fade` | 0.2 | 0 to 1 | Placeholder: share of Land rush's extra land price gone per year (at slow 1). |
| `atlas_grid_drain_per_attention` | 0.03 | 0 to 1 | Placeholder: share of each day's energy output (every energy building's, 377) a Grid disruption adds to the drain, per unit of ATLAS's Attention. |
| `atlas_grid_drain_max` | 0.8 | 0 to 1 | Placeholder: the most share of each day's energy output his drains take together. |
| `atlas_grid_fade` | 0.1 | 0 to 1 | Placeholder: share of a Grid disruption's drain gone per year (at slow 1). |
| `atlas_frack_share_per_attention` | 0.03 | 0 to 1 | Placeholder: share of the target's running copies a Lunar fracking holds off, per unit of ATLAS's Attention (rounded up). |
| `atlas_frack_share_max` | 0.8 | 0 to 1 | Placeholder: the most share of the target's running copies one Lunar fracking holds off. |
| `atlas_frack_days` | 3000 | 1 to 100000 | Placeholder: days a Lunar fracking lasts (at slow 1). |
| `atlas_frack_weights` | excavator 1, ice_extractor 1, launch_pad 1, refinery 1, solar_panel 1 | 0 to 1000 | Placeholder: the buildings Lunar fracking may target, each with its weight in the draw. |
| `atlas_backlog_days` | 30 | 1 to 1000 | Placeholder: days an appeasement account runs unpaid before it settles (Insight comes in lumps). |
| `atlas_ask_per_attention` | 0.01 | 0 to 1000 | Placeholder: Insight ATLAS asks each day per unit of his Attention. |
| `atlas_calm_per_ask` | 0.9 | 0 to 100 | Placeholder: calm (the share of ATLAS's strength held off) bought per share of his asks paid. |
| `atlas_calm_max` | 1 | 0 to 1 | Placeholder: the most calm Insight buys. |
| `atlas_rate_max_mult` | 4 | 1 to 1000 | Placeholder: the most Insight rate the player may set, as a multiple of today's ask. |
<!-- /params -->

## Content

`content/events.json`: the `adversary_present`
conditions of `speculators_arrive` and `atlas_arrives`. `content/scenes.json`: `atlas_first`
(trigger `atlas_met`, two painted slides). `content/research.json`: Threat Forecasting.
