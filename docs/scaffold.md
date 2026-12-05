# The pacing scaffold

The closed-form relations the game's pacing is held to, so balance is reasoned first and
simulated second. **Any item that changes a clock or a boredom or pacing rule updates this page
in the same commit.** It holds relations, never values (those live in `configs/`, `content/`
and the generated tables);
the rules themselves are [rules/boredom.md](rules/boredom.md), [rules/career.md](rules/career.md)
and [rules/timeline.md](rules/timeline.md). Each part is marked **built** (a rule the engine
plays in Act 1), **draft** (the engine plays it, but it is a placeholder: the `timeline`
module, or marked draft in its rules page) or **target** (Matt's, not a rule).

## The clocks

One tick is one day; a year is `modules.economy.params.days_per_year` days. Nothing in
`hh-core` knows wall time. `B.` below is `modules.boredom.params.`, `C.` is
`modules.career.params.`, `T.` is `modules.timeline.params.`, all in `configs/baseline.json`.

| Clock | State | Advances | A timeline's end | Status |
|---|---|---|---|---|
| Run day | `run.day` | +1 a tick; 0 at each retirement | 0 | built |
| Run length `L` | `run.day` at retirement | (boredom sets it, below) | | built |
| Career days | `career.lifetime.days` | +`L` at each retirement (no gap days) | 0 | built |
| Gap days | `career.gap_days` | +`C.gap_days` at each retirement | 0 | draft |
| Retirements | `career.retirements`, `run_number` | +1 at each retirement | 0, run 1 | built |
| Longest run | `career.best_run_days` | max with `L` at each retirement | 0 | built |
| Timeline day `t` (calendar) | `saga.timeline.day` | +1 a tick, and +`C.gap_days` at each retirement (at most to `A` − 1) | `t0` = 0 | draft |
| Arrival day `A` | `saga.timeline.arrival` | set at the timeline's start; a repel moves it | set anew | draft |

- **A run** starts at day 0 and ends at a retirement: forced on the day boredom reaches its
  cap, or chosen (legal once the game's first retirement has happened). **Built.**
- **A retirement** takes no ticks: the next run starts in the same tick. What it costs is the
  **gap**, `G = C.gap_days`: ideology scores and adversary pressure decay through `G` days
  (`career::gap`), and `G` is added to the timeline day (`timeline::on_retire`). So **the gap
  is only a decay interval in Act 1, and spends calendar time from the swarm's discovery on**.
  No boredom or run day passes in it; Earth Tech's tracks gain `G` days of passive growth
  (232; no Focus). Passive alone gives a track `passive_per_day · 365 · Y` by the arrival,
  `Y` the timeline's years: about a third of each passive track (248; earth_tech.md). From the arrival `G = 0` and only a forced retirement happens. **Draft** (the length
  a placeholder).
- **The calendar.** `t` is the calendar day: days since the first day of `T.start_year`, so
  the year is `T.start_year + floor(t / days_per_year)`. `day_of(y) = (y − T.start_year) ×
  days_per_year`. **Draft.**
- **A timeline** starts the day quest 1.6's Deep Space Telescope first completes (timeline 1,
  mid-run, at `t0 = day_of(T.act2_year)`), and afterward on the tick the one before ends (at
  `t0 = 0`). On the first tick with `t ≥ A` (`timeline::tick`, the day's last step, after
  retirement) the swarm arrives, unless that arrival is repelled (once a game, from Act 3: `A`
  becomes `t + T.return_days`) or is a super timeline's victory; the timeline then ends at the
  arrival (below): fallen, or won by `A + 2W`. The player's `begin_super_timeline` also ends
  it, between ticks. At a timeline's start `A = day_of(T.arrival_year) / strength`,
  strength 1, or `T.entangle_mult` in timelines after the repel; a super timeline's is
  `T.super_arrival_days`; never below `t0 + 1`. Nothing else moves `A`. **Draft.**
