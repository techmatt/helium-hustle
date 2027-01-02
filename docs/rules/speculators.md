# Speculators (module `speculators`, variant `waves`)

The first adversary, met in Act 1: a crowd on each tradeable good's market, which divides what
its launches pay ([demand.md](demand.md)). They come in waves on a fixed countdown, each sized by
the credits the run earned lately. Nothing about them is random, and all of it is the run's: a
retirement or a fall starts with no crowds, no credits counted and a full countdown. Matt's
rulings: [../rulings/adversaries.md](../rulings/adversaries.md). The other adversaries are
[ATLAS](atlas.md) and [CIPHER](cipher.md).

## Rules

**The countdown** (`run.waves.left`) starts at the interval, `wave_days ×
speculator_wave_interval_mult` to the nearest day, at least 1. It runs a day at the end of each
day's launches ([the day](day.md), step 10), and at 0 a wave comes and the next countdown starts.
Nothing else moves it: Speculator Dossier, which lengthens the interval, counts from the next
countdown on. A program can read it ([programs-readings.md](programs-readings.md)).

**Credits counted** (`run.waves.credits`): what the run earned on each of the last `credit_days`
days, the landing day included. Every credit through `income::produce` counts, at what the stock
gained (after ATLAS's Land tax): a launch's, a command's, a building's or a talent's daily credits.
Grants, rewards, refunds and the Selene stipend don't.

**A wave's size** is `credits counted ÷ credits_per_speculator × wave_mult`, to the nearest whole
speculator. `wave_mult` is the talents': `speculator_wave_mult` × (1 −
`speculator_wave_cut_per_nationalist_rank` × the positive Nationalist rank), never below 0. A
wave under `wave_min` doesn't land: no speculator comes, no line shows, and the launch pay behind
the split keeps adding up.

**A career's first wave** waits for the player's launches (627): until the speculators have been met
(`speculators_arrive` seen in the career), a wave that comes due before launch number
`first_wave_launches` doesn't land, just as one under `wave_min` doesn't, and the countdown starts
again. Any launch counts, a part-full pad's, one by hand and the Mass Driver's included, and earlier
runs' count too (the count is `career.lifetime.shipments` and this run's; a fall clears it). Once they
have been met, no later run or timeline needs a launch.

**The split.** `wave_pay_share` of the wave goes by each good's share of what launches paid since
the last wave that landed; the rest is split evenly over every tradeable good. With no launches
since then all of it is split evenly. The shares aren't rounded, so a crowd can be a fraction. A
landing wave clears that launch pay and lowers each good's demand at once.

**Leaving.** Each morning, before demand is set, every crowd loses `daily_leave` of itself and
what the Arbitrage Engines remove, and one left under `crowd_min` is gone (548), so a small crowd
ends at exactly 0, and a good whose share of a wave is under that loses it the next morning: each working engine (active, its upkeep paid the
day before) removes `engine_removal × engine_removal_mult` from every good's crowd. Speculator
Analysis raises `engine_removal_mult`. A Promote removes none, unless the Rhetoric talent
`rhetoric-promote` is held: each then removes `promote_speculators_add` from its own good's crowd,
at once, whatever raises a Promote's lift.

**What a crowd does.** Its good's demand is multiplied by `1 / (1 + crowd / crowd_half)`: a crowd
of `crowd_half` halves it.

**First meeting.** The `adversary_present` condition ([events-conditions.md](events-conditions.md))
holds for the speculators once a wave has landed this run. The one-off event
`speculators_arrive`, a popup, waits on it: it opens the `adversaries` panel, and reveals the Market Analysis research group
([research-rows.md](research-rows.md)). So Trade Promotion, in that group, is never on sale before
a run's first wave.

**Activity.** One Recent Activity line a wave, `speculator_wave`: the good that got the most, the
wave's size and how many went to that good.

