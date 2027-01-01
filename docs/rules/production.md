# The alert level, shipyard output, the shipyards and ship tech (module `scouts`)

Earth's side of the calendar before the arrival (225, 250, 255; split from
[scouts.md](scouts.md) in 270): the alert level, what Earth builds, how fast, and how hard its ships hit. Its
params are the `scouts` module's ([scouts.md](scouts.md), *Params*); the scouts its ships hunt:
[scouts.md](scouts.md). **Every number is a
placeholder.** The screen: [../ui/space.md](../ui/space.md).

## Rules

**The alert level** (226) is a bar of `concern_max`. It runs from every timeline's first day
(timeline 1's: the reveal), one rule for every timeline (325, Matt), and
starts at `concern_start` of the bar (0: no head start). Each day, after intel, it gains
`telescope_concern_per_day` while the Deep Space Telescope counts as completed (its
`telescope_alert` flag), plus, on a run's days only, each `concern_per_rank` axis's positive rank (Nationalist) times
its rate, plus `concern_per_scout_day` for each scout here, plus what the day's Warn Earth runs add (below; there is no base rate), × `earth_concern_growth_mult` (Cortex keys, [cortex.md](cortex.md); Society's track passive, +2% a node reached, [earth_tech_rows.md](earth_tech_rows.md)), up to the full bar. It never falls for any reason within a timeline, a
retirement included; the gap runs it day by day, the Telescope and the scouts adding (×
`gap_concern_growth_mult`, a Cortex talent's) and rank nothing (489, Matt: rank counts only while a run is played). A fall starts it
over with the timeline. The state keeps what built it (`concern_from`: the opening fill, each
day's rise split over that day's terms by share, a talent's one-off add), for the Space view's
alert hover; no rule reads it. **The Telescope's rate** is sized so a Telescope standing from a
timeline's first day (timeline 1's always is) fills about 25% of the bar by the first scout (Matt, 658; room left under
the bar keeps Nationalist ranks and Warn Earth worth having):
`telescope_concern_per_day ≈ 0.25 × concern_max / ((the first flight's year − act2_year) × days_per_year)`.
Rebuilt late, it gives less. The screen shows the bar from timeline 1's first scout on, and in every later
timeline from its first day (display only; `scouts_seen`).
**Warn Earth** (Matt, 658; `scouts::warn`): each run of the command adds its row's `alert` × `earth_concern_growth_mult`
at once, up to the full bar. It is open from every later timeline's first day (the `later_timeline` flag) and needs no
research. With the bar full a run is done and costs nothing ([commands.md](commands.md), *Warn Earth*). It has its own
line in what built the bar and in the day's rise (the last day's runs).
**The Nationalist's rate** (489, Matt) is sized so rank 5 alone, with no Telescope or scouts and
before growth bonuses, fills the whole bar in 15 years of runs:
`concern_per_rank = concern_max / (15 × days_per_year × 5)`.

