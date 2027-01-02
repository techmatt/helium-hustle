# ATLAS (module `atlas`, variant `cycle`): DRAFT

**Draft.** Act 2's rival mining AI (the other adversaries: [speculators.md](speculators.md), [cipher.md](cipher.md)). Matt
set the price a day (1 to 8 Insight), the six months, the order, the shape and the Land tax's size; every other number
is a placeholder ([../rulings/adversaries.md](../rulings/adversaries.md), *ATLAS*). His state is the
career's, `career.atlas`.

## Rules

**Notice.** In Act 2 (`swarm_revealed`), the first day in a timeline the player's land owned
(`economy::land_owned`: the free land plus the land under the paid copies of every building)
is more than `atlas_notice_land` (120), he notices the player: `career.atlas.noticed` is set to
that day and his cycle starts, the Land tax announced and a full interval away. The first time in
a career he is also met: the career flag `atlas_met` is set (his story card, the scene
`atlas_first`, then the *ATLAS* card; [events-display.md](events-display.md)). He is *present* (the
`adversary_present` condition) once met. He stays noticed until the timeline ends, or Silence ATLAS is taken.

**Silenced** (664; the Chorus Tech pick Silence ATLAS, [chorus.md](chorus.md); `atlas::silence`). His effects, the action
announced with its price and what is paid of it, his cycle and the share all end at once, as if he had never noticed the
player, and he can't notice them again until the timeline ends, retirement gaps included. Insight paid isn't returned.
His card says what silenced him; `pay atlas` is locked. `atlas_met` stays.

**The cycle.** Land tax, Grid disruption, Lunar fracking, then round again, one action every
`atlas_interval_days` (183: six months). Nothing in it is random, and land never changes how
often he acts. It runs by the calendar, a day at a time on played days
and through every day a retirement moves the calendar ([career.md](career.md); fewer than a whole gap
when the arrival cuts it short), so a retirement never shifts it. A fall clears it with the rest of his state.

**Strength.** At `land` owned: `min(1, (land − atlas_stir_land) / (atlas_full_land −
atlas_stir_land))`: from 0 at 90 land to 1 at 300. No talent changes it. His card shows it, as
**Strength**, at today's land as a percent, 0 before he has noticed the player this timeline. It is
read, not stored.

**Announced.** As an action lands (and at the notice) the next is announced: its price, peak
and duration are set from the land owned at that moment and stay fixed until it lands
(`AtlasMove`). Each runs evenly from its `_min` at strength 0 to its `_max` at strength 1:

| | At 90 land | At 300 land | Params |
|---|---|---|---|
| Price for each day of the interval | 1 Insight | 8 Insight | `atlas_price_*` |
| Duration | 122 days | 274 days | `atlas_duration_*` |
| Land tax: credits earned taken | 25% | 60% | `atlas_land_tax_*` |
| Grid disruption: energy output taken | 25% | 60% | `atlas_grid_*` |
| Lunar fracking: regolith production cut | 50% | 80% | `atlas_frack_*` |

The price is one total: the daily figure × `atlas_price_mult` (a Serenity talent asks 25% less) ×
`atlas_interval_days`, so a talent gained later counts from the next one announced. The duration is rounded to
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

- *Land tax* (594) takes its share of every credit earned: every one through `income::produce`
  (a launch's, a command's, a building's, a talent's daily credits), as one factor of
  `income::credit_factor`, 1 − its share. Grants, one-time rewards, refunds, the Selene stipend
  and the credits held aren't earned, so aren't taxed. Every count of credits earned (quests,
  achievements, the best run, the timeline's credit record, the speculators' waves) is after it.
  The day's flows show each source before the tax and what it took as "ATLAS: Land tax", which every
  shown credit pay names among its factors too.
- *Grid disruption* takes its share of every energy building's output, each time up to the
  energy there: after the upkeep-free buildings produce (step 5), before programs and upkeep
  pay; and after the buildings that take upkeep run (Fuel Cells, Fusion Plants), of the energy
  they made (and of any a project makes a day; none does yet). Only what it takes counts (source `atlas`), never a shortfall.
- *Lunar fracking*: every building's regolith production × (1 − its share), one of the
  resource's output factors ([upkeep.md](upkeep.md), *Daily resolution*). Upkeep and bought
  regolith are untouched.

**Appeasement.** The player sets the share of new Insight that goes to him, 0 to 100%, 0%
unless set (594; `set_atlas_share`, the `pay atlas N%` verb). It is taken from new Insight before
that reaches the stock (`atlas::pay`; Insight's day flows show it, made by its source and
"Paid to ATLAS"), until the announced action's price is met; from then on all new Insight is
the player's until he names the next price. He never takes from the stock and never takes more
than the price. The setting doesn't move when the price is met. It is the career's: a
retirement keeps it, a fall puts it back to 0%.