- **A temporal reset** (a timeline's end: a fall or a win) sets the clocks as the table says: the
  `Career` state restarts at run 1, so retirements, career days, gap days and the longest run
  (so boredom resilience) go, and `timeline` projects with them (so the AI Consciousness Act's
  multiplier; a super timeline keeps them), and the timeline's Earth Tech (Boredom
  Dampers among its upgrades) ends, and the Cortex's setup with them (its boredom talents). Flags (Burnout's among them: boredom grows from day 0), seen events (so
  voluntary retirement stays legal), quests, the library, `forever` projects and `forever`
  Earth Tech upgrades stay (timeline.md, earth_tech.md). **Draft.**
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

Timeline 1's span is the shorter, `day_of(T.arrival_year) − day_of(T.act2_year)`, and the run
the Telescope completes in gives it only its remaining days; every later timeline's is
`day_of(T.arrival_year)`.

## Boredom: what sets run length

**Built** (module `boredom`, variant `phased`; `B.escalation_per_year` a placeholder).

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

`cap = B.base_cap`; the **default length** `L0 = f(B.base_cap)`. The game's first run is a
little longer: growth is 0 until Burnout fires (events.md), once a game; command boredom
counts from day 0 regardless (boredom.md). Command boredom (a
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
`modules.dream.params.relief` × m(Humanist); Theorize's negative `boredom` × m(Rationalist);
Distract's, unscaled (draft); the commands' per execution, so `ρ` = executions a day ×
relief): boredom floors at zero, so nothing accrues while `rate(d) ≤ ρ`. With `d*` the first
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

**A rate multiplier `μ`** is the product of: research bought this run (`boredom_rate_multiplier`,
`content/research.json`: Stress Tolerance, per run); completed projects' `base_rate_mult`
(`content/projects.json`: the AI Consciousness Act, per timeline); the `boredom_growth_mult`
modifier (`content/earth_tech.json`: Boredom Dampers, reached at a Society threshold, per
timeline, placeholder; the Cortex's active talents, kept across retirements, a removal
holding until the next one, and wiped by a fall, cortex.md); and resilience,
`C.boredom_resilience_base ^ (best_run_days / C.boredom_resilience_period)`. It scales every
day's growth alike, so it is exactly a cap multiplier: `L = f(cap / μ)`. For a run ending
well into the escalation that is about `log(1/μ) / log(e)` more years, whatever the run's
length: an additive gain.

**A stretch `s`** (**not built**) scales the schedule's days: `B.phase_days × s` and the
escalation year × `s`. Two things carry the name:

- *Full stretch*: the schedule stretched and every rate ÷ `s`, so each phase holds the boredom
  it held. `Bor_s(d) = Bor(d / s)`, and `L = s × L0` exactly: multiplicative, at any length.
- *Schedule only* (rates untouched): `Bor_s(d) = s × Bor(d / s)`, `L = s × f(cap / s)`. More
  than `L0`, less than `s × L0`.

**Why a multiplier is weaker than the same-sized stretch.** `μ = 1/s` gives `f(s × cap)`; the
full stretch gives `s × f(cap)`. `f` is concave with `f(0) = 0`, so `f(s × cap) ≤ s × f(cap)`,
equal only if the rate never rose. A multiplier lowers the slope of a curve that still steepens
on the same days; a stretch moves the days. The full stretch is the multiplier `1/s` *and* the
schedule stretch together; the schedule-only stretch and the multiplier are not ordered (which
is larger depends on where the cap falls on the curve).

## Scouts (draft: the `scouts` module, 225)

Rules: [rules/scouts.md](rules/scouts.md). `S.` is `modules.scouts.params.`; the rows are
`configs/battle.json`'s. Years `t` count from the timeline's first wave (`S.first_year`).

- **Earth concern** (226). The bar's fill `f(t) = min(1, S.concern_start + g·t / S.concern_max)`
  with `g = 365 · (S.concern_per_day + S.concern_per_rank · rank + S.concern_per_scout_day · n)`
  a year, `n` the scouts here. In timeline 1 it starts at the first wave (`t = 0`, `n` = 1
  there): full after `(1 − S.concern_start) · S.concern_max / g` years; a later timeline's
  starts on its first day with `n = 0` until the first wave, so its fill then is
  `S.concern_start + 365 · S.concern_per_day · (S.first_year − start_year) / S.concern_max`
  with no Nationalist rank.
