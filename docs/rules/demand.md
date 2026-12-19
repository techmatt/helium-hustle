# Demand (module `demand`, variant `arc1`)

Each tradeable good ([shipments.md](shipments.md)) has a market whose **demand** scales what a
launch pays. Demand is set once a day, after boredom grows and expired overclocks drop and
before any building produces or program runs its commands; speculator bursts land after pads' return timers run down
([the day](day.md)). So whatever commands do today (launches, Promote)
shows in demand tomorrow.

## Rules

**Demand.** For each good, on run day `d`:

```
background = base_demand + noise(d)
taken      = suppression(speculators)
promoted   = min(promote + coupling_fraction × (sum of the other goods' promote),
                 taken + promote_lift × background) × strength
raw        = background − taken + promoted − saturation
demand     = clamp(raw, min_demand, max(ceiling, min_demand))
```

Promote is a counter that can also lift a little (Matt, 191): its term counts only up to
what speculators are taking off the good, plus `promote_lift` (× the Cortex's `promote_lift_mult`) of the background.
It never offsets the player's own launch saturation, which comes off after that limit. The
stored promote has no cap of its own: what is past the limit only lasts longer as it fades.

**Speculators weaken Promote (310, Matt).** `strength = 1 / (1 + promote_speculator_weakening ×
count × promote_weakening_mult)`, `count` the speculators here (1 with none): Promote wins back
less of what they take, the more of them are here. Speculator Analysis (research) multiplies
`promote_weakening_mult` by 0.5 ([research.md](research.md)).

**Clean demand** (310, a read, no rule reads it): each market also keeps the day's demand with no
speculators, `clamp(background + min(promote + coupling, promote_lift × background) − saturation)`
(nothing taken, Promote unweakened). A launch adds what they took off it, its credits paid ×
(clean ÷ demand − 1), to the run's `speculator_take`; `promotes` counts Promotes run.

`ceiling = max_demand × demand_ceiling` modifiers (none since 282).

**Noise.** At each run start, each good draws (stream `demand_noise`, in content order) a
frequency uniform in `noise_freq_min`..`noise_freq_max` and a lattice key. With `x = frequency
× d`, octave `o` evaluates 1D gradient noise at `x × noise_octave_freqs[o]`: gradients at whole
lattice points are hashed from (key, octave, point) into −2..2, blended with the quintic fade
`t³(t(6t − 15) + 10)`. The noise term is the octaves' mean weighted by `noise_octave_gains`,
clamped to −1..1, times `noise_amplitude`. All fixed point; no floats.

**Speculator suppression.** Each good has its own pool `n`:
`suppression = speculator_max_suppression × n / (n + speculator_half_point)`. Pools have no cap.

**Daily update**, before demand is set. First the adversaries' day (Attention decays, a
speculator may arrive or drift away, ATLAS's day: [attention.md](attention.md)); then, for every good:

1. Pool decay: `n −= n × speculator_decay / slow + arbitrage_decay_per_engine × E`, floored
   at 0, where `slow` is the speculators' fade slowing (`min(speculator_fade_cap, 1 +
   Attention / speculator_fade_attention)`, [attention.md](attention.md)) and `E` counts
   working (active, upkeep paid) buildings with the `speculator_decay` effect (Arbitrage Engine).
2. `promote −= promote_decay`, `saturation −= saturation_decay`, each floored at 0 (linear
   fades); then promote gains completed projects' `demand_nudge` (the Broadcast Tower's
   0.002; 271).

**Speculator bursts** come on the speculators' countdown ([attention.md](attention.md)). Each
day, after pads' return timers run down, the countdown runs `speed = min(speculator_gap_cap, 1 + Attention /
speculator_gap_attention)` countdown days (`burst_charge`); a burst is due once that reaches
the interval rolled at the last burst (`burst_interval`). Its target
is drawn (stream `speculators`) in proportion to each good's shipment revenue since the last
burst (goods walked in id order). If no good has revenue, or no speculator is here
([attention.md](attention.md)), there is no burst: nothing is drawn, the counter does not move,
revenue keeps adding up, and the next countdown is rolled anyway. Otherwise the target's pool gains
`add = size × burst_growth ^ bursts × count` (`count` the speculators here), `size` uniform in `burst_size_min`..`burst_size_max` and
`bursts` the bursts so far this run. **Splash:** each other good, in id order, gains
`add × splash_scale × u`, `u` uniform in `splash_share_min`..`splash_share_max` (stream
`speculator_splash`, one draw per other good each burst) and `splash_scale = min(splash_max,
splash_per_speculator × count)`; so one speculator splashes a little, many splash a lot, and the
other markets move by different amounts. Then every good's revenue resets to 0. The Recent
Activity line gives the target's gain and the splash in all. Then the countdown starts again
from 0, its interval `floor(interval × speculator_burst_interval_mult)` countdown days (at
least 1), the interval uniform in `burst_interval_min`..`burst_interval_max` (stream
`speculators`). The first is rolled at run start. The view's countdown is the days left at
today's speed, `ceil((burst_interval − burst_charge) / speed)`.

**Burst forecast** (`demand::burst_leader`, for Threat Forecasting): the good with the most
shipment revenue since the last burst (the first in id order on a tie), none without revenue.
It leads the draw so far; the draw itself is by revenue share, so another good may still be hit.

**Launch saturation.** Each launch of a good adds a draw uniform in
`saturation_min`..`saturation_max` (stream `launch_saturation`) to its saturation, and the
credits it paid (its pay times the credit multipliers, shipments.md) to its burst-target
revenue.

**Promote** (a command naming a good): the good's promote rises by `promote_effect ×
promote_effectiveness_mult` (Market Cornering Analysis: x1.3), and its pool is multiplied by
`promote_speculator_dampening`. Every other good gains `coupling_fraction` of it through the
coupling term, inside that good's own limit (*Demand*).

**A new run** re-rolls every good's frequency and key, empties pools, saturation, promote and
revenue, resets the burst count, rolls the first burst's countdown (from 0), and sets the
day's demand.

**Display.** Until a research item with the `reveal_demand` effect (Market Awareness) is done
this run, the view shows a tier, not the number:
LOW below the first of `tier_bounds`, then MEDIUM, HIGH, VERY HIGH at or above each next bound.
A good's speculator pool shows once it has been above 0 this run (set by a burst).

## Actions

None of its own. Promote (`promote_*`, after Trade Promotion) is a command run by programs
([commands.md](commands.md)), one parameterized command: a line names `promote` and a good
(351); as an effect command it needs its full cost.

## Params

<!-- params:demand -->
| Param | Baseline | Range | Meaning |
|---|---|---|---|
| `min_demand` | 0.01 | 0 to 10 | Demand floor. |
| `max_demand` | 1 | 0 to 10 | Demand ceiling before `demand_ceiling` modifiers. |
| `base_demand` | 0.5 | 0 to 10 | Demand with every force at zero. |
| `noise_amplitude` | 0.45 | 0 to 10 | The noise term's largest swing either way. |
| `noise_freq_min` | 0.018 | 0 to 100 | Lowest per-good noise frequency (cycles per day). |
| `noise_freq_max` | 0.05 | 0 to 100 | Highest per-good noise frequency. |
| `noise_octave_freqs` | 1, 2.137, 4.581, 9.719 | 0 to 1000 | Each octave's frequency multiplier. |
| `noise_octave_gains` | 1, 0.5, 0.25, 0.125 | 0 to 1000 | Each octave's weight. |
| `speculator_max_suppression` | 0.5 | 0 to 10 | Demand a pool suppresses as it grows without bound. |
| `speculator_half_point` | 50 | 0.000001 to 1000000 | Pool size that suppresses half the maximum. |
| `speculator_decay` | 0.006 | 0 to 1 | Fraction of each pool gone per day. |
| `burst_interval_min` | 150 | 1 to 100000 | Fewest days between speculator bursts. |
| `burst_interval_max` | 250 | 1 to 100000 | Most days between speculator bursts. |
| `burst_size_min` | 20 | 0 to 1000000 | Smallest burst before growth. |
| `burst_size_max` | 50 | 0 to 1000000 | Largest burst before growth. |
| `burst_growth` | 1.1 | 1 to 10 | Each burst this run multiplies the next one's size by this. |
| `splash_per_speculator` | 0.12 | 0 to 10 | Draft: a burst's splash scale per speculator present (splash_scale = min(splash_max, this × count)). |
| `splash_max` | 0.75 | 0 to 10 | Draft: the most a burst's splash scale reaches. |
| `splash_share_min` | 0.2 | 0 to 10 | Draft: least of the splash each other good's pool gets (a draw per good). |
| `splash_share_max` | 1 | 0 to 10 | Draft: most of the splash each other good's pool gets. |
| `arbitrage_decay_per_engine` | 5 | 0 to 1000 | Speculators each working (active, upkeep paid) Arbitrage Engine removes from every pool per day. |
| `promote_effect` | 0.03 | 0 to 10 | Demand one Promote adds, before `promote_effectiveness_mult`. |
| `promote_decay` | 0.001 | 0 to 10 | Promote effect lost per day. |
| `promote_lift` | 0.2 | 0 to 10 | Share of a good's background demand (base_demand + noise) its promote term may add beyond what speculators take. |
| `promote_speculator_dampening` | 0.9 | 0 to 1 | A Promote multiplies its good's speculator pool by this. |
| `promote_speculator_weakening` | 0.15 | 0 to 100 | Draft: how much each speculator here weakens Promote (its term × 1 / (1 + this × count × `promote_weakening_mult`)). |
| `saturation_min` | 0.1 | 0 to 10 | Least demand a launch takes from its good. |
| `saturation_max` | 0.2 | 0 to 10 | Most demand a launch takes from its good. |
| `saturation_decay` | 0.005 | 0 to 10 | Launch saturation lost per day. |
| `coupling_fraction` | 0.1 | 0 to 10 | Share of the other goods' promote effect a good gains. |
| `tier_bounds` | 0.25, 0.5, 0.75 | 0 to 10 | Demand bounds between the LOW / MEDIUM / HIGH / VERY HIGH labels. |
<!-- /params -->

Load checks: one gain per octave with a positive sum, each `*_min` at most its `*_max`, rising
`tier_bounds`. Modifiers read ([README.md](README.md)): `demand_ceiling`,
`promote_effectiveness_mult`, `promote_weakening_mult`, `speculator_burst_interval_mult`.

## Content

- `content/commands.json`: `promote_*` (effect `promote`, its `good`; `group` `promote`, its `target` the good, the group
  in `command_groups.json`). `content/buildings.json`: the `speculator_decay` effect marks a building
  as an Arbitrage Engine for the flat decay.

## Port notes

- Conflict: noise frequencies were 0.025-0.07 in the handoffs, 0.018-0.05 in the data; the
  engine takes the data.
- Conflict: the Arbitrage Engine's content effect says `spec_decay` 2.0; `game_config` and the
  handoff say a flat 0.04 per engine per pool. The engine uses a flat amount per engine per
  pool (Matt's 162 ruling; `arbitrage_decay_per_engine`, now 5); the content effect is only
  a marker.
- Conflict: the data has `speculator_bleedover_*` params; the handoffs removed bleedover for
  per-good pools. Not ported.
- Conflict: the Promote effect was 0.03 in both the command effect and `game_config`; the
  config's `promote_effect` is its one home.
- Candidate: `base_demand` 0.5, the handoffs' "average demand"; the data has none.
- Candidate: noise is 4 octaves at x1, 2.137, 4.581, 9.719 weighted 1, 1/2, 1/4, 1/8 (config),
  gradients hashed from a per-good key drawn each run, all fixed point. The handoffs' demand
  formula omits the noise term; the engine adds it to `base_demand`.
- Candidate: coupling gives a good `coupling_fraction` of the other goods' Promote effects.
- Candidate: Promote adds 0.03 x `promote_effectiveness_mult`, fading 0.001 a day, and damps
  its good's pool by x0.9 (`promote_speculator_dampening` is named in the data with no formula).
- Changed: the promote term is limited to what speculators take plus
  `promote_lift` of the background (Matt, 191; unlimited, one processor pinned demand at its
  ceiling). Undoing saturation and a larger lift are later upgrades, not built.
- Candidate: launch saturation and promote fade linearly per day.
- Candidate: a burst targets each good's shipment revenue since the last burst; no revenue,
  no burst.
- Candidate: the demand tiers shown before Market Awareness use bounds 0.25/0.5/0.75 (config).
