# Earth Tech (module `earth_tech`, variant `placeholder`)

Act 2's research on Earth (224; Matt's rulings of 2026-12-03, [../rulings/act2.md](../rulings/act2.md)):
tracks that grow on their own, a funnel of science income and the Proving Grounds feeding the
tracks the player ticks, and one table of minor upgrades the tracks reach. **Every number is a
placeholder**; the scaffold is the point, not the balance. The view: [../ui/earth-tech.md](../ui/earth-tech.md).

## Rules

**When.** Earth Tech runs while a timeline does: from Act 2's start in timeline 1 (the reveal,
quest 1.6) and from the first day (day 0) of every later timeline. No project unlocks it; the Earth Tech nav
tile opens with the reveal. Nothing of it runs in Act 1.

**Tracks** (`content/earth_tech_tracks.json`): Industry, Space, Society and Fringe. A track
with a `requires` quest is locked until that quest is done: it gains nothing and can't be
ticked. Fringe needs 2.4 Silenced, so it stays locked in Act 2 ([../arc.md](../arc.md)); it has no
upgrades yet.

**Growth: three sources** (Matt, 2026-12-04, [../rulings/act2.md](../rulings/act2.md)). Each
day's last step (`timeline::tick`, before the calendar moves):

- **Passive:** every open track gains `passive_per_day`.
- **Focus:** while a track is ticked ("checked"), each open track gives up `focus_share` of
  its passive, pooled and split evenly across the checked open tracks. `focus_share` is
  `focus_per_rank` per positive ideology rank, summed over the three axes (a negative rank
  gives nothing), at most 1. Nothing checked: Focus redirects nothing and passive stays even.
- **Active:** the run's `earth_tech_points` stock (the funnel's and the Proving Grounds')
  times the **Rationalist multiplier**, `1 + rationalist_active_per_rank × positive
  Rationalist rank` (Active only: passive and Focus are not multiplied), goes to Earth, split
  evenly across the **targets**: the ticked open tracks, or every open track when none is
  ticked.

Each split's shares round down; the last takes the remainder, so none is lost. A track's
points never fall. What Active sent (after the multiplier; not passive or Focus) is the
timeline's Earth Tech made (`Timeline.earth_tech_made`, the `earth_tech_points` condition and
the draft repel's measure, [timeline.md](timeline.md)).

**Pacing** (Matt, 2026-12-04, 237: without player intervention at most about half of each
track; "half" a placeholder). Passive alone (funnel 0, no Proving Grounds, nothing checked)
gives each open track `passive_per_day × days` by a day, the gap's days included, so by the
arrival `passive_per_day × days_per_year × Y`, `Y` the timeline's years (timeline 1's from the
reveal, a later one's from 2100). The bar: for every track, that reach at a later timeline's
`Y` stays below the threshold of the row past its first half, and the second ship row of each
track (Ranger, Dreadnought, Ark) lies past it. Introspection's threshold stays at or below
`passive_per_day × (1 + gap_days)`, so passive alone reaches it before a timeline's second run
(Matt, 237). Tests: `passive_alone_reaches_at_most_half_of_each_track_by_the_arrival`,
`passive_alone_reaches_introspection_by_a_timelines_second_run`.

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

**What carries.** A retirement keeps the timeline's Earth Tech: the run's stock goes to Earth
first (`timeline::on_retire`), before the gap moves the calendar. **The gap grows the
tracks** (232, parked P1): each of its days, before the calendar moves, every open track
gains `passive_per_day` and rows its points reach are reached as usual; nothing is sent and
nothing focused (no funnel, no Proving Grounds, no Focus: no run plays). A fall wipes it: points, reached rows and picks go with the timeline. The
funnel setting, the ticks and what was seen are the mind's and stay. `forever` rows are kept
through falls once reached: **Introspection** (Society at 45), whose `introspect` flag opens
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
| `passive_per_day` | 0.025 | 0 to 1000000 | Earth Tech each open track gains a day on its own. |
| `funnel_step` | 10 | 1 to 100 | The funnel's step, in percent: its setting is a multiple of this, 0 to 100. |
| `focus_per_rank` | 0.01 | 0 to 1 | Focus: the share of passive redirected to the checked tracks per positive ideology rank, summed over the axes. |
| `rationalist_active_per_rank` | 0.025 | 0 to 10 | Active (what the player sends) is multiplied by 1 plus this per positive Rationalist rank. |
<!-- /params -->

## Content

`content/earth_tech_tracks.json` (4 tracks), `content/earth_tech.json` (25 upgrades: Industry
9, Space 8, Society 8 including Introspection and Boredom Dampers, Fringe none yet; the six
`*_yards` rows unlock warship types: Space Hornet at 300 and Ranger at 1,000, Industry Tender
at 400 and Dreadnought at 2,000, Society Carrier at 400 and Ark at 1,400; Introspection's
replacement, Quiet Mind); the resource `earth_tech_points`
(Earth Tech's stock, emptied each day), the Proving Grounds building and its Charter research.
Fixed in code (`earth_tech.rs`): `earth_tech_points`; the view's Proving Grounds flow source.