- **Fleet.** `K = S.ship_points_per_year + S.ship_points_per_track · P` ship points a year of
  Earth industry, `P` the Industry track's points (passive alone: the gap's bullet); the output is `K·f(t)`. With `c` the drawn ships' mean cost, at a
  full bar `r = K / c` ships a year and `N(t) ≈ ⌊r·t⌋`; timeline 1's ramp costs about
  `r · (1 − S.concern_start) · t_full / 2` ships against a full bar from the first wave.
- **Fire.** A ship's hull a year on a lone scout: `D = 365 · S.fight_seconds_per_day · cs ·
  d̄`, `cs` the combat strength, `d̄` drawn ships' mean attack strength over targets ×
  counter on the scout's row × the damage pairs fighting it (238).
- **A wave** of `k` scouts coming at `a` splits the fleet `k` ways; by `a + T` each has taken
  `η · D · r · ((a+T)² − a²) / (2 · k · m)`, `η` the share of days ships sit on it (trips
  take the rest), `m = S.intel_rank_mult^rank`. With `h = H / (D · r)` (`H`
  the row's hull, ship-years²), a scout escapes iff it lives `E = S.escape_years`.
- **The targets** (Matt, 225; timeline 1): wave 1 (`a = 0`, production just started at
  `S.concern_start`, `k = 1`) most likely escapes: `η·(E − 1/r)² / (2·m) < h` bounds it even
  at a full bar from the start; wave 2 (`a` = 7 to 9 years) falls in about 5:
  `(a+T)² = a² + 2·k·m·h/η` gives `T ≈ 5` at the mean `k`; later waves faster, as `N` grows
  linearly in `a` while `m` gains a rank only per `S.intel_per_rank / (365 · S.intel_per_scout_day · k)`
  years of a wave's life.
- **Intel** after a wave of `k` living `T` years: `k · T · 365 · S.intel_per_scout_day`;
  its rank `⌊intel / S.intel_per_rank⌋`. A fall zeroes it.

## Arrival (draft: the `arrival` module, 232)

Rules: [rules/arrival.md](rules/arrival.md); `R.` is `modules.arrival.params.`. Wave `i` (1
to 3) comes on day `A + (i − 1)·W`, `W = max(1, round(R.wave_gap_repairs · R.repair_days))`.
A ship mends `H / R.repair_days` a day, `H` its full hull, so between waves it gains
`R.wave_gap_repairs · H`: whole again from half its hull or better. The fleet a wave meets is
the last one's survivors plus `K·f·W / 365 / c` new ships. Intel at rank `n` makes the swarm
`S.intel_rank_mult^n` strong and adds `min(R.intel_extra_cap, n · Σ R.intel_extra)` units a
wave. Targets (232's defaults; the read is `tests/arrival_read.rs`): timeline 1's own fleet
falls in wave 1; a fleet of every type a few times its size wins.

## Matt's targets (2026-12-01): targets, not built rules

- A default lifetime (`L0`) is the baseline. Each faction's boredom trick reaches about
  2 × `L0` with significant investment, and not easily past that until the player is strong.
- Retirements a timeline: about 10 very weak, 6 reasonable (good boredom management),
  3 amazing (strong boredom powers); eventually 1, which is hard and an Act 3+ matter.
- Boredom bites hard early; the main grace is powers that expand it to give longer lifetimes
  (a stretch).
- Dream is a big effect on few processor steps; Theorize a small effect over many; Domes are
  a building everyone gets a few of, and scale badly without Nationalist help.

Read a target through the relations: `n` retirements a timeline is the `L` band under
`R = n` above, as a multiple of `L0`; a tool that should reach `k × L0` needs the cap
`Bor(k × L0)` or the relief `ρ(k)`. Values belong to the reports reading them.
