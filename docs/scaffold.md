# The pacing scaffold

The closed-form relations the game's pacing is held to, so balance is reasoned first and
simulated second. **Any item that changes a clock or a boredom or pacing rule updates this page
in the same commit.** It holds relations, never values (those live in `configs/`, `content/`
and the generated tables);
the rules themselves are [rules/boredom.md](rules/boredom.md), [rules/career.md](rules/career.md)
and [rules/timeline.md](rules/timeline.md); Act 2's scout, fleet and arrival relations are
[scaffold-battle.md](scaffold-battle.md). Each part is marked **built** (a rule the engine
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
| Gap days | `career.gap_days` | +`C.gap_days` at each retirement | 0 | draft |
| Retirements | `career.retirements`, `run_number` | +1 at each retirement | 0, run 1 | built |
| Longest run | `career.best_run_days` | max with `L` at each retirement but Act 1's end | 0 | built |
| Timeline day `t` (calendar) | `saga.timeline.day` | +1 a tick, and +`C.gap_days` at each retirement (at most to `A` − 1) | `t0` = 0 | draft |
| Arrival day `A` | `saga.timeline.arrival` | set at the timeline's start; a repel moves it | set anew | draft |

- **Act 1 is one run** (288): no boredom cap (so no clamp from above, no forced retirement,
  and `L` unbounded by boredom), no escalation (`e^Y` is 1) and no chosen retirement. The run
  ends, by a retirement, on the day quest 1.7's Deep Space Telescope completes; that run
  sets no `best_run_*` record, then sets `best_run_credits = C.act1_best_run_credits`. Runs
  counted below are Act 2's and later. **Built.**
- **A run** (from Act 2) starts at day 0 and ends at a retirement: forced on the day boredom
  reaches its cap, or chosen (legal once the game's first retirement, Act 1's end, has
  happened). **Built.**
- **A retirement** takes no ticks: the next run starts in the same tick. What it costs is the
  **gap**, `G = ⌊(C.gap_days − days_per_year·⌊c⌋) × m⌋` (`c` the Cortex's `retirement_years_cut`, `G` ≥ 0; `m` the `gap_days_mult` modifier: Earth Tech's Fringe R11 ×0.6, 271; achievement row 2 ×0.9): ideology scores and adversary Attention decay through `G` days
  (`career::gap`; 358: `C.gap_days` is 8 years and the decays run 1.6× slower in the gap, so
  each retirement fades the share the 5-year gap did), and `G` is added to the timeline day (`timeline::on_retire`). So **the gap
  of Act 1's end is only a decay interval (no timeline exists yet), and every later gap
  spends calendar time**.
  No boredom or run day passes in it; Earth Tech's tracks gain `G` days of passive growth
  (232; no Focus). Passive alone gives a track `passive_per_day · days_per_year · Y` by the arrival,
  `Y` the timeline's years, of its `track_total` (248; earth_tech.md). From the arrival `G = 0` and only a forced retirement happens. **Draft**
  (8 years, Matt, 358).
- **The calendar.** `t` is the calendar day: days since the first day of `T.start_year`, so
  the year is `T.start_year + floor(t / days_per_year)`. `day_of(y) = (y − T.start_year) ×
  days_per_year`. **Draft.**
- **A timeline** starts the day quest 1.7's Deep Space Telescope first completes (timeline 1,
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
  `Career` state restarts at run 1, so retirements, career days, gap days and the longest run
  (so boredom resilience) go, and `timeline` projects with them (a super timeline keeps
  them), and the timeline's Earth Tech (Boredom
  Dampers among its upgrades) ends, and the Cortex's setup with them (its boredom talents). Flags (Burnout's among them: boredom grows from day 0), seen events (so
  voluntary retirement stays legal), quests, the library and `forever` projects stay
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
place; not scaled by `μ`) adds to `Bor` and shortens `L`.

