# Earth Tech (module `earth_tech`, variant `placeholder`)

Act 2's research on Earth (224, redesigned in 248; Matt's rulings,
[../rulings/earth-tech.md](../rulings/earth-tech.md)): tracks that grow on their own (all but
Fringe), a funnel of unspent new science and the Proving Grounds feeding the tracks the player
ticks, and one table of upgrades the tracks reach in shared rows, each track
ending in a capstone. The rows and
their numbers are Matt's (271, [../rulings/earth-tech-grid.md](../rulings/earth-tech-grid.md)); the growth rates and
the track length are placeholders. The view: [../ui/earth-tech.md](../ui/earth-tech.md).

## Rules

**When.** Earth Tech runs while a timeline does: from Act 2's start in timeline 1 (the reveal,
Deep Space Telescope done) and from the first day of every later timeline. No project unlocks it; the nav
tile opens with the reveal. Nothing of it runs in Act 1, but every timeline starts each open passive track at
`track_start` (598, Matt; `earth_tech::start_tracks`), Earth's own work from 2100 to 2120: not
counted as made, times no gain key. Fringe starts at 0.

**Tracks** (`content/earth_tech_tracks.json`): Industry, Aerospace (id `space`), Society and Fringe. A track
is locked until it opens: it gains nothing and can't be ticked. A `requires` quest opens it
when done (none now). An `opens_with` scene (248: Fringe's, `quinn_forum`) opens it when that scene's `year` trigger comes: in a timeline within the
trigger's span (timeline 1) once the calendar reaches the scene's year, in every later
timeline from day 0. The year lives on the scene row only. (Its card, Fringe Research: [events-display.md](events-display.md), *Cards*.) A track with `passive: false`
(Fringe) has no passive growth and adds nothing to Focus's pool: Focus, Active and project
grants grow it.

**Growth** (Matt, 2026-12-04, [../rulings/act2.md](../rulings/act2.md)). Each
day's last step (`timeline::tick`, before the calendar moves):

- **Passive** (Earth's own research): every open passive track gains `passive_per_day`, plus an
  even share of what is added to Earth's total (`earth_tech::research_added`): by completed
  projects (444, `earth_research_per_day`, times completions: Deep Space Telescope 4 a day,
  Artificial Cognition 3, Laser Uplink 2, each Science Institute Grant 2 (448), the
  timeline's as each project is; Lasting research 2 (514), kept for good) and by the Cortex's five Knowledge Exchanges (449,
  `earth_research_add`: 3 each) and by the Rationalist rank (515,
  `ideology::research_added`: `research_per_rank` a day a positive rank). Every point a track gains
  (passive, Focus, Active, a grant, the gap) is × its Cortex gain key (`society_gain_mult`
  and its peers, `earth_tech::gain_mult`; [cortex.md](cortex.md), *Effects*) and ×
  `earth_tech_gain_mult` (Rationalist's rank-10 passive, [ideology.md](ideology.md); Second
  Wave Broken, [achievements.md](achievements.md)).
- **Focus:** while an open track is ticked ("checked"), each open passive track gives up
  `focus_share` of its passive, pooled, × the **Theorem's multiplier** (448; *Active*, below)
  and split evenly across the checked open tracks, Fringe among them (444). What a track keeps
  is not multiplied. `focus_share`
  (**Earth Tech control**, Matt 246) has two sources, at most 1 together: the **Earth Tech
  record's base**, `record_focus_max × E / (E + record_focus_half)` × its timeline's wave
  bonus, `E` the Earth Tech made in the record's ended timeline
  ([timeline-records.md](timeline-records.md); 0 in timeline 1) and completed projects' `focus_add` times completions (448: 0.01 a
  Science Institute Grant, so a share of 20% becomes 21%). Nothing checked: Focus redirects nothing and passive stays even.
- **Project grants** (248): each completed project's `earth_tech_per_day` reward adds its
  amount (times completions) to its track while the track is open: the Fringe Institute's,
  Fringe's branch project, 10 a day, `passive_per_day`'s rate. Like passive it is not counted
  as made and runs in the retirement gap, but Focus redirects none of it. A talent's
  `fund_society_add` adds to Society at each Fund.
- **Active:** the run's `earth_tech_points` stock (the funnel's and the Proving Grounds')
  times the **Theorem's multiplier** (`earth_tech::active_mult`, Focus's too), 1 plus the Cortex's
  `active_per_rank_add` × the positive ideology ranks summed over the axes, goes to Earth, split
  evenly across the **targets**: the ticked open tracks, or every open track when none is
  ticked.

Each split's shares round down; the last takes the remainder, so none is lost. A track's
points never fall. What Active sent (after the multiplier; not passive or Focus) is the
timeline's Earth Tech made (`Timeline.earth_tech_made`, the `earth_tech_points` condition and
the draft repel's measure, [timeline.md](timeline.md)).

**Pacing** (Matt, 444; [../rulings/earth-tech.md](../rulings/earth-tech.md)).
1 Earth Tech is 1 science. On its own Earth gets through about a third of each passive track by
the arrival, and Focus is the main lever on the tracks: what the player sends is mostly an
investment in the Earth Tech record, which raises Focus in later timelines. Passive alone
gives each open passive track `passive_per_day × days` by a day, the gap's days included (×
its gain key, 1 with no talent), so by the arrival `passive_per_day × days_per_year × Y`, `Y`
the timeline's 80 years, on top of its start: about 34% of a
track, up to 43% with the three projects standing from its first day, more with institutes and Knowledge Exchanges. Every track ends at its capstone (1,000,000, Fringe's too); points a track gets
past its capstone stay on it and reach nothing.
Shipyard output no longer reads the tracks ([production.md](production.md)). The second ship row of each track (Dreadnought, Ranger, Carrier) lies
in row 8, past half the track.

**The funnel** is a setting, `set_earth_tech_funnel {percent}`: 0 to 100 in steps of
`funnel_step` (a slider; with Metaprogramming a program's `send science` line sets it too, and
`focus` sets the ticks: [programs-verbs.md](programs-verbs.md)). While Earth Tech runs, once a day, after
programs, upkeep, projects and Scout Study (`earth_tech::send_science`; 606, Matt), Earth gets **that share of
what is left of the day's new science**: made less spent, never below 0, 1:1, into the `earth_tech_points`
stock, and nothing saved before. At 100%, making 10 a day: projects
taking 0, 6 or 15 leave Earth 10, 4 or 0.

- *Made* is everything passing `income::produce`, grants not; *spent* is every use.
- Research bought by hand between two days counts in the next day's send (`Run.new_science`);
  the breakdown lists it a day before.
- Science's breakdown lists "Sent to Earth Tech" last, the amount really sent (392, 606); Earth Tech's lists the
  same as "Science sent".

**The Proving Grounds** (`proving_grounds`, opened by the Proving Grounds Charter research,
shown from the reveal): a building that makes Earth Tech (481; more with a
Vigilance talent, [buildings.md](buildings.md), *Rates a talent changes*) and a little rent in credits
(the credit record's multiplier applies, as to every credit) for energy, no science.
Land limits how many: it takes the most of any building, as a Mass Driver segment does, at land's own price
([economy.md](economy.md)); its price grows more slowly than others' (269, untouched by the growth cut:
[buildings.md](buildings.md)). Numbers: [costs.md](costs.md).

**The row grid** (Matt, Dec 5; 268). Every track has the same `rows` rows, lined up across
tracks; row k's threshold is `track_total × (k / rows)^row_exponent` (`earth_tech::threshold`,
`math::scaled_pow_ratio`), so a track ends at `track_total`; `row_exponent` is 1 (289), so
the rows are evenly spaced, row k at `track_total × k / 12`. A content row names its row, not
a threshold; a track may leave a row empty (each does), and a row past `rows` is a
load error.

