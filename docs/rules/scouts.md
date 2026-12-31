# Scouts (module `scouts`, variant `draft`)

The swarm's scouts before the arrival, its intel, and Earth's warships (225; Matt's rulings of
2026-12-03, [../rulings/scouts.md](../rulings/scouts.md)). **Every number is a placeholder**; the
scaffold is the point. Its pacing relations: [../scaffold-battle.md](../scaffold-battle.md), *Scouts*. The
screen: [../ui/space.md](../ui/space.md).

## Rules

**When.** On the calendar, while a timeline runs: the day's last step (`timeline::tick`, right
after the calendar moves a day, before the arrival check) and each day of a retirement's gap,
one by one (`timeline::on_retire`). The alert level and production run from a timeline's first
day (timeline 1's: the reveal, 325). The day's order:
a wave, production, scouts' jumps, warships' targets and trips, fire, intel, the alert level.

**Units are battle rows.** A scout type is an enemy row of `configs/battle.json` with `"scout":
true` and no abilities: **Scout** (small and fast) and **Surveyor** (bigger, slower). A scout
has no weapons: it never harms Earth or its ships. Earth's warships are the battle's ship rows:
Earth builds `warships.start` (Picket) until an Earth Tech `ship` row opens a colored type
([production.md](production.md)), and the player adds their own ([projects-ships.md](projects-ships.md)). The calendar reads these rows
(`battle::shipped`, the file built in) by two conversions, below, so a scout fight and the
arrival's battle play the same rows.

**Waves.** The first comes on `first_year`'s first day, every timeline. Each next one comes a
drawn number of days later, `wave_gap_min_years` to `wave_gap_max_years` years; none comes on
or after the arrival's day. A wave's size is drawn, `wave_min` to `wave_max`, but timeline 1's
first wave, which is always `first_wave_size` (a single scout). **At most `scouts_max` scouts are here at once**
(608, Matt): a wave brings only as many as there is room for. One that finds no room doesn't come and nothing tells it;
the days to the next are drawn as ever, and the next to come takes its number. Each scout's type
is drawn evenly from the `scout_from` types whose year has come (Surveyors from 2180), and each
takes its own point. A scout's hull is its row's.

**Points** (241: no named places). Places are points in the battle field's units, Earth at the
origin. A scout's point is drawn in whole units from the box `area_half_width` either side of
Earth and `area_half_height` above and below it, at least `area_clear` from Earth's center, at
least `dart_min` from the scout's last point and at least `scout_spacing` from every other
scout's; after 64 draws it settles for the first that kept clear of Earth and of its last
point, else the first clear of Earth.

**Movement.** A scout stays at its point for a drawn `dwell_min_days` to `dwell_max_days`,
then darts to a new one. A trip, a scout's or a ship's, takes the distance over `speed ×
travel_per_speed` days (its row's battle speed), rounded up, at least one: about a week for a
light ship's from Earth. **A scout never leaves** (608, Matt): it stays until it is destroyed. The screen
draws a dwelling scout drifting slowly round its point (display only).

**The alert level** (226) is a bar of `concern_max`. It runs from every timeline's first day
(timeline 1's: the reveal), one rule for every timeline (325, Matt), and
starts at `concern_start` of the bar (0: no head start). Each day, after intel, it gains
`telescope_concern_per_day` while the Deep Space Telescope counts as completed (its
`telescope_alert` flag), plus, on a run's days only, each `concern_per_rank` axis's positive rank (Nationalist) times
its rate, plus `concern_per_scout_day` for each scout here (there is no base rate), × `earth_concern_growth_mult` (Cortex keys, [cortex.md](cortex.md); Society's track passive, +2% a node reached, [earth_tech.md](earth_tech.md)), up to the full bar. It never falls for any reason within a timeline, a
retirement included; the gap runs it day by day, the Telescope and the scouts adding (×
`gap_concern_growth_mult`, a Cortex talent's) and rank nothing (489, Matt: rank counts only while a run is played). A fall starts it
over with the timeline. The state keeps what built it (`concern_from`: the opening fill, each
day's rise split over that day's terms by share, a talent's one-off add), for the Space view's
alert hover; no rule reads it. **The Telescope's rate** is sized so a Telescope standing from a
timeline's first day (timeline 1's always is) fills about 50% of the bar by the first scout (Matt, 598; room left under
the bar keeps Nationalist ranks worth having):
`telescope_concern_per_day ≈ 0.5 × concern_max / ((first_year − act2_year) × days_per_year)`.
Rebuilt late, it gives less. The screen shows the bar from the first scout on (display only).
**The Nationalist's rate** (489, Matt) is sized so rank 5 alone, with no Telescope or scouts and
before growth bonuses, fills the whole bar in 15 years of runs:
`concern_per_rank = concern_max / (15 × days_per_year × 5)`.

**Production, the shipyards and Earth ship tech** (Earth's side of the calendar: what it
builds, how fast, and how hard its ships hit) are their own page, [production.md](production.md).

**Targeting** is automatic; the player never directs a ship. A ship keeps its scout while it
lives; a free ship takes the scout here with the fewest ships (the earliest on a tie), so a
wave splits the fleet. **A ship makes one trip to its scout** (596, Matt), as long as its own
speed takes to the scout's point when it sets off (where the scout is, or heads). A scout that darts
doesn't lengthen it: when the trip ends the ship is on its scout, wherever that is, and it
stays on it, through every dart, until the scout is destroyed. Then the ship
takes another scout, or goes home, by one trip from there (the dart's end, if the scout goes mid-dart); one still under way when its scout
goes turns at once, from the place it had reached (a straight line's share of the way).

**Timeline 1's first scout waits for the player** (608, Matt): if it comes in a retirement's gap, no ship hunts it until
the next run begins, so its kill never follows First Contact at once. Its intel and alert level count
as usual. That one scout only: any other is hunted through a gap (a second flight in the same one too), and so is this one in a later gap.

**Fire.** Each warship on a scout takes hull off it every day, a dart's days included: its attacks'
strength over their targets (a second's fire on one target), times Earth's combat strength (ship tech's, [production.md](production.md))
and `fight_seconds_per_day` (every color does normal damage to a scout; `battle::coarse_hit`, the battle's own numbers
at a coarse step). The swarm's intel doesn't lessen it (608, Matt): only the arrival's waves, their scouts too, are
stronger for it. A scout at 0 is
destroyed. Scouts never fire back, so a
warship's hull only falls at the arrival.

**Intel.** After the fire, intel rises by `intel_per_scout_day` (× `intel_growth_mult`: Cortex keys and Fringe's track passive, −4% a node reached) for each scout here; while the
Swarm Jammer is complete (248, Fringe's capstone project) it then falls by
`jammer_intel_per_day`, never below 0. Its rank is
`floor(intel / intel_per_rank)`; the swarm's strength against human ships is
`intel_rank_mult ^ rank` (exact in `Fx`). At the arrival it
multiplies the swarm's hull and every ability's strength; before that it does nothing.

**The arrival** (232): the fleet fights the swarm's three waves, each a tick battle of the
battle rows, and production and the calendar's repair go on between them
([arrival.md](arrival.md)). Intel's strength scales the waves' hull and fire and nothing else. The timeline's record keeps its waves, the warships that met the arrival, intel rank,
swarm strength and scouts (each one's outcome, `here` for those left). Arrival waves 1 and 2 carry a
Scout and wave 3 a Surveyor (`configs/battle.json`).

**What carries.** A retirement changes nothing here: the gap runs it day by day (Earth Tech's
tracks grow in the gap, so `K` rises through it, and a `ship` row may open a type; the Nationalist rank-10
passive on Shipyard output stops on the day the fading score falls under it, 521); what the gap's days note (a wave, a
scout destroyed, an upgrade reached) opens the new run's Recent Activity, dated its day 0. A fall wipes it with the timeline: scouts,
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
| `scouts_max` | 4 | 1 to 20 | The most scouts here at once: a wave brings only what there is room for, and none comes where there is no room. |
| `intel_per_scout_day` | 1 | 0 to 1000000 | Intel each scout alive adds a day. |
| `intel_per_rank` | 5475 | 0.000001 to 1000000000 | Intel per rank: the rank is intel over this, rounded down. |
| `intel_rank_mult` | 1.14 | 1 to 10 | Each intel rank multiplies the swarm's strength against human ships by this. |
| `jammer_intel_per_day` | 6 | 0 to 1000000 | Intel the Swarm Jammer (Fringe's capstone project, once complete) removes a day, never below 0. |
| `concern_max` | 10000 | 0.000001 to 1000000000 | The alert level's bar when full: warship output is shipyard output times the alert level over this. |
| `concern_start` | 0 | 0 to 1 | The fraction of the bar the alert level starts at, on a timeline's first day (timeline 1's: the reveal). |
| `telescope_concern_per_day` | 0.3425 | 0 to 1000000 | Alert level the Deep Space Telescope adds a day while it counts as completed: sized so one standing from a timeline's first day fills about 50% of the bar by `first_year`. |
| `concern_per_rank` | nationalist 0.3653 | 0 to 1000000 | Alert level added a day per positive rank of each named ideology axis, on the days a run is played (a retirement gap's days add none). |
| `concern_per_scout_day` | 10 | 0 to 1000000 | Alert level each scout alive adds a day. |
| `production_base` | 750 | 0 to 1000000000 | Shipyard output's ship points a year at 2100's start, before multipliers (warship output is shipyard output times the alert level's fill). |
| `production_growth` | 30 | 0 to 1000000000 | Ship points a year shipyard output gains each calendar year from 2100 (by the calendar: a year's output is the same in every timeline). |
| `launches_per_percent` | 8 | 0.0001 to 1000000 | Shipments raise shipyard output (270, 550): 1% for every this many of the timeline's launches (each weighted by how full it was), with no ceiling. |
| `last_credits_points` | 0.04 | 0 to 1000000 | Ship points each credit left at a retirement gives Earth's shipyards (526; 528: less than a credit's worth buys as the player's own ships, AEGIS aside). |
| `fight_seconds_per_day` | 0.0016 | 0 to 86400 | A day a warship is on a scout is this many seconds of a warship's battle fire (its attacks' strength over their targets, a second). |
| `travel_per_speed` | 1.1 | 0.000001 to 1000000 | Field units a calendar day per unit of a unit's battle speed. |
<!-- /params -->

## Content

`configs/battle.json`: the `scout` and `surveyor` enemy rows and `warships` (combat
strength, the start's type);
`content/scenes.json`: `scouts_first`, `scouts_return`, `scouts_wave`, `scout_first_kill`; `content/nav.json`: the
`space` tile. Fixed in code (`scouts.rs`): the flags `scouts_seen`, `swarm_jammer`, `telescope_alert`
and `yards_fed` ([production.md](production.md)), home at the origin, and a point's 64 draws (a search bound).
