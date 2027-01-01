# Demand (module `demand`, variant `level`)

Each tradeable good ([shipments.md](shipments.md)) has a market whose **demand** scales what a
launch pays. The market keeps one number of its own, its **demand level**: launching the good
lowers it, Promote raises it, and it drifts back to its resting level. The speculators on the
market are [speculators.md](speculators.md)'s.

## Rules

**Demand.** For each good:

```
demand = clamp(level × swing × kept, min_demand, max_demand)
kept   = 1 / (1 + crowd / crowd_half)
```

`crowd` is the speculators on the good's market. Demand is set each morning and again whenever
one of its parts changes (`demand::set`): at once after each launch and each Promote, and when a
wave lands. So a second launch of a good the same day pays less than the first.

**The level**, 0 to `promote_level_max`. Only Promote takes it past 1 (586). Demand is the level
times the swing, so a high swing can also lift a level under 1 past 100%, up to `max_demand`:

- **The morning** ([the day](day.md), step 4, after the crowds thin): `level += (rest_level −
  level) × level_drift`, then completed projects' `demand_nudge` is added (the Broadcast
  Tower's: the same as a higher `rest_level`, [earth_tech_rows.md](earth_tech_rows.md)); a nudge never lifts a level past 1, nor lowers one above it.
- **A launch** of the good, after it is paid: `level ×= launch_level_mult`. The Mass Driver's
  launches count as any other. The pay also adds to the good's launch pay since the last wave,
  which splits the next one ([speculators.md](speculators.md)).
- **A Promote** (a command naming a good): `level += (promote_level_max − level) × min(1,
  promote_gap_share × promote_effectiveness_mult)`. Its speculators stay, unless a talent has each Promote remove some
  ([speculators.md](speculators.md), *Leaving*). The other goods don't move. `promotes` counts the
  Promotes run.

**The market swing** is a factor around 1, `1 + noise(d) × swing_amplitude`, on run day `d`. At
each run start each good draws a frequency uniform in `noise_freq_min`..`noise_freq_max` and a
lattice key, on a stream of its own (`demand_noise`): from the game's seed, the timeline, the run's number
within that timeline and the good (634, Matt). So runs, goods and timelines differ, and an extra run in one
timeline changes no price in a later one. (Act 1 counts as timeline 1, whose run numbers go on from it.) With `x = frequency × d`, octave `o`
evaluates 1D gradient noise at `x × noise_octave_freqs[o]`: gradients at whole lattice points are
hashed from (key, octave, point) into −2..2, blended with the quintic fade
`t³(t(6t − 15) + 10)`. The noise is the octaves' mean weighted by `noise_octave_gains`, clamped to
−1..1. All fixed point; no floats.

**Without speculators** (`demand::without_speculators`, a read): `clamp(level × swing)`. A launch
adds what the speculators took off it, its credits paid × (that ÷ demand − 1), to the run's
`speculator_take` and the run-year's ([achievements.md](achievements.md), Arbitrageur). It
changes no pay.

**A new run** has its own swing for every good, starts every level at `rest_level`, and empties the
crowds and the launch pay.

**Display.** Until a research item with the `reveal_demand` effect (Market Awareness) is done
this run, the view shows a tier, not the number: LOW below the first of `tier_bounds`, then
MEDIUM, HIGH, VERY HIGH at or above each next bound. With it, the view gives the demand and its
`parts`: level, swing, `kept`, the floor and the ceiling. A market's speculators show once a wave
has landed this run.

A launch's pay carries the label of the demand it sells at (`shipments::sale_tier`, 644: the market's, or
Big Launch's for the run's first full one; the Fusion Accord's multiplier is a bonus, not demand), which colors it on a
pad, the Mass Driver, the Markets table and the activity feed's line: the label only, so the number stays hidden.

The run keeps each good's demand as each of its last days ended (`demand_history`, `history_days` with today; written each morning
before the market moves, so launches by hand are in) and its level on the same days (`level_history`, 650), both left out of
the fingerprint. With Market Awareness the view's `chart` gives them, with the highest and lowest demand and how many
days ago, and the demand each label starts at.

## Closed forms

For a good with steady play: `d = level_drift`, `r = rest_level`, `k = launch_level_mult`, `g` the
share a Promote closes, `m = promote_level_max`, `n` the nudge a day; `p` Promotes a day and `l` launches a day (a
fraction when they are days apart).