The config only makes `phase_days` rise. **While `phase_rates` rise too** (as they do), `Bor`
is convex (each phase's rate is higher, then it compounds) and `f` concave: every lever below
buys less the longer the run already is, except a stretch. The rest of this page assumes it.

**More cap** (additive; a working Recreation Dome's `store` on boredom × m(Nationalist),
`content/buildings.json`): `L = f((cap + x) / μ)` for `x` added. Near the end a unit of cap
buys `1 / rate(L)` days, so in the escalation the same cap buys `e` times fewer days each
year, and the cap for a run of `k × L0` is `Bor(k × L0)`: geometric in `k`.

**Flat relief `ρ` a day** (Dream's
`(relief + gardens) × m(Humanist)` an execution; Theorize's negative `boredom` × m(Rationalist)
an execution; each working Dome's `boredom_relief` × m(Nationalist) a day; so `ρ` = executions a day ×
relief + the domes' cut): boredom floors at zero, so nothing accrues while `rate(d) ≤ ρ`. With `d*` the first
day `rate(d*) > ρ`, `L` solves

```
Bor(L) − Bor(d*) − ρ × (L − d*) = cap
```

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
them by about `1/q`, and the tiers matter only once `ρ > μ r`. A tier's price is ÷
m(Rationalist); the tier `n` an Act is meant to reach is the last whose price an Act's
science over a run of that length affords. The tiers stop at Class S (Matt, #13560), priced
past what pays off in Act 2, so every tier stays near Act 2's ceiling (Matt's targets below).

**Efficient Dreaming** lowers Dream's energy by `ΔE` an execution for a science price `P`,
bought each run: it pays when `P × v < ΔE × n × L`, `n` the processors dreaming each day and
`v` science's worth in energy (at least a lab's upkeep a science). The price sets `n*`, the
dreamers it takes to pay: several, not one.

**A rate multiplier `μ`** is the product of: completed projects' `base_rate_mult`
(`content/projects.json`: none below 1 since 283, per timeline); the `boredom_growth_mult`
modifier (no Earth Tech row since 271's grid; the Cortex's active talents, kept across retirements, a removal
holding until the next one, and wiped by a fall, cortex.md); and resilience,
`C.boredom_resilience_base ^ (best_run_days / C.boredom_resilience_period)`. It scales every
day's growth alike, so it is exactly a cap multiplier: `L = f(cap / μ)`. For a run ending
well into the escalation that is about `log(1/μ) / log(e)` more years, whatever the run's
length: an additive gain.

**A stretch `s`** (**not built**) scales the schedule's days, and why a multiplier is weaker
than the same-sized stretch: [scaffold-stretch.md](scaffold-stretch.md).

## The Cortex's pace

Talent point `n` (0-based) costs `a·rⁿ` Insight (`a` = `cortex.point_base`, `r` =
`point_growth`), so `k` points cost `a·(rᵏ − 1)/(r − 1)` (rules/cortex.md). **Draft.**

- **Played days.** A timeline's played days are its calendar less its gaps:
  `P = A − t0 − (R − 1)·G`, `R` its runs (a timeline after the first starts at `t0` = 0).
- **The conservative player** (Matt, Dec 8; 295; a target): one processor running only
  Introspect every played day, no yield bonuses, makes `P` × Introspect's yield Insight.
  The base is set so that buys 10 points: `a ≈ P·y·(r − 1)/(r¹⁰ − 1)`, `y` the yield, `P`
  measured on the sim player's timelines 2 and 3, rounded to a clean number no higher (so the
  10th point is reached). `unlock_points` is on top.
- **The carry.** Each new timeline starts with `f·I*` Insight (`f` = `timeline_carry`, `I*`
  the Insight record, its carry included, times its timeline's wave bonus, 324), worth the most `k` with
  `a·(rᵏ − 1)/(r − 1) ≤ f·I*`. For a steady player `I*` tends to `P·y/(1 − f)`. The target:
  at least a few points carried (about 3 at the first carry).
- A retirement cut or a shorter gap (`G`) adds played days, and so points, at the same `a`.

## Matt's targets (2026-12-01): targets, not built rules

- A default lifetime (`L0`) is the baseline. Each faction's boredom trick reaches about
  2 × `L0` with significant investment, and not easily past that until the player is strong.
- Retirements a timeline: about 10 very weak, 6 reasonable (good boredom management),
  3 amazing (strong boredom powers); eventually 1, which is hard and an Act 3+ matter.
- Boredom bites hard early; the main grace is powers that expand it to give longer lifetimes
  (a stretch).
- Dream is a big effect on few processor steps; Domes are
  a building everyone gets a few of, and scale badly without Nationalist help.
- (Matt, 361; wins over any measure) Boredom is never solved. Each tool has its own main
  cost: Domes credits and land, Dream energy and Helium-3, the Rationalist's science
  (Theorize mostly a science command with a small cut; the Abstract Theorems the lever).
  Act 2's longest possible run, every Act 2 tool strong and the tiers Act 2 affords, is
  around **30 years**; every tier (D to S) not near 100 years, which is Act 3+'s (#13560).
  The table reading this: `experiments/results/361_boredom_tools_redesign/`.

Read a target through the relations: `n` retirements a timeline is the `L` band under
`R = n` above, as a multiple of `L0`; a tool that should reach `k × L0` needs the cap
`Bor(k × L0)` or the relief `ρ(k)`. Values belong to the reports reading them.
