# Earth Tech (module `earth_tech`, variant `placeholder`)

Act 2's research on Earth (224, redesigned in 248; Matt's rulings,
[../rulings/earth-tech.md](../rulings/earth-tech.md)): tracks that grow on their own (all but
Fringe), a funnel of science income and the Proving Grounds feeding the tracks the player
ticks, and one table of upgrades the tracks reach, each track ending in a capstone. **Every
number is a placeholder**; the scaffold is the point, not the balance. The view: [../ui/earth-tech.md](../ui/earth-tech.md).

## Rules

**When.** Earth Tech runs while a timeline does: from Act 2's start in timeline 1 (the reveal,
quest 1.6) and from the first day (day 0) of every later timeline. No project unlocks it; the Earth Tech nav
tile opens with the reveal. Nothing of it runs in Act 1.

**Tracks** (`content/earth_tech_tracks.json`): Industry, Space, Society and Fringe. A track
is locked until it opens: it gains nothing and can't be ticked. A `requires` quest opens it
when done (none now). An `opens_with` scene (248: Fringe's, Dr. Quinn's forum scene
`quinn_forum`) opens it when that scene's `year` trigger comes: in a timeline within the
trigger's span (timeline 1) once the calendar reaches the scene's year, in every later
timeline from day 0. The year lives on the scene row only. A track with `passive: false`
(Fringe) has no passive growth and takes no Focus: only Active and project grants grow it.

**Growth: three sources** (Matt, 2026-12-04, [../rulings/act2.md](../rulings/act2.md)). Each
day's last step (`timeline::tick`, before the calendar moves):

- **Passive:** every open passive track gains `passive_per_day`.
- **Focus:** while a passive track is ticked ("checked"), each open passive track gives up
  `focus_share` of its passive, pooled and split evenly across the checked open passive
  tracks (a ticked Fringe takes none of it). `focus_share`
  (**Earth Tech control**, Matt 246) has two sources, at most 1 together: the **Earth Tech
  record's base**, `record_focus_max × E / (E + record_focus_half)`, `E` the most Earth Tech
  made in one ended timeline ([timeline.md](timeline.md), *Timeline records*; 0 in timeline
  1), and `focus_per_rank` per positive ideology rank, summed over the three axes (a negative
  rank gives nothing). Nothing checked: Focus redirects nothing and passive stays even.
- **Project grants** (248): each completed project's `earth_tech_per_day` reward adds its
  amount (times completions) to its track while the track is open: the Fringe Institute's,
  Fringe's branch project, about the other tracks' passive rate. Earth's own research, like
  passive: not counted as made, and it runs in the retirement gap too.
- **Active:** the run's `earth_tech_points` stock (the funnel's and the Proving Grounds')
  times the **Rationalist multiplier**, `1 + rationalist_active_per_rank × positive
  Rationalist rank` (Active only: passive and Focus are not multiplied), goes to Earth, split
  evenly across the **targets**: the ticked open tracks, or every open track when none is
  ticked.

Each split's shares round down; the last takes the remainder, so none is lost. A track's
points never fall. What Active sent (after the multiplier; not passive or Focus) is the
timeline's Earth Tech made (`Timeline.earth_tech_made`, the `earth_tech_points` condition and
the draft repel's measure, [timeline.md](timeline.md)).

