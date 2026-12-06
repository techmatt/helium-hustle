# Earth production, the shipyards and ship tech (module `scouts`)

Earth's side of the calendar before the arrival (225, 250, 255; split from
[scouts.md](scouts.md) in 270): what Earth builds, how fast, and how hard its ships hit. Its
params are the `scouts` module's ([scouts.md](scouts.md), *Params*); the bar it reads, Earth
concern, and the scouts its ships hunt: [scouts.md](scouts.md). **Every number is a
placeholder.** The screen: [../ui/space.md](../ui/space.md).

## Rules

**Production** runs while the bar does: in timeline 1 from the first wave, in a later one from
its first day. Each day Earth banks `K × fill / days_per_year` ship points, `fill` the bar's
concern over `concern_max`.
**Earth production** `K` (Matt, 255; `scouts::points_per_year`) is its own curve by the calendar,
not Earth Tech's points: `K = (production_base + Σ production_growth × G × years) × L`, the sum
over the stretches since 2100 (calendar day 0), `G` the growth multiplier in force through
each (`earth_production_growth_mult`, Industry's growth rows, [earth_tech.md](earth_tech.md)) and
`L` the level multiplier (`earth_production_mult`: Total Mobilization, the Industry Axiom's add-on, the
Industry track's lever, **shipments**, below, a Cortex capstone) applied at once.
The state keeps the figure banked on the day `G` last changed (`Swarm::production`, `production_day`, `production_growth`): a
timeline starts it at its first day's `production_base + production_growth × years`, and each
calendar day (the gap's too), before production, a changed `G` banks the stretch at the old
one and runs the new from that day, so a growth row reached changes the slope, never the
figure. The Space screen shows the output `K × fill`, and in its dropdown the base, the
years' growth, the growth a year now with its rows, and the level multiplier's sources, each a line.
**Shipments build Earth's industry** (Matt, Dec 5; 270; `scouts::launch_factor`): one of `L`'s
sources is `1 + launch_bonus_max × N / (N + launch_bonus_half)`, `N` the timeline's launches
(`Timeline::launches`), each weighted by how full its pad was (cargo over a full pad's, at most
1: [shipments.md](shipments.md); none in Sandbox). A bonus, never required: what a launch pays (demand,
Promote, prices) doesn't enter it. It counts from the timeline's start (timeline 1's: the
reveal), survives retirements and goes with a fall. Its line in the dropdown, "Shipments: N
launches this timeline" with its factor, shows from the timeline's start (×1 before a launch);
the Industry track's passive has its line too ("Industry track, N nodes reached").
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
joins only from its global project ([earth_tech_rows.md](earth_tech_rows.md), *Capstones*). A launch and
a wave's close (its last scout gone, destroyed or teleported away) are noted (`warships
launched_<type>`, `scouts cleared_<wave>`): the screen's banners (250).

**Earth ship tech** (250): human ships' combat strength is `warships.combat_strength` times
`warship_strength_mult`, the product of the Aerospace track's ship tech rows held (×1.1 each,
placeholders), the Aerospace Axiom's add-on and the track's lever ([earth_tech.md](earth_tech.md),
*Track levers*), mirroring intel's strength on the swarm. It
multiplies the calendar's fire ([scouts.md](scouts.md), *Fire*) and, at the arrival, every ship's hull and fire
([arrival.md](arrival.md)). A ship's hull is kept before it, so an upgrade lifts ships
already built.
