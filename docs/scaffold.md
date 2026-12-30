# The pacing scaffold

The closed-form relations the game's pacing is held to, so balance is reasoned first and
simulated second. **Any item that changes a clock or a boredom or pacing rule updates this page
in the same commit.** It holds relations, never values (those live in `configs/`, `content/`
and the generated tables);
the rules themselves are [rules/boredom.md](rules/boredom.md), [rules/career.md](rules/career.md)
and [rules/timeline.md](rules/timeline.md); Act 2's scout, fleet and arrival relations are
[scaffold-battle.md](scaffold-battle.md); Matt's pacing targets
[scaffold-targets.md](scaffold-targets.md). Each part is marked **built** (a rule the engine
plays in Act 1), **draft** (the engine plays it, but it is a placeholder: the `timeline`
module, or marked draft in its rules page) or **target** (Matt's, not a rule).

## The clocks

One tick is one day; a year is `modules.economy.params.days_per_year` days. Nothing in
`hh-core` knows wall time. `B.` below is `modules.boredom.params.`, `C.` is
`modules.career.params.`, `T.` is `modules.timeline.params.`, all in `configs/baseline.json`.

| Clock | State | Advances | A timeline's end | Status |
|---|---|---|---|---|
| Run day | `run.day` | +1 a tick; 0 at each retirement | 0 | built |
| Run length `L` | `run.day` at retirement | (boredom sets it from Act 2, below; Act 1's one run ends at the Telescope) | | built |
| Career days | `career.lifetime.days` | +`L` at each retirement (no gap days) | 0 | built |
| Gap days | `career.gap_days` | +the days that pass (at most `G`, below) at each retirement | 0 | draft |
| Retirements | `career.retirements`, `run_number` | +1 at each retirement | 0, run 1 | built |
| Longest run | `career.best_run_days` | max with `L` at each retirement but Act 1's end, and at a timeline's end (371) | kept | built |
| Timeline day `t` (calendar) | `saga.timeline.day` | +1 a tick, and +`G` at each retirement (at most to `A` − 1) | `t0` = 0 | draft |
| Arrival day `A` | `saga.timeline.arrival` | set at the timeline's start; a repel moves it | set anew | draft |
| Days to the next speculator wave | `run.waves.left` | −1 a tick; at 0 and at each retirement, back to the interval (`modules.speculators.params.wave_days` × its modifier) | full | built |

- **Act 1 is one run** (288): no boredom cap (so no clamp from above, no forced retirement,
  and `L` unbounded by boredom), no escalation (`e^Y` is 1) and no chosen retirement. The run
  ends, by a retirement, on the day the Deep Space Telescope completes; that run
  sets no `best_run_*` record. Runs
  counted below are Act 2's and later. **Built.**
- **A run** (from Act 2) starts at day 0 and ends at a retirement: forced on the day boredom
  reaches its cap, or chosen (legal once the game's first retirement, Act 1's end, has
  happened). **Built.**
- **A run's starting credits** (from Act 2, the Selene stipend; 536): `max(C.credits_bonus_min,
  C.credits_bonus_fraction × best_run_credits)`, the record this timeline's, so a timeline's first
  run gets the least. The least decides until a run earns `credits_bonus_min / credits_bonus_fraction`. With them comes
  `C.stipend_propellant`, at least one launch's `fuel_per_pad` (541). **Built.**
- **Speculator waves in a run:** `floor(L / interval)`, less those too small to land. A wave's size
  at steady income climbs in step with the run's day until day `credit_days`, then holds, so a run
  shorter than that never meets a full-size wave. Crowds and demand levels restart with the run.
  Their steady sizes: [rules/speculators.md](rules/speculators.md) and
  [rules/demand.md](rules/demand.md), *Closed forms*. **Built.**
- **A retirement** takes no ticks: the next run starts in the same tick. What it costs is the
  **gap**, `G = ⌊(C.gap_days − days_per_year·⌊c⌋) × m⌋` (`c` the Cortex's
  `retirement_years_cut`, `G` ≥ 0; `m` the `gap_days_mult` modifier, from Earth Tech and an
  achievement row): but with a calendar only `min(G, A − 1 − t)` days
  pass (`career::gap_passes`, 521). Ideology scores above 0 decay through the days that pass (one below 0 is 0 from the retirement, 532; one under `ideology.carry_min` after them starts the run at 0, 548)
  (`career::gap`), and they are added to the timeline day (`timeline::on_retire`). So **the gap of Act 1's end is only a decay interval (no timeline
  exists yet), and every later gap spends calendar time**. What runs in it:
  [rules/career.md](rules/career.md), *The retirement gap*; Earth Tech's tracks gain its days. Passive alone gives a
  track `passive_per_day · days_per_year · Y` by the arrival (timeline 1: plus `first_timeline_start`), `Y` the timeline's years, of its
  `track_total`; each source added on day `d` (a project, an institute, a Knowledge Exchange) adds its
  amount × the days left after `d`, over the passive tracks (earth_tech.md). From the arrival `G = 0` and only a forced retirement
  happens. **Draft.**
- **The calendar.** `t` is the calendar day: days since the first day of `T.start_year`, so
  the year is `T.start_year + floor(t / days_per_year)`. `day_of(y) = (y − T.start_year) ×
  days_per_year`. **Draft.**
- **A timeline** starts the day the Deep Space Telescope first completes (timeline 1,
  after that tick's Act 1 retirement, at `t0 = day_of(T.act2_year) − 1`, then +1 that tick,
  so Act 2's first run's day 0 is `day_of(T.act2_year)`, 2120's day 1), and afterward on the tick the one before ends (at
  `t0 = 0`). On the first tick with `t ≥ A` (`timeline::tick`, the day's last step, after
  retirement) the swarm arrives, unless that arrival is repelled (once a game, from Act 3: `A`
  becomes `t + T.return_days`) or is a super timeline's victory; the timeline then ends at the
  arrival (below): fallen, or won by `A + 2W`. The player's `begin_super_timeline` also ends
  it, between ticks. At a timeline's start `A = day_of(T.arrival_year) / strength`,
  strength 1, or `T.entangle_mult` in timelines after the repel; a super timeline's is
  `T.super_arrival_days`; never below `t0 + 1`. Nothing else moves `A`. **Draft.**
- **A temporal reset** (a timeline's end: a fall or a win) sets the clocks as the table says: the
  `Career` state restarts at run 1, so retirements, career days and gap days go (the longest
  run stays, 371), and `timeline` projects with them (a super timeline keeps
  them), and the timeline's Earth Tech ends, and the Cortex's setup with them (its boredom talents). Flags (Burnout's among them: boredom grows from day 0), seen events (so
  voluntary retirement stays legal), quests, the library and finished `forever` projects stay
  (timeline.md). **Draft.**
- **A career** in the rules pages is the whole game ("career-long"); the `Career` state's
  counters above are per timeline. Before the discovery there is no calendar (Act 1 is shown
  as `T.start_year` to `T.act2_year`, uncounted) and no end.

### Retirements in a timeline (draft: `t`, `A` and `G` are the draft's; nothing built bounds it)

`t = t0 + Σ run days + G × retirements`, so with the span `S = A − t0` and runs of equal
length `L` from the timeline's first day, the retirements that fit before the swarm arrives
are

```
R(L) = floor((S + G) / (L + G))
```

and the run after the last one is cut short by the reset. What sets it: `S`, `G` and `L`,
nothing else, and only `L` is the player's. `R` falls as `L` rises (longer runs mean fewer
retirements), and the gap alone caps it: `R ≤ S / G + 1` however short the runs. `R = n` needs

```
(S + G) / (n + 1) − G  <  L  ≤  (S + G) / n − G
```

Timeline 1's span is the shorter, `day_of(T.arrival_year) − day_of(T.act2_year)`, all of it
Act 2's runs (Act 1's run ends as the timeline starts); every later timeline's is
`day_of(T.arrival_year)`.

## Boredom: what sets run length

**Built** (module `boredom`, variant `phased`; `B.escalation_per_year` a placeholder). From
Act 2 on: in Act 1 there is no cap, so no `L` below applies, and `e` counts as 1.

**No tools.** Day `d` of a run is in phase `i` when `B.phase_days[i] ≤ d < B.phase_days[i+1]`.
With `D` the last phase's start, `r` its rate, `e = B.escalation_per_year` and
`Y(d) = floor((d − D) / days_per_year)`:

```
rate(d) = μ × B.phase_rates[i]                 before D
rate(d) = μ × r × e^Y(d)                       from D on
Bor(d)  = Σ rate over days 0 .. d−1            (piecewise linear, then geometric)
Bor(D + Y years) = Bor(D) + μ × r × days_per_year × (e^Y − 1) / (e − 1)
L       = the first d with Bor(d) ≥ cap        =  f(cap / μ),  f the inverse of Bor at μ = 1
```

`cap = B.base_cap`; the **default length** `L0 = f(B.base_cap)`. Burnout fires (once a game)
in Act 1's run, so every capped run grows from day 0; command boredom counts from day 0
regardless (boredom.md). Command boredom (a
row's `boredom` in `content/commands.json`, or a completed project's `command_boredom` in its
place; scaled by resistance alone, not the rest of `μ`) adds to `Bor` and shortens `L`.

The config only makes `phase_days` rise. **While `phase_rates` rise too** (as they do), `Bor`
is convex (each phase's rate is higher, then it compounds) and `f` concave: every lever below
buys less the longer the run already is, except a stretch. The rest of this page assumes it.

**More cap** (additive; a working Recreation Dome's `store` on boredom × t(Nationalist), `t` an axis's boredom-tool factor, linear in its rank,
`content/buildings.json`; achievement row 1's `boredom_cap` and 2.i Electric Sheep's, 100 each, flat, every run; the Cortex's `boredom_cap_add`): `L = f((cap + x) / μ)` for `x` added. Near the end a unit of cap
buys `1 / rate(L)` days, so in the escalation the same cap buys `e` times fewer days each
year, and the cap for a run of `k × L0` is `Bor(k × L0)`: geometric in `k`.

**Flat relief `ρ` a day** (Dream's
`(relief + gardens) × t(Humanist) × dream_relief_mult` an execution, `gardens` at their effectiveness (587); Theorize's negative `boredom` × `theorize_relief_mult`, flat at any rank (522),
an execution; each working Dome's `boredom_relief` × t(Nationalist) a day; with its talent (497), each full
pad launch's `pad_launch_boredom_cut`, at most once a pad every `launch_cooldown` × `pad_return_mult` days (Rapid Cycling halves it); so `ρ` = executions a day ×
relief + the domes' cut + the launches'): boredom floors at zero, so nothing accrues while `rate(d) ≤ ρ`. With `d*` the first
day `rate(d*) > ρ`, `L` solves

```
Bor(L) − Bor(d*) − ρ × (L − d*) = cap
```

**One-time relief** (548; The Lunar Frontier's `relieve_boredom`, 400, once a career): in the run that completes it, what it
removes, `min(400, boredom held)`, counts as that much more cap.

Relief holds a run at zero until growth outruns it, then loses to the escalation. **The relief
for a run of `k × L0`**, `ρ(k)`, is the root of that line at `L = k × L0`. It is bounded by
the growth rate on the run's last day,

```
ρ(k)  ≤  rate(k × L0) − cap / (k × L0 − d*)        rate(k × L0) = μ × r × e^Y(k × L0) past D
```

and `ρ(k) / rate(k × L0)` tends to 1 as `k` grows: in that limit each extra `L0` of run
multiplies the relief needed by `e^(L0 / days_per_year)`. Near `k = 1` solve the line itself.

**The Abstract Theorems** (361; research, per run) replace `e` by `e_n = 1 + (e − 1) × q^n`, `n`
the tiers bought this run, `q` each tier's `escalation_excess_mult` (`content/research.json`);
`e_n > 1` for every `n`. With relief `ρ`, the run holds at zero until the escalated rate
passes it and then lasts the cap's tail:

```
L ≈ D + days_per_year × [ ln(ρ / (μ r)) + ln(1 + cap × ln e_n / (ρ × days_per_year)) ] / ln e_n
```

so a run's years past `D` scale as `1 / ln e_n` ≈ `1 / ((e − 1) q^n)`: each tier multiplies
them by about `1/q`, and through `e_n` the tiers matter only once `ρ > μ r`. Each tier also
multiplies `μ` by its `boredom_growth_mult` `g` (367), so `n` tiers are a cap multiplier of
`g^−n` from the day they are bought (*A rate multiplier* below): that part pays in runs that
end before the escalation, which most Act 2 runs do (366). No rank moves a tier's price; the tier `n` an Act is meant to reach is the last whose price an Act's
science over a run of that length affords. The tiers stop at Class S (Matt, #13560), phenomenally hard to get
in Act 2 and fine if someone does (Matt, 462); the run-length targets stand
([scaffold-targets.md](scaffold-targets.md)).

**Efficient Dreaming** lowers Dream's energy by `ΔE` an execution for a science price `P`,
bought each run: it pays when `P × v < ΔE × n × L`, `n` the processors dreaming each day and
`v` science's worth in energy (at least a lab's upkeep a science). The price sets `n*`, the
dreamers it takes to pay.

**A rate multiplier `μ`** is the product of: the `boredom_growth_mult` modifier (the Abstract
Theorems' tiers this run; the Cortex's active talents, kept across retirements, a removal
holding until the next one, and wiped by a fall, cortex.md); and resistance (371),
`1 − C.boredom_resistance_max × clamp((best − L_idle) / (A_full − L_idle), 0, 1)`, `L_idle` the
idle run (`L0` with no tools) and `A_full` the whole timeline; it also cuts commands' boredom.
It scales every
day's growth alike, so it is exactly a cap multiplier: `L = f(cap / μ)`. For a run ending
well into the escalation that is about `log(1/μ) / log(e)` more years, whatever the run's
length: an additive gain.

**A stretch `s`** (**not built**) scales the schedule's days, and why a multiplier is weaker
than the same-sized stretch: [scaffold-stretch.md](scaffold-stretch.md).

## The Cortex's pace

Its relations (the point price, played days, the conservative player, the carry) are
[scaffold-cortex.md](scaffold-cortex.md).

## Matt's targets (2026-12-01): targets, not built rules

Lifetimes against `L0`, retirements a timeline, each tool's cost and Act 2's longest run
(about 30 years), and how to read them through the relations above:
[scaffold-targets.md](scaffold-targets.md).