**The resting point, small rates.** Each force pulls the level toward its own target: Promote
toward `m`, the drift toward `rest_level` (0.5), launches toward 0. The level rests at
their average, weighted by how hard each pulls in a day:

```
level ≈ (p·g × m  +  d × r  +  l·(1 − k) × 0  +  n) / (p·g + d + l·(1 − k))
```

It holds while each weight is well below 1, with the launches spread out. With launches many days
apart the level saws around it: higher when a pad launches, lower after.

**Exact.** `N` launches on one day in every `T`, every day's Promotes run before its launches, the
nudge never cut (the level under 1 when it is added). With `q = (1 − g)^p`, `a = k^N`:

```
b = q·(1 − d)                         what a day keeps of the level
M = ((1 − q)·m + q·(d·r + n)) / (1 − b)       the resting point with no launches
level at the day's first launch  B = M × (1 − b^T) / (1 − a·b^T)
level after its last             a × B
mean level the N launches pay at     B × (1 − a) / (N·(1 − k))
```

At `T = 1` with no nudge this is the same weighted average, exactly: B's weights are `1 − q` on `m`,
`q·d` on `rest_level` and `q·(1 − d)·(1 − a)` on 0. Promotes after the launches of their day
instead count toward the next.

**Holding a level `x`** takes, in small rates, `p = (l·(1 − k)·x − d·(r − x) − n) / (g·(m − x))`
Promotes a day. At `x = rest_level` the drift drops out and, with no nudge, the Promotes needed
are in step with the launches: five times the pads need five times the Promotes.

**What a launch pays** is on average `level × kept`, the swing averaging about 1 (the floor and
ceiling aside); a crowd's steady size, and so `kept`, is
[speculators.md](speculators.md)'s, *Closed forms*.

## Actions

None of its own. Promote (`promote_*`, after Trade Promotion) is a command run by programs
([commands.md](commands.md)), one parameterized command: a line names `promote` and a good
(351); as an effect command it needs its full cost.

## Params

<!-- params:demand -->
| Param | Baseline | Range | Meaning |
|---|---|---|---|
| `min_demand` | 0.05 | 0 to 10 | Demand floor. |
| `max_demand` | 1.25 | 0 to 10 | The demand ceiling. |
| `rest_level` | 0.5 | 0 to 1 | The demand level a market starts a run at and drifts back to. |
| `level_drift` | 0.02 | 0 to 1 | Share of its gap to `rest_level` a level closes each day. |
| `launch_level_mult` | 0.85 | 0 to 1 | Each launch of a good multiplies its level by this, after paying. |
| `promote_gap_share` | 0.015 | 0 to 1 | Share of its gap to `promote_level_max` a level closes with each Promote, before `promote_effectiveness_mult`. |
| `promote_level_max` | 1.25 | 1 to 10 | The level a Promote pulls toward; nothing else takes a level past 1. |
| `swing_amplitude` | 0.9 | 0 to 1 | The market swing's largest move either way, as a share of demand. |
| `noise_freq_min` | 0.018 | 0 to 100 | Lowest per-good swing frequency (cycles per day). |
| `noise_freq_max` | 0.05 | 0 to 100 | Highest per-good swing frequency. |
| `noise_octave_freqs` | 1, 2.137, 4.581, 9.719 | 0 to 1000 | Each octave's frequency multiplier. |
| `noise_octave_gains` | 1, 0.5, 0.25, 0.125 | 0 to 1000 | Each octave's weight. |
| `tier_bounds` | 0.25, 0.5, 0.75 | 0 to 10 | Demand bounds between the LOW / MEDIUM / HIGH / VERY HIGH labels. |
| `history_days` | 60 | 2 to 1000 | Days a good's demand chart covers, today included (display only). |
<!-- /params -->

Load checks: one gain per octave with a positive sum, each `*_min` at most its `*_max`, rising
`tier_bounds`, one between each two labels. Modifier read ([modifiers.md](modifiers.md)):
`promote_effectiveness_mult`.

## Content

`content/commands.json`: `promote_*` (effect `promote`, its `good`; `group` `promote`, its
`target` the good, the group in `command_groups.json`). `content/projects.json`: the
`demand_nudge` reward ([projects-rewards.md](projects-rewards.md)).

Port notes: [port-notes.md](port-notes.md#demand).