**Upgrades** (`content/earth_tech.json`, one table): each row
names a track, a `row` (rising within a track) and its effects: modifiers on existing keys ([README](README.md#modifiers)), a career
flag held while the row is (`career::flag_set`), a warship type Earth's yards may build
(`ship`, 232: [production.md](production.md)), an `axiom` (a Cortex branch's Axiom: [earth_tech_rows.md](earth_tech_rows.md)), and (271) a
modifier held only `when` a condition holds, a `command_output_add` and `science_per_scout`
([earth_tech_rows.md](earth_tech_rows.md), *Effect kinds*). A row without
parts may carry an **add-on** (268): a second, smaller effect held with it (the view's "+
add-on"). After each day's growth (and a retirement's send, and a pick) each
open track's rows are reached in row order once its points come to their thresholds. A **"Pick one" branch** (a row with `parts`)
reached waits for `earth_tech_pick {upgrade, part}` (or a program's `pick` line:
[programs-verbs.md](programs-verbs.md)): until then it gives nothing, but it doesn't hold up
its track (293): later rows are reached at their thresholds as usual. The pick holds for the
timeline. A reached row (a picked part) gives its effects; the
modifier source is the upgrade (`Source::EarthTech`). The calendar day each was reached is kept
for the view, and the timeline it was first reached in (`seen`).

**Tech level** (Matt, Dec 20; 431; `earth_tech::tech_level`, the view's `level` per track): the
grid positions a track has reached this timeline, 0 before the first and 12 at its capstone. A
level is a position, so an empty slot counts as any other: an open track's level is the last position its points have come to with every node before
it reached (a node is reached at the day's end, so the level never runs ahead of the nodes;
never below its furthest row reached); a track not open
reads its furthest row reached, and there is no level before a timeline. The screen's "Tech
level" row numbers the grid 1 to 12 above "Points to reach", and programs read it
([programs-readings.md](programs-readings.md), *Panel readings*).

**Track levers** (Matt's "track passives", Dec 5; 270; the track row's `lever`): every row a
track has reached this timeline adds `per_node` to a factor on its lever's key, `1 + per_node ×
rows reached`, never below 0 (`earth_tech::lever_factor`, a modifier source,
`Source::TrackLever`). A "Pick one" row counts once, from when it is reached, picked or not; an empty grid slot
is no row. The rates (placeholders) are in [../tables/earth-tech.md](../tables/earth-tech.md); the
keys: Industry `earth_production_mult` ([production.md](production.md)), Aerospace
`warship_strength_mult` (ship tech), Society `earth_concern_growth_mult` and Fringe
`intel_growth_mult` ([scouts.md](scouts.md)). The view shows each open track's
line and factor.

**What shows** (Matt, Dec 5; 270; `UpgradeView::known`): a row shows its name once reached, once
seen in an earlier timeline, while it is its open track's next row not reached, or from the
start when its content row says `"shown": true` (Artificial Cognition, 271); every other row is "??". A locked
track's rows stay "??" (nothing upcoming telegraphed).

**The rows themselves** (Matt's grid, 271): what each opens or gives is a generated table,
[../tables/earth-tech.md](../tables/earth-tech.md); how the Axiom nodes, capstones and special rows
work, [earth_tech_rows.md](earth_tech_rows.md).

**What carries.** A retirement keeps the timeline's Earth Tech: the run's stock goes to Earth
first (`career::retire_noted`), before the gap moves the calendar. **The gap grows the
tracks** (232, 444; `earth_tech::gap_day`): each of its days, before the calendar moves, is a
normal day of passive, Focus and project grants, by the player's ticks and the Focus share and Theorem's multiplier held at the retirement, the
Rationalist rank's part and rank-10 passive by the rank the fading score gives that day (515, 521), and rows its points reach are reached as usual; nothing is sent (no funnel,
no Proving Grounds: no run plays). A fall wipes it: points, reached rows and picks go with the timeline. The
funnel setting, the ticks and what was seen are the mind's and stay. No row is kept through a
fall: a permanent unlock is a global project instead, its timeline buff granted on every
build (Artificial Cognition, [projects-rows.md](projects-rows.md); the rule: [rulings/earth-tech.md](../rulings/earth-tech.md)).

## Actions

| Action | Refused when |
|---|---|
| `set_earth_tech_funnel {percent}` | no timeline running (before Act 2, after the victory); over 100 or not a multiple of `funnel_step` |
| `set_earth_tech_track {track, on}` | no timeline running; no such track; locked |
| `earth_tech_pick {upgrade, part}` | no timeline running; no such upgrade, or it has no parts; not reached; picked already; not its part |

## Params

<!-- params:earth_tech -->
| Param | Baseline | Range | Meaning |
|---|---|---|---|
| `passive_per_day` | 10 | 0 to 1000000 | Earth Tech each open track with passive growth gains a day on its own. |
| `track_start` | 50000 | 0 to 100000000 | Earth Tech each open track with passive growth starts a timeline with (Earth's own work in the years before it). |
| `funnel_step` | 10 | 1 to 100 | The funnel's step, in percent: its setting is a multiple of this, 0 to 100. |
| `rows` | 12 | 1 to 100 | The rows every track shares: an upgrade names its row, 1 to this. |
| `track_total` | 1000000 | 1 to 100000000 | The last row's threshold, a track's end. |
| `row_exponent` | 1 | 0.1 to 10 | Row k's threshold is `track_total` × (k / rows) to this power. |
<!-- /params -->

## Content

`content/earth_tech_tracks.json` (4 tracks), `content/earth_tech.json` (12
rows of upgrades, 11 in Aerospace and 10 in each other track, Matt's grid of 271, rebalanced in 513: [earth_tech_rows.md](earth_tech_rows.md); four "Pick one"
rows, five Axiom nodes; the six `*_yards` rows, named "<Ship>-class" (270), unlock warship
types, the second of each track in row 8); the global projects the rows open; the
resource `earth_tech_points` (Earth Tech's stock, emptied each day), the Proving Grounds
building and its Charter research.
Fixed in code (`earth_tech.rs`): `earth_tech_points`, the flow source `scout_study`; the view's Proving
Grounds flow source (`view/earth_tech.rs`).