**Production** runs while the bar does: from a timeline's first day (timeline 1's: the reveal). Each day Earth banks `K × fill / days_per_year` ship points, `fill` the alert
level over `concern_max`.
**Shipyard output** `K` (Matt, 255; `scouts::points_per_year`) is its own curve by the calendar,
not Earth Tech's points: `K = (production_base + production_growth × years) × L` (658, Matt: flatter than
before, with the same total over a full-bar timeline, so the years before the scouts count for more), `years`
the calendar years since 2100 (calendar day 0), and `L` the level multiplier
(`earth_production_mult`: Total Mobilization, the Industry track's lever, the Orbital Drydock's copies
([projects-rows.md](projects-rows.md)), **shipments**, below, a Cortex talent, the Nationalist rank-10 passive, [ideology.md](ideology.md), [Achievements](achievements.md) row 4) applied at once. The state keeps the figure set on the timeline's first
day (`Swarm::production`, `production_day`) and adds `production_growth` a year from there
(`scouts::production_before_levels`). The Space screen shows the output `K × fill`, and in its
dropdown the base, the years' growth, the growth a year now, and the level multiplier's
sources, each a line.
**Shipments raise shipyard output** (Matt, Dec 5; 270; `scouts::launch_factor`): one of `L`'s
sources is `1 + N / (100 × launches_per_percent)`, with no ceiling (550), `N` the timeline's launches
(`Timeline::launches`), a pad's or the Mass Driver's, each weighted by how full it was (its cargo over a full load, at most
1: [shipments.md](shipments.md)). A bonus, never required: what a launch pays (demand,
Promote, prices) doesn't enter it. It is the reward of the quest Feed the Shipyards (299: the
`yards_fed` flag, kept for good; `scouts::launches_count`): before that quest is done it is ×1
and its line is hidden; once done, all the timeline's launches count at once, and every later
timeline counts from day 0. `N` counts from the timeline's start (timeline 1's: the reveal),
survives retirements and goes with a fall. At 8 (Matt, 550) every 8 full
launches give +1%: 800 double the output, 8,000 give ×11. This is how a bigger economy helps the
fleet in every timeline; Earth never builds more for having lost. Its line in the dropdown, "Shipments: N
launches this timeline" with its factor, shows once the quest is done (×1 before a launch);
the Industry track's passive has its line too ("Industry track, N nodes reached").
**The shipyards** (250, `battle::fleet::Yard::day`): each ship takes its class's own
`build_days` (255; `configs/battle.json`, placeholders: a light under 3 years, a heavy about 3.5)
to build, drawing `cost / build_days` a day. The day's points join the bank of points no ship has drawn
(`Swarm::points`); each ship under construction (`Swarm::building`), oldest keel first,
draws its day's share from it (never past its cost, never more than the bank holds); then,
while the bank covers the next ship's day's share, its keel is laid and draws that share at
once. A ship paid in full joins the fleet at home (Earth, the origin) at its row's full hull,
that day. So output is never left idle past a day's share, more output builds more ships at
once, and only the newest keel can fall short of its share (the screen gives each keel's ETA
at today's output, a finished keel's draw passing to the younger). The day's share rounds
up to the next `Fx` step (`keel_rate`, 297), so a ship fed at that share takes exactly
`build_days` days, its last day drawing the remainder.
**A retired run's last credits** (Matt, Dec 27; 526; `scouts::send_last_credits`): a
retirement, by hand, a program's or forced, turns the whole credits still held into ship points at
`last_credits_points` each and adds them to the bank, before the gap's days run. Once, as they
are: neither the alert level nor the output's multipliers touch them. It takes the Ships group
open ([projects-ships.md](projects-ships.md)), so a class Earth Tech has opened this timeline, timeline 1 included (625), and no arrival yet; otherwise the credits are lost,
as goods and science always are, and a timeline's end sends nothing. No record, achievement or
speculator wave counts them. The points still unspent (`Swarm::sent`) are drawn by ships
under construction after the day's output (528): output is drawn first, oldest ship first, and
they fill what the ships are still short of, each up to its own share. They lay no keel, and
output lays none it would not have laid without them. Any left at the arrival are drawn between its waves, and go with the timeline. The
Retirement page and the run summary say what is sent, the points on hover; the Shipyards card
gives the timeline's total and what is unspent.
**What Earth builds** (Matt, 542, in place of 236's draw; the player never chooses;
`battle::fleet::next_type`): each new keel is of the open type the yards have spent the fewest
ship points on this timeline, the first in the config's order on a tie (`Swarm::spent`, a ship's whole
cost counted as its keel is laid). So every open type gets an equal part of the points: with
one light open the yards build only it, and a heavy comes a third as often as a light. A type a
track opens joins level with the least of the others, so it catches nothing up. Earth
builds Pickets only until a colored type is open (`earth_tech::open_ships`): the type Picket is
`warships.start`'s. The player's own ships don't count in it. The fleet is cumulative. AEGIS (248), which Earth never builds,
joins only from its global project ([earth_tech_rows.md](earth_tech_rows.md), *Capstones*). A launch and
a wave's close (its last scout destroyed) are noted (`warships
launched_<type>`, `scouts cleared_<wave>`): the screen's banners (250). A launch before the
career's first scout (`scouts_seen`: timeline 1's, whose yards build from the reveal) is not
noted (Matt, Dec 11; 330).

**Earth ship tech** (250): human ships' combat strength is `warships.combat_strength` times
`warship_strength_mult`, today only the Aerospace track's lever (+2% a node,
`content/earth_tech_tracks.json`; no row or Axiom feeds it yet; [earth_tech_rows.md](earth_tech_rows.md),
*Track levers*), mirroring intel's strength on the swarm. It
multiplies the calendar's fire ([scouts.md](scouts.md), *Fire*) and, at the arrival, every ship's hull and fire
([arrival.md](arrival.md)). A ship's hull is kept before it, so an upgrade lifts ships
already built.
