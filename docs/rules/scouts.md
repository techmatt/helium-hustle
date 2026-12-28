# Scouts (module `scouts`, variant `draft`)

The swarm's scouts before the arrival, its intel, and Earth's warships (225; Matt's rulings of
2026-12-03, [../rulings/scouts.md](../rulings/scouts.md)). **Every number is a placeholder**; the
scaffold is the point. Its pacing relations: [../scaffold-battle.md](../scaffold-battle.md), *Scouts*. The
screen: [../ui/space.md](../ui/space.md).

## Rules

**When.** On the calendar, while a timeline runs: the day's last step (`timeline::tick`, right
after the calendar moves a day, before the arrival check) and each day of a retirement's gap,
one by one (`timeline::on_retire`). The alert level and production run from a timeline's first
day (timeline 1's: the reveal, 325). The day's order: escapes,
a wave, production, scouts' jumps, warships' targets and trips, fire, intel, the alert level.

**Units are battle rows.** A scout type is an enemy row of `configs/battle.json` with `"scout":
true` and no abilities: **Scout** (small and fast) and **Surveyor** (bigger, slower). A scout
has no weapons: it never harms Earth or its ships. Earth's warships are the battle's ship rows:
`warships.start` (Picket, Cutter) from the start, the others once an Earth Tech `ship` row
opens them (232, [earth_tech.md](earth_tech.md)). The calendar reads these rows
(`battle::shipped`, the file built in) by two conversions, below, so a scout fight and the
arrival's battle play the same rows.

**Waves.** The first comes on `first_year`'s first day, every timeline. Each next one comes a
drawn number of days later, `wave_gap_min_years` to `wave_gap_max_years` years; none comes on
or after the arrival's day. A wave's size is drawn, `wave_min` to `wave_max`, but timeline 1's
first wave, which is always `first_wave_size` (a single scout). Each scout's type
is drawn evenly from the `scout_from` types whose year has come (Surveyors from 2180), and each
takes its own point. A scout's hull is its row's.

**Points** (241: no named places). Places are points in the battle field's units, Earth at the
origin. A scout's point is drawn in whole units from the box `area_half_width` either side of
Earth and `area_half_height` above and below it, at least `area_clear` from Earth's center, at
least `dart_min` from the scout's last point and at least `scout_spacing` from every other
scout's; after 64 draws it settles for the first that kept clear of Earth and of its last
point, else the first clear of Earth.

**Movement.** A scout stays at its point for a drawn `dwell_min_days` to `dwell_max_days`,
then darts to a new one. A trip takes the distance over `speed × travel_per_speed` days (its
row's battle speed), rounded up, at least one; under way, a scout can't be hit. A scout still
here `escape_years` after it came **teleports away** (first thing in the day). The screen
draws a dwelling scout drifting slowly round its point (display only).

**The alert level** (226) is a bar of `concern_max`. It runs from every timeline's first day
(timeline 1's: the reveal; a later one's: 2100), one rule for every timeline (325, Matt), and
starts at `concern_start` of the bar (0: no head start). Each day, after intel, it gains
`telescope_concern_per_day` while the Deep Space Telescope counts as completed (its
`telescope_alert` flag), plus, on a run's days only, each `concern_per_rank` axis's positive rank (Nationalist) times
its rate, plus `concern_per_scout_day` for each scout here (there is no base rate), × `earth_concern_growth_mult` (Cortex keys, [cortex.md](cortex.md); Society's track passive, +2% a node reached, [earth_tech.md](earth_tech.md)), up to the full bar. It never falls for any reason within a timeline, a
retirement included; the gap runs it day by day, the Telescope and the scouts adding (×
`gap_concern_growth_mult`, a Cortex talent's) and rank nothing (489, Matt: rank counts only while a run is played). A fall starts it
over with the timeline. The state keeps what built it (`concern_from`: the opening fill, each
day's rise split over that day's terms by share, a talent's one-off add), for the Space view's
alert hover; no rule reads it. **The Telescope's rate** is sized so a Telescope standing from a later
timeline's first day fills about 60% of the bar by the first scout (Matt, 326; room left under
the bar keeps Nationalist ranks worth having):
`telescope_concern_per_day ≈ 0.6 × concern_max / ((first_year − start_year) × days_per_year)`;
timeline 1's, standing from the reveal (2120), fills two thirds of that. Rebuilt late, it gives less. The screen shows the bar from the first scout on (display only).
**The Nationalist's rate** (489, Matt) is sized so rank 5 alone, with no Telescope or scouts and
before growth bonuses, fills the whole bar in 15 years of runs:
`concern_per_rank = concern_max / (15 × days_per_year × 5)`.

**Production, the shipyards and Earth ship tech** (Earth's side of the calendar: what it
builds, how fast, and how hard its ships hit) are their own page, [production.md](production.md).

**Targeting** is automatic; the player never directs a ship. A ship keeps its scout while it
lives; a free ship takes the scout here with the fewest ships (the earliest on a tie), so a
wave splits the fleet. A ship at rest away from its scout's point (where it is, or heads)
sets off, by its own speed as above; one with no scout here goes home; a ship under way
finishes its leg first.

**Fire.** Each warship at rest at its landed scout's point takes off its hull a day: its attacks'
strength over their targets (a second's fire on one target), times Earth's combat strength (ship tech's, [production.md](production.md))
and `fight_seconds_per_day` and its counter on the scout's type, and by each damage pair it
takes whose other type is also fighting that scout (238; positions aside), all divided by the swarm's
strength (`battle::coarse_hit`, the battle's own numbers at a coarse step). A scout at 0 is
destroyed. Scouts never fire back, so a
warship's hull only falls at the arrival.

**Intel.** After the fire, intel rises by `intel_per_scout_day` (× `intel_growth_mult`: Cortex keys and Fringe's track passive, −4% a node reached) for each scout here; while the
Swarm Jammer is complete (248, Fringe's capstone project) it then falls by
`jammer_intel_per_day`, never below 0. Its rank is
`floor(intel / intel_per_rank)`; the swarm's strength against human ships is
`intel_rank_mult ^ rank` (exact in `Fx`). It divides the calendar's fire, and at the arrival it
multiplies the swarm's hull and every ability's strength.

**The arrival** (232): the fleet fights the swarm's three waves, each a tick battle of the
battle rows, and production and the calendar's repair go on between them
([arrival.md](arrival.md)). Intel's strength scales the waves' hull and fire, and its rank adds
units. The timeline's record keeps its waves, the warships that met the arrival, intel rank,
swarm strength and scouts (each one's outcome, `here` for those left). Arrival waves 1 and 2 carry a
Scout and wave 3 a Surveyor (`configs/battle.json`).

**What carries.** A retirement changes nothing here: the gap runs it day by day (Earth Tech's
tracks grow in the gap, so `K` rises through it, and a `ship` row may open a type; the Nationalist rank-10
passive on Shipyard output stops on the day the fading score falls under it, 521); what the gap's days note (a wave, an
escape, an upgrade reached) opens the new run's Recent Activity, dated its day 0. A fall wipes it with the timeline: scouts,
intel, fleet, points, alert level; the next timeline's first wave is due on `first_year` again, and
its alert level starts at `concern_start` on its first day, the Telescope taken with the
timeline's other projects. The first
scout sets the career flag `scouts_seen` (kept): the **Space** tile and the Swarm card show
from then on.

**Story.** A `scouts` scene trigger (`content/scenes.json`, as 215's year and fall beats) fires
once a wave: timeline 1's first wave plays the First Contact slides, which end on the Space
screen; a later timeline's first wave a modal (The Scouts Return); the second wave a modal
(More Scouts) once a career (`once`, 357), in the first timeline whose scouts reach it; every
other wave only its activity line ("Flight 4 has arrived: 3 scouts"). A
`scout_kills` trigger fires once a scout destroyed, its scene once a career: The First Kill
(naming the Resonator) comes at the first scout destroyed in play in any timeline (Matt,
Dec 5; 261). A timeline with no kill in play still reaches the battle unintroduced.

## Actions

None: scouts, production and targeting run on their own.

## Params

<!-- params:scouts -->
| Param | Baseline | Range | Meaning |
|---|---|---|---|
| `first_year` | 2160 | 0 to 100000 | The first wave of scouts comes on this year's first day, every timeline. |
| `wave_gap_min_years` | 7 | 1 to 1000 | The least years from one wave of scouts to the next (drawn, in days). |
| `wave_gap_max_years` | 9 | 1 to 1000 | The most years from one wave of scouts to the next. |
| `wave_min` | 1 | 1 to 20 | The fewest scouts in a wave (drawn). |
| `wave_max` | 4 | 1 to 20 | The most scouts in a wave. |
| `first_wave_size` | 1 | 1 to 20 | Timeline 1's first wave is this many scouts, never drawn. |
| `scout_from` | scout 2160, surveyor 2180 | 0 to 100000 | Each scout type (a scout row of the battle config) and the year it can first come; a wave's scouts each take one of the types come by then, evenly. |
| `dwell_min_days` | 60 | 1 to 100000 | The fewest days a scout stays at its point before it darts to another (drawn). |
| `dwell_max_days` | 150 | 1 to 100000 | The most days a scout stays at its point. |
| `area_half_width` | 720 | 1 to 100000 | A scout's points are drawn from a box round Earth this many field units either side of it. |
| `area_half_height` | 500 | 1 to 100000 | The box's field units above and below Earth. |
| `area_clear` | 340 | 0 to 100000 | A scout's point is at least this many field units from Earth's center (clear of its disc as drawn). |
| `dart_min` | 420 | 0 to 100000 | A scout darts to a point at least this many field units from its last. |
| `scout_spacing` | 220 | 0 to 100000 | A new point is at least this many field units from every other scout's, where the box has room. |
| `escape_years` | 7 | 1 to 1000 | A scout not destroyed this many years after it came teleports away. |
| `intel_per_scout_day` | 1 | 0 to 1000000 | Intel each scout alive adds a day. |
| `intel_per_rank` | 5475 | 0.000001 to 1000000000 | Intel per rank: the rank is intel over this, rounded down. |
| `intel_rank_mult` | 1.1 | 1 to 10 | Each intel rank multiplies the swarm's strength against human ships by this. |
| `jammer_intel_per_day` | 6 | 0 to 1000000 | Intel the Swarm Jammer (Fringe's capstone project, once complete) removes a day, never below 0. |
| `concern_max` | 10000 | 0.000001 to 1000000000 | The alert level's bar when full: warship output is shipyard output times the alert level over this. |
| `concern_start` | 0 | 0 to 1 | The fraction of the bar the alert level starts at, on a timeline's first day (timeline 1's: the reveal). |
| `telescope_concern_per_day` | 0.274 | 0 to 1000000 | Alert level the Deep Space Telescope adds a day while it counts as completed: sized so one standing from a later timeline's first day fills about 60% of the bar by `first_year`. |
| `concern_per_rank` | nationalist 0.3653 | 0 to 1000000 | Alert level added a day per positive rank of each named ideology axis, on the days a run is played (a retirement gap's days add none). |
| `concern_per_scout_day` | 10 | 0 to 1000000 | Alert level each scout alive adds a day. |
| `production_base` | 600 | 0 to 1000000000 | Shipyard output's ship points a year at 2100's start, before multipliers (warship output is shipyard output times the alert level's fill). |
| `production_growth` | 24 | 0 to 1000000000 | Ship points a year shipyard output gains each calendar year from 2100 (by the calendar: a year's output is the same in every timeline). |
| `launch_bonus_max` | 0.25 | 0 to 100 | Shipments raise shipyard output (270): its most extra share from this timeline's launches (0.25 is +25%), approached, never reached. |
| `launch_bonus_half` | 60 | 0.000001 to 1000000000 | The timeline's launches (each weighted by how full it was) that give half of `launch_bonus_max`. |
| `last_credits_points` | 0.27 | 0 to 1000000 | Ship points each credit left at a retirement gives Earth's shipyards (526; 528: about three quarters of what a credit's worth buys as the player's own ships, averaged over the classes). |
| `fight_seconds_per_day` | 0.0075 | 0 to 86400 | A calendar day at a scout's point is this many seconds of a warship's battle fire (its attacks' strength over their targets, a second). |
| `travel_per_speed` | 0.35 | 0.000001 to 1000000 | Field units a calendar day per unit of a unit's battle speed. |
<!-- /params -->

## Content

`configs/battle.json`: the `scout` and `surveyor` enemy rows and `warships` (combat
strength, each type's build days, the start's types, the production draw's placeholder
weights);
`content/scenes.json`: `scouts_first`, `scouts_return`, `scouts_wave`, `scout_first_kill`; `content/nav.json`: the
`space` tile. Fixed in code (`scouts.rs`): the flags `scouts_seen`, `swarm_jammer`, `telescope_alert`
and `yards_fed` ([production.md](production.md)), home at the origin, and a point's 64 draws (a search bound).
