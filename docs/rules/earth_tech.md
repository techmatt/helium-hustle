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

**Growth.** Each day's last step (`timeline::tick`, before the calendar moves) every open
track gains `passive_per_day`. Then the run's `earth_tech_points` stock goes to Earth, split
evenly across the **targets**: the ticked open tracks, or every open track when none is
ticked (each share rounds down; the last takes the remainder, so none is lost). A track's
points never fall. What was sent (the stock, not the passive growth) is the timeline's
Earth Tech made (`Timeline.earth_tech_made`, the `earth_tech_points` condition and the draft
repel's measure, [timeline.md](timeline.md)).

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
gains `passive_per_day` and rows its points reach are reached as usual; nothing is sent (no
funnel, no Proving Grounds: no run plays). A fall wipes it: points, reached rows and picks go with the timeline. The
funnel setting, the ticks and what was seen are the mind's and stay. `forever` rows are kept
through falls once reached: **Introspection** (Society at 50), whose `introspect` flag opens
the Introspect command and the Cortex for good ([cortex.md](cortex.md)).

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
| `passive_per_day` | 0.5 | 0 to 1000000 | Earth Tech each open track gains a day on its own. |
| `funnel_step` | 10 | 1 to 100 | The funnel's step, in percent: its setting is a multiple of this, 0 to 100. |
<!-- /params -->

## Content

`content/earth_tech_tracks.json` (4 tracks), `content/earth_tech.json` (25 upgrades: Industry
9, Space 8, Society 8 including Introspection and Boredom Dampers, Fringe none yet; the six
`*_yards` rows unlock warship types: Space Hornet at 300 and Ranger at 1,000, Industry Tender
at 400 and Dreadnought at 2,000, Society Carrier at 400 and Ark at 1,400); the resource `earth_tech_points`
(Earth Tech's stock, emptied each day), the Proving Grounds building and its Charter research.
Fixed in code (`earth_tech.rs`): `earth_tech_points`; the view's Proving Grounds flow source.