**Pacing** (Matt, 248, replacing 246's; [../rulings/earth-tech.md](../rulings/earth-tech.md)).
1 Earth Tech is 1 science. On its own Earth gets through about a third of each passive track by
the arrival; a skilled player's Proving Grounds and labs in a good timeline 2 add about half of
one track. Passive alone gives each open passive track `passive_per_day × days` by a day, the
gap's days included, so by the arrival `passive_per_day × days_per_year × Y`, `Y` the
timeline's years (timeline 1's from the reveal, a later one's from 2100): about 27% of a track
in timeline 1 and 33% in a later one. Every track ends at its capstone (50,000, Fringe's too;
Matt, 255). 255 scaled `passive_per_day` and every threshold by 50/84 (thresholds to the
nearest 100), keeping the Proving Grounds' output, the funnel and the quests' Earth Tech made;
Earth industry no longer reads the tracks ([scouts.md](scouts.md), *Production*). The second ship row of each track (Ranger, Dreadnought, Ark) lies
past half the track. Introspection's threshold stays at or below `passive_per_day × (1 +
gap_days)`, so passive alone reaches it before a timeline's second run (Matt, 237). Tests:
`passive_alone_reaches_about_a_third_of_each_track_by_the_arrival`,
`passive_alone_reaches_introspection_by_a_timelines_second_run`; timeline 1's own fleet at
its arrival: `tests/arrival_read.rs` (on request, `HH_ARRIVAL_READ`).

**The funnel** is a setting, `set_earth_tech_funnel {percent}`: 0 to 100 in steps of
`funnel_step`. While Earth Tech runs, that share of every science gain (buildings, commands:
everything passing `attention::produce`) goes to the `earth_tech_points` stock instead of to
science, 1:1, under the same source (the debug boost applies to it as to science). So at
50% the player's science income halves.

**The Proving Grounds** (`proving_grounds`, opened by the Proving Grounds Charter research,
250 science, shown from the reveal): a building that makes 4 Earth Tech and 0.5 credits a day
(rent: the credit record's multiplier applies, as to every credit) for 3 energy, no science.
It takes 8 land (most buildings take 1 to 2, a Launch Pad 4), and its price is flat (`cost_scaling` 1):
the land it takes is its cost curve, at land's own price ([economy.md](economy.md)).

**Upgrades** (`content/earth_tech.json`, one table, every row `"placeholder": true`): each row
names a track, a `threshold` (rising within a track), an optional `requires` quest, a `scope`
and its effects: modifiers on existing keys ([README](README.md#modifiers)), a career
flag held while the row is (`career::flag_set`), or a warship type Earth's yards may build
(`ship`, 232: [scouts.md](scouts.md), *Production*). After each day's growth (and a retirement's send, and a pick) each
open track's rows are reached in threshold order once its points come to them: a row whose
quest isn't done waits while later rows go on. A **"Pick one" branch** (a row with `parts`)
reached waits for `earth_tech_pick {upgrade, part}`: until then it gives nothing and holds the
track's later rows, even past their thresholds; the pick holds for the timeline, and rows the
points have passed are reached at once. A reached row (a picked part) gives its effects; the
modifier source is the upgrade (`Source::EarthTech`). The calendar day each was reached is kept
for the view, and the timeline it was first reached in (`seen`).

**Capstones** (248): each track's last row, at its end, hard to reach and strong. Industry's
**Total Mobilization**: `earth_industry_mult` ×1.5 on Earth industry's ship points a year,
at once (a level multiplier; [scouts.md](scouts.md), *Production*). Industry's two **growth
rows** (255, placeholders), Industrial Policy and Robotic Shipwrights, each give
`earth_industry_growth_mult` ×1.25: Earth industry's yearly growth from the day reached, no
jump. They sit past passive's third (Matt, message 8310), as does Fire Control, so passive
alone doesn't reach them: what the player sends (or Focus redirects to a ticked track) does,
the investment lever on the arrival's waves. Space's **AEGIS Program** and Fringe's **Swarm
Jammer** hold no effect of their own: each opens a global project whose unlock is the row
held (`earth_tech {tech}`). **AEGIS** (a `ship` reward) puts one AEGIS, a battle config
ship never drawn (weight 0), into the timeline's fleet at completion, once; a lost one isn't
rebuilt. The **Swarm Jammer** (a `flag` reward, `swarm_jammer`) takes `jammer_intel_per_day`
off swarm intel every day while completed, never below 0 ([scouts.md](scouts.md), *Intel*).
Society's **Unity**: `ideology_cross_mult` ×0, so Fund lowers no other axis while held
([ideology.md](ideology.md)).

**Ship tech** (250): Space is the combat track. Besides its two ship rows (Hornet, Ranger)
and AEGIS, three rows (Fire Control, Ablative Armor, Targeting Grid) each give
`warship_strength_mult` ×1.1, human ships' hull and fire ([scouts.md](scouts.md), *Earth ship
tech*); its cargo and launch rows stay.

**Fringe's first branch** (248): First Results, "Pick one" at Fringe's first row. **Fringe
Institute** opens the Fringe Institute global project (its grant above); **Fringe Dividends**
gives `credit_income_mult` ×1.2 on every credit the rules pay (`attention::produce`, with the
credit record's multiplier). Fringe has no other rows below its capstone.

**What carries.** A retirement keeps the timeline's Earth Tech: the run's stock goes to Earth
first (`timeline::on_retire`), before the gap moves the calendar. **The gap grows the
tracks** (232, parked P1): each of its days, before the calendar moves, every open passive
track gains `passive_per_day`, project grants land, and rows its points reach are reached as usual; nothing is sent and
nothing focused (no funnel, no Proving Grounds, no Focus: no run plays). A fall wipes it: points, reached rows and picks go with the timeline. The
funnel setting, the ticks and what was seen are the mind's and stay. `forever` rows are kept
through falls once reached: **Introspection** (Society's first row), whose `introspect` flag opens
the Introspect command and the Cortex for good ([cortex.md](cortex.md)).

**Replacement nodes** (237). A `forever` row may name a `replacement` (a node with its own id,
name, description and effects). In a timeline later than the one the row was first reached in
(the row kept, its reward held for the career) the row's place on its track shows the
replacement instead: reached at the row's threshold, for the timeline (a fall wipes it), its
effects held while reached. Introspection's is **Quiet Mind** (placeholder: boredom grows 5%
slower).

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
| `passive_per_day` | 0.46 | 0 to 1000000 | Earth Tech each open track gains a day on its own. |
| `funnel_step` | 10 | 1 to 100 | The funnel's step, in percent: its setting is a multiple of this, 0 to 100. |
| `focus_per_rank` | 0.0025 | 0 to 1 | Focus: the share of passive redirected to the checked tracks per positive ideology rank, summed over the axes, on top of the Earth Tech record's base. |
| `rationalist_active_per_rank` | 0.025 | 0 to 10 | Active (what the player sends) is multiplied by 1 plus this per positive Rationalist rank. |
<!-- /params -->

## Content

`content/earth_tech_tracks.json` (4 tracks), `content/earth_tech.json` (33 upgrades: Industry
13 including Electrochemistry (opens the Fuel Cell Array, message 8082), two growth rows and
its capstone,
Space 9, Society 9 including Introspection and Boredom Dampers, Fringe 2; the six `*_yards`
rows unlock warship types, the second of each track past its half; Introspection's
replacement, Quiet Mind); the global projects Fringe Institute, AEGIS and Swarm Jammer; the
resource `earth_tech_points` (Earth Tech's stock, emptied each day), the Proving Grounds
building and its Charter research.
Fixed in code (`earth_tech.rs`): `earth_tech_points`; the view's Proving Grounds flow source;
the Jammer's flag `swarm_jammer` (`scouts.rs`).