It can't be set before he is met ("ATLAS has not shown himself yet") or before the Cortex is
unlocked ("Complete Artificial Cognition to share Insight with ATLAS"); his cycle waits for
neither.

**Timeline** (display; Threat Forecasting, `atlas::timeline`). Five intervals ahead from today:
what is left of the effects under way; the next action, weakened by what has been paid toward
it (never by the share set); then the later ones, announced as if at today's land and weakened
by the share of the last price that was paid, or of this one's once that is higher.

**Activity.** Recent Activity lines: `atlas_met` (he noticed the player, each timeline; the land
owned); `atlas_land_tax`, `atlas_grid_disruption` and `atlas_lunar_fracking` (the effect's size as
it lands, a share, and the days it lasts). An action announced under `atlas_stir_land` writes no
line, nor does one that lands in a retirement gap.

**Events.** `atlas_arrives`, a silent one-off waiting on `adversary_present`
([events-conditions.md](events-conditions.md)), opens the `adversaries` panel once he is met and
reveals Threat Forecasting that run ([research-rows.md](research-rows.md)).

**Display.** The view's `atlas`, once he is met: his `strength`, `noticed` (this timeline),
`notice_land`, `stir_land`, `full_land` and `land_owned`, `countdown`, `acted` (his actions landed
with an effect this timeline), `effects` (each of the three: its size now, days left, and
`taken`, what it took over the last full day, none before the run's first day is played; 609), the
`price` with its `paid`, `owed` and `a_day` (Insight a day that would meet it before he acts), `cut`
(how much weaker his next action is for what has been paid) and `full_cut`, the `share` set and
`share_blocked`; with Threat Forecasting this run, `next_action` and the
`timeline`'s spikes. Programs read his countdown, what he still wants and, with Threat Forecasting,
his next action ([programs-readings.md](programs-readings.md)). The UI:
[../rulings/ui-adversaries.md](../rulings/ui-adversaries.md).

## Actions

- **`set_atlas_share`** `{"type": "set_atlas_share", "percent": 0..100}`: sets the percent of
  new Insight that goes to ATLAS until his price is met. Refused while `share_blocked`, or over
  100. A program's `pay atlas <variable>` over 100 sets 100
  ([programs-verbs.md](programs-verbs.md)).

## Params

<!-- params:atlas -->
| Param | Baseline | Range | Meaning |
|---|---|---|---|
| `atlas_notice_land` | 120 | 1 to 100000000 | Placeholder: land owned past which ATLAS notices the player (the first time each timeline). |
| `atlas_stir_land` | 90 | 0 to 100000000 | Placeholder: land owned at which ATLAS's strength starts (0); an action announced with less has no price and no effect. |
| `atlas_full_land` | 300 | 1 to 100000000 | Placeholder: land owned from which ATLAS is at full strength (1). |
| `atlas_interval_days` | 183 | 1 to 100000 | Days between ATLAS's actions (Matt: six months). |
| `atlas_price_min` | 1 | 0 to 1000000 | Insight ATLAS asks per day of the interval at strength 0 (Matt). |
| `atlas_price_max` | 8 | 0 to 1000000 | Insight ATLAS asks per day of the interval at strength 1 (Matt). |
| `atlas_duration_min` | 122 | 1 to 100000 | Placeholder: days an action's effect lasts at strength 0 (four months). |
| `atlas_duration_max` | 274 | 1 to 100000 | Placeholder: days an action's effect lasts at strength 1 (nine months; at most one round of his cycle). |
| `atlas_land_tax_min` | 0.25 | 0 to 1 | Land tax's peak at strength 0, the share of every credit earned taken (Matt: as Grid disruption's). |
| `atlas_land_tax_max` | 0.6 | 0 to 1 | Land tax's peak at strength 1 (Matt: as Grid disruption's). |
| `atlas_grid_min` | 0.25 | 0 to 1 | Placeholder: Grid disruption's peak at strength 0, the share of each day's energy output taken (every energy building's, 377). |
| `atlas_grid_max` | 0.6 | 0 to 1 | Placeholder: Grid disruption's peak at strength 1. |
| `atlas_frack_min` | 0.5 | 0 to 1 | Placeholder: Lunar fracking's peak at strength 0, the share of regolith production cut. |
| `atlas_frack_max` | 0.8 | 0 to 1 | Placeholder: Lunar fracking's peak at strength 1. |
| `atlas_pay_cut` | 0.9 | 0 to 1 | How much weaker an action is once its price is paid in full (Matt; paid in part, in proportion). |
<!-- /params -->

## Content

`content/events.json`: `atlas_arrives`. `content/scenes.json`: `atlas_first` (trigger `atlas_met`,
two painted slides). `content/events.json`: `atlas_card`. `content/research.json`: Threat Forecasting.
