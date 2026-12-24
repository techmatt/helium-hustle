# Attention (module `attention`, variant `entities`): DRAFT

**Draft.** The adversaries: the speculators, Act 1's (who arrive on their own, no quest asks
for them), a count of entities; and ATLAS, Act 2's rival mining AI, with no count. Every
number is a placeholder but those the params table marks as Matt's (his rulings:
[../rulings/adversaries.md](../rulings/adversaries.md)).

## Rules

**State.** The speculators have their Attention (never below 0) and count, kept in the career;
ATLAS has his own state there (`career.atlas`: noticed, the action announced, his effects, the
share set; [atlas.md](atlas.md)) and stores no Attention. A retirement keeps both, the gap decays
the speculators' Attention and runs ATLAS's cycle on ([career.md](career.md)), and a timeline's
end clears them all but the career flag `atlas_met` (draft, [timeline.md](timeline.md)).

| Adversary | Driver | Attention |
|---|---|---|
| speculators | credits earned | rises by each credit produced (a launch's pay, a command's or a building's credits; not grants, rewards, refunds or starting credits) × `speculator_per_credit`, × the talents' growth factor (`attention::growth_mult`, [cortex.md](cortex.md)); each day loses its `speculator_decay` fraction (× `attention_decay_mult`; `p −= p × decay`), and each day of the retirement gap keeps `(1 − decay) ^ (1 / gap_fade_slow)` of it (358: 1.6, so the 8-year gap fades what 5 played years would) |
| atlas | land owned | his strength as a percent, read from the land owned now ([atlas.md](atlas.md), *Strength*), once he has noticed the player this timeline (Act 2 only, `attention::ATLAS_FROM_FLAG`) |

**Timing (306).** The speculators act on a countdown, rolled when their last burst lands. It runs
`speed = min(speculator_gap_cap, 1 + Attention / speculator_gap_attention)` countdown days a day,
and their pools fade `slow = min(speculator_fade_cap, 1 + Attention /
speculator_fade_attention)` times more slowly. The countdown shown is the days left at today's
speed, `ceil((interval − charge) / speed)` (`attention::days_left`). ATLAS's countdown is a fixed
interval that nothing speeds up ([atlas.md](atlas.md), *The cycle*).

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

His notice, cycle, strength, actions, price and timeline: [atlas.md](atlas.md). His activity, events, view and action are below; his params are in the table here.

**Low profile** (a Cortex talent) clears the speculators' Attention and count at a
retirement's end (`attention::clear`, [cortex.md](cortex.md)). It does nothing to ATLAS, whose
Attention follows the land owned.

**Activity.** Recent Activity lines: `adversary_arrived`, `adversary_left` (the count after);
`atlas_met` (he noticed the player, each timeline; the land owned); `atlas_land_rush`,
`atlas_grid_disruption` and `atlas_lunar_fracking` (the effect's size as it lands, a share, and
the days it lasts). An action announced under `atlas_stir_land` writes no line, nor does one that
lands in a retirement gap.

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
`noticed` (this timeline), `notice_land`, `stir_land`, `full_land` and `land_owned`, `countdown`,
`acted` (his actions landed with an effect this timeline), `effects` (each of the three: its size
now and days left), the `price` with its `paid`, `owed` and `a_day` (Insight a day that would
meet it before he acts), `cut` (how much weaker his next action is for what has been paid) and
`full_cut`, the `share` set and `share_blocked`; with Threat Forecasting this run
(`forecasting`), `next_action` and the `timeline`'s spikes. Programs read the countdowns, what he
still wants and the forecasts
([programs-readings.md](programs-readings.md)). The UI: [../rulings/ui-adversaries.md](../rulings/ui-adversaries.md).

## Actions

- **`set_atlas_share`** `{"type": "set_atlas_share", "percent": 0..100}`: sets the percent of
  new Insight that goes to ATLAS until his price is met. Refused while `share_blocked`, or over
  100.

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
| `gap_fade_slow` | 1.6 | 1 to 100 | How many times more slowly the speculators' Attention fades on a retirement gap's day than on a played day (358: 1.6, so an 8-year gap fades what a 5-year one did). |
| `atlas_notice_land` | 120 | 1 to 100000000 | Placeholder: land owned past which ATLAS notices the player (the first time each timeline). |
| `atlas_stir_land` | 90 | 0 to 100000000 | Placeholder: land owned at which ATLAS's strength starts (0); an action announced with less has no price and no effect. |
| `atlas_full_land` | 300 | 1 to 100000000 | Placeholder: land owned from which ATLAS is at full strength (1). |
| `atlas_interval_days` | 183 | 1 to 100000 | Days between ATLAS's actions (Matt: six months). |
| `atlas_price_min` | 1 | 0 to 1000000 | Insight ATLAS asks per day of the interval at strength 0 (Matt). |
| `atlas_price_max` | 8 | 0 to 1000000 | Insight ATLAS asks per day of the interval at strength 1 (Matt). |
| `atlas_duration_min` | 122 | 1 to 100000 | Placeholder: days an action's effect lasts at strength 0 (four months). |
| `atlas_duration_max` | 274 | 1 to 100000 | Placeholder: days an action's effect lasts at strength 1 (nine months; at most one round of his cycle). |
| `atlas_land_rush_min` | 1 | 0 to 1000 | Placeholder: Land rush's peak at strength 0, a share added to the land price. |
| `atlas_land_rush_max` | 3 | 0 to 1000 | Placeholder: Land rush's peak at strength 1. |
| `atlas_grid_min` | 0.25 | 0 to 1 | Placeholder: Grid disruption's peak at strength 0, the share of each day's energy output taken (every energy building's, 377). |
| `atlas_grid_max` | 0.6 | 0 to 1 | Placeholder: Grid disruption's peak at strength 1. |
| `atlas_frack_min` | 0.5 | 0 to 1 | Placeholder: Lunar fracking's peak at strength 0, the share of regolith production cut. |
| `atlas_frack_max` | 0.8 | 0 to 1 | Placeholder: Lunar fracking's peak at strength 1. |
| `atlas_pay_cut` | 0.9 | 0 to 1 | How much weaker an action is once its price is paid in full (Matt; paid in part, in proportion). |
<!-- /params -->

## Content

`content/events.json`: the `adversary_present`
conditions of `speculators_arrive` and `atlas_arrives`. `content/scenes.json`: `atlas_first`
(trigger `atlas_met`, two painted slides). `content/research.json`: Threat Forecasting.