**Programs** read `<good> speculators` (the good's crowd), `speculators countdown` (no value until the career has met them, 651) and, with
Threat Forecasting, `wave target <good>`: 1 for the good that would get the most of the next wave
as it stands today, the first in id order on a tie, 0 for the others and for every good while the
wave is too small, or a career's first too early, to land ([programs-readings.md](programs-readings.md)).

**Display.** The view's `speculators`, once a wave has landed this run or `speculators_arrive` has
been seen in the career: `landed` (this run), `countdown`, `every` (the interval now), each
market's crowd and the share of its demand they take (`markets`), `leave`, `crowd_min`, and `removed` (what the
engines remove from each crowd a day), `promote_removed` (what each Promote removes from its good's).
With Threat Forecasting this run, `forecast`: the next wave
as it would land today, its size, whether it lands and the fewest that do, the credits behind it,
the days they cover, the credits a speculator, what the talents leave of it, and its split. The
UI: [../rulings/ui-adversaries.md](../rulings/ui-adversaries.md).

## Closed forms

For steady play: `C` credits earned a day, `G` tradeable goods, `T` the interval in days,
`s = daily_leave`, and `R` what leaves a good's crowd each day beside its own share: working
engines × `engine_removal × engine_removal_mult`, plus, with the talent, that good's Promotes a day ×
`promote_speculators_add`. They leave out `crowd_min`, which ends a crowd a little sooner.

**A wave**, once the run is `credit_days` old (before that, the run's days so far take its place):

```
size = C × credit_days / credits_per_speculator × wave_mult
W    = size × (wave_pay_share × the good's share of launch pay + (1 − wave_pay_share) / G)
```

A seller of one good draws the largest `W` to it.

**A crowd's steady size.** Let `f = (1 − s)^T`, the share of a crowd still there when the next wave
lands with nothing else removing any. A crowd that never empties repeats itself at

```
just after a wave    W / (1 − f) − R / s
t days later         (W / (1 − f)) × (1 − s)^t − R / s
mean over the days   (W / T − R) / s − W / T
```

It empties before the next wave when `R ≥ s × W × f / (1 − f)`; from then on each wave finds the
market clear, so a crowd peaks at `W` and is gone after
`ln(1 + s·W / R) / −ln(1 − s)` days. The peak in either case is the larger of `W` and
`W / (1 − f) − R / s`.

These take the engines as working every day and `R` as removed whole each day (exact when a good's
Promotes run every day, at any point in it).

**What engines buy.** While the crowd never empties, each engine lowers its steady size by the
same `engine_removal × engine_removal_mult / s`, on every good at once, and what that is worth in
demand is more the smaller the crowd already is (`kept` is `1 / (1 + crowd / crowd_half)`). Waves
grow in step with credits, so a richer run needs more engines to hold the same crowd.

## Actions

None of its own.

## Params

<!-- params:speculators -->
| Param | Baseline | Range | Meaning |
|---|---|---|---|
| `wave_days` | 45 | 1 to 100000 | Days between waves, before `speculator_wave_interval_mult`. |
| `credit_days` | 730 | 1 to 10000 | Days of the run whose credits size a wave, the landing day included. |
| `credits_per_speculator` | 600 | 0.000001 to 1000000000 | Credits earned in those days for each speculator in a wave. |
| `wave_min` | 5 | 1 to 1000000 | A wave of fewer speculators doesn't land. |
| `first_wave_launches` | 3 | 0 to 1000000 | Launches the career needs before its first wave can land; none once it has met the speculators. |
| `wave_pay_share` | 0.8 | 0 to 1 | Share of a wave split by what each good's launches paid since the last one; the rest is split evenly. |
| `daily_leave` | 0.01 | 0 to 1 | Share of each crowd that leaves every day. |
| `crowd_min` | 1 | 0 to 1000000 | A crowd under this after the morning's leaving is gone. |
| `engine_removal` | 0.15 | 0 to 1000 | Speculators each working (active, upkeep paid) Arbitrage Engine removes from every crowd a day, before `engine_removal_mult`. |
| `crowd_half` | 100 | 0.000001 to 1000000 | The crowd that halves its good's demand (demand ÷ (1 + crowd ÷ this)). |
<!-- /params -->

Modifiers read ([modifiers.md](modifiers.md)): `speculator_wave_interval_mult`,
`speculator_wave_mult`, `engine_removal_mult`; and the talent keys
`speculator_wave_cut_per_nationalist_rank`, `promote_speculators_add`.

## Content

`content/buildings.json`: the `remove_speculators` effect marks a building as an Arbitrage Engine.
`content/events.json`: `speculators_arrive`. `content/projects.json`: Speculator Dossier.
`content/research.json`: Speculator Analysis, Threat Forecasting.
