# Scouts (module `scouts`, variant `draft`)

The swarm's scouts before the arrival, its intel, and Earth's warships (225; Matt's rulings of
2026-12-03, [../rulings/act2.md](../rulings/act2.md)). **Every number is a placeholder**; the
scaffold is the point. Its pacing relations: [../scaffold-battle.md](../scaffold-battle.md), *Scouts*. The
screen: [../ui/space.md](../ui/space.md).

## Rules

**When.** On the calendar, while a timeline runs: the day's last step (`timeline::tick`, right
after the calendar moves a day, before the arrival check) and each day of a retirement's gap,
one by one (`timeline::on_retire`). In timeline 1 nothing of it runs before the first wave; in
a later one Earth concern and production run from its first day. The day's order: escapes,
a wave, production, scouts' jumps, warships' targets and trips, fire, intel, Earth concern.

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

**Earth concern** (226) is a bar of `concern_max`. It appears in timeline 1 the day the first
wave comes, and in every later timeline on its first day (2100); it
starts at `concern_start` of the bar. Each day, after intel, it gains `concern_per_day`, plus
each `concern_per_rank` axis's positive rank (Nationalist) times its rate, plus
`concern_per_scout_day` for each scout here, × Cortex keys ([cortex.md](cortex.md)), up to the full bar. It never falls, a retirement
leaves it (the gap runs it day by day, with the retired run's ranks), and a fall starts it
over with the timeline.

**Production** runs while the bar does: in timeline 1 from the first wave, in a later one from
its first day. Each day Earth banks `K × fill / days_per_year` ship points, `fill` the bar's
concern over `concern_max`.
**Earth production** `K` (Matt, 255; `scouts::points_per_year`) is its own curve by the calendar,
not Earth Tech's points: `K = (production_base + Σ production_growth × G × years) × L`, the sum
over the stretches since 2100 (calendar day 0), `G` the growth multiplier in force through
each (`earth_production_growth_mult`, Industry's growth rows, [earth_tech.md](earth_tech.md)) and
`L` the level multiplier (`earth_production_mult`: Total Mobilization, Industry Axiom, a Cortex capstone) applied at once.
The state keeps the figure banked on the day `G` last changed (`Swarm::production`, `production_day`, `production_growth`): a
timeline starts it at its first day's `production_base + production_growth × years`, and each
calendar day (the gap's too), before production, a changed `G` banks the stretch at the old
one and runs the new from that day, so a growth row reached changes the slope, never the
figure. The Space screen shows the output `K × fill`, and in its dropdown the base, the
years' growth, the growth a year now with its rows, and the level multiplier.
**The shipyards** (250, `battle::fleet::yard_day`): each ship type takes its own
`warships.build_days` (255; `configs/battle.json`, placeholders, small ships about 2-3 years
and big about 3-4) to build, drawing `cost / build_days` a day. The day's points join the bank of points no ship has drawn
(`Swarm::points`); each ship under construction (`Swarm::building`), oldest keel first,
draws its day's share from it (never past its cost, never more than the bank holds); then,
while the bank covers the next ship's day's share, its keel is laid and draws that share at
once. A ship paid in full joins the fleet at home (Earth, the origin) at its row's full hull,
that day. So output is never left idle past a day's share, more output builds more ships at
once, and only the newest keel can fall short of its share (the screen gives each keel's ETA
at today's output, a finished keel's draw passing to the younger). The day's share rounds
down (`keel_rate`, the one `Fx` floor), so a ship fed at that share takes `build_days + 1`
days, its last day drawing the remainder (252's deferred row: round up, or keep).
**The next ship is drawn** (236; the player never chooses), seeded from the game's
`warships` stream, from the open types: type `t` with weight `warships.draw.weight[t] /
cost[t]` (`configs/battle.json`, every weight a placeholder; `battle::fleet::draw`). So cheap
ships come more often than dear ones, and each type a track opens joins the pool, crowding
out the start's pair (255: track points no longer weight the draw). The drawn ship waits (`Swarm::next`) for its
keel, and the next is drawn once it is laid. The fleet is cumulative. AEGIS (248), never drawn (weight 0),
joins only from its global project ([earth_tech.md](earth_tech.md), *Capstones*). A launch and
a wave's close (its last scout gone, destroyed or teleported away) are noted (`warships
launched_<type>`, `scouts cleared_<wave>`): the screen's banners (250).

**Earth ship tech** (250): human ships' combat strength is `warships.combat_strength` times
`warship_strength_mult`, the product of the Space track's ship tech rows held (×1.1 each,
placeholders; [earth_tech.md](earth_tech.md)), mirroring intel's strength on the swarm. It
multiplies the calendar's fire (below) and, at the arrival, every ship's hull and fire
([arrival.md](arrival.md)). A ship's hull is kept before it, so an upgrade lifts ships
already built.

**Targeting** is automatic; the player never directs a ship. A ship keeps its scout while it
lives; a free ship takes the scout here with the fewest ships (the earliest on a tie), so a
wave splits the fleet. A ship at rest away from its scout's point (where it is, or heads)
sets off, by its own speed as above; one with no scout here goes home; a ship under way
finishes its leg first.

**Fire.** Each warship at rest at its landed scout's point takes off its hull a day: its attacks'
strength over their targets (a second's fire on one target), times Earth's combat strength (ship tech's, above)
and `fight_seconds_per_day` and its counter on the scout's type, and by each damage pair it
takes whose other type is also fighting that scout (238; positions aside), all divided by the swarm's
strength (`battle::coarse_hit`, the battle's own numbers at a coarse step). A scout at 0 is
destroyed. Scouts never fire back, so a
warship's hull only falls at the arrival.

**Intel.** After the fire, intel rises by `intel_per_scout_day` (× `intel_growth_mult`) for each scout here; while the
Swarm Jammer is complete (248, Fringe's capstone project) it then falls by
`jammer_intel_per_day`, never below 0. Its rank is
`floor(intel / intel_per_rank)`; the swarm's strength against human ships is
`intel_rank_mult ^ rank` (exact in `Fx`). It divides the calendar's fire, and at the arrival it
multiplies the swarm's hull and every ability's strength.

**The arrival** (232): the fleet fights the swarm's three waves, each a tick battle of the
battle rows, and production and the calendar's repair go on between them
([arrival.md](arrival.md)). Intel's strength scales the waves' hull and fire, and its rank adds
units. The timeline's record keeps its waves, the warships that met the arrival, intel rank,
swarm strength and scouts (each one's outcome, `here` for those left). Arrival wave 2 carries a
Scout and wave 3 a Surveyor (`configs/battle.json`).

**What carries.** A retirement changes nothing here: the gap runs it day by day (Earth Tech's
tracks grow in the gap, so `K` rises through it, and a `ship` row may open a type); what the gap's days note (a wave, an
escape, an upgrade reached) opens the new run's Recent Activity, dated its day 0. A fall wipes it with the timeline: scouts,
intel, fleet, points, concern; the next timeline's first wave is due on `first_year` again, and
its concern bar starts at `concern_start` on its first day. The first
scout sets the career flag `scouts_seen` (kept): the **Space** tile and the Swarm card show
from then on.

**Story.** A `scouts` scene trigger (`content/scenes.json`, as 215's year and fall beats) fires
once a wave: timeline 1's first wave plays the First Contact slides, which end on the Space
screen; every later wave, in any timeline, a modal (The Scouts Return's still draft). A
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
| `concern_max` | 10000 | 0.000001 to 1000000000 | Earth concern's bar when full: warship output is Earth production times concern over this. |
| `concern_start` | 0.1 | 0 to 1 | The fraction of the bar Earth concern starts at (timeline 1's first scout; a later timeline's first day). |
| `concern_per_day` | 0.1 | 0 to 1000000 | Earth concern added each day once the bar runs. |
| `concern_per_rank` | nationalist 1 | 0 to 1000000 | Earth concern added a day per positive rank of each named ideology axis. |
| `concern_per_scout_day` | 10 | 0 to 1000000 | Earth concern each scout alive adds a day. |
| `production_base` | 300 | 0 to 1000000000 | Earth production's ship points a year at 2100's start, before multipliers (warship output is production times concern's fill). |
| `production_growth` | 12 | 0 to 1000000000 | Ship points a year Earth production gains each calendar year from 2100, before growth rows (by the calendar: a year's production is the same in every timeline). |
| `fight_seconds_per_day` | 0.0075 | 0 to 86400 | A calendar day at a scout's point is this many seconds of a warship's battle fire (its attacks' strength over their targets, a second). |
| `travel_per_speed` | 0.35 | 0.000001 to 1000000 | Field units a calendar day per unit of a unit's battle speed. |
<!-- /params -->

## Content

`configs/battle.json`: the `scout` and `surveyor` enemy rows and `warships` (combat
strength, each type's build days, the start's types, the production draw's placeholder
weights);
`content/scenes.json`: `scouts_first`, `scouts_return`, `scouts_wave`, `scout_first_kill`; `content/nav.json`: the
`space` tile. Fixed in code (`scouts.rs`): the `scouts_seen` flag, home at the origin, and a
point's 64 draws (a search bound).
