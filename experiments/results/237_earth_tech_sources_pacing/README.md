# 237: Earth Tech's three sources built, and its pacing slowed

Rules revision 75 → 76. Matt's rulings (2026-12-04): Focus, the Rationalist multiplier on
Active and replacement nodes (236's "ruled but unbuilt"); "at most half of each track
completed without player intervention" (new; "half" a placeholder).

## Pacing: the passive rate, thresholds kept

Passive alone (funnel 0, no Proving Grounds, nothing checked) gives every open track
`passive_per_day × days`, run days and gap days alike, so by the arrival
`R(Y) = passive_per_day × 365 × Y`: timeline 1 `Y` = 80 (2120-2200), a later one `Y` = 100.
Was 0.5 a day: 14,600 and 18,250, past every threshold (top 3,000) by about 2136.
Now 0.025 a day: 730 and 912.5.

| Track (rows) | Timeline 1 (730) | Later (912.5) | First row past the reach | Ships open on passive alone |
|---|---|---|---|---|
| Industry (9) | 3 | 3 | Automated Mining 1,000 | Tender (400); Dreadnought (2,000) locked |
| Space (8) | 3 | 4 | Ranger Yards 1,000 | Hornet (300); Ranger locked |
| Society (8) | 4 | 4 | Civic Forum 1,100 | Carrier (400); Ark (1,400) locked |

Pinned by `passive_alone_reaches_at_most_half_of_each_track_by_the_arrival`
(`crates/hh-core/src/tests/earth_tech.rs`), which also checks the closed form exactly.
Space's 4th row (Reusable Stages, 900) is the closest call: 12.5 points under a later
timeline's reach.

Why the rate, not the thresholds: the active economy (funnel 1:1 from science, Proving
Grounds at 4 a day, quests 3.1/3.2/4.1 at 400/1,000/2,000 made) is sized against thresholds of
hundreds to a few thousand. Raising thresholds 20× would have needed all of those re-sized;
cutting the rate leaves them, and makes the second half of each track Active's work (about
2,100 more points to finish Industry).

### Played: the skilled generalist through two timelines

`hh-sim timelines --timelines 2` now prints each timeline's Earth Tech at the arrival (rows
reached per track, points) and whether the player intervened (a funnel above 0, a tick or a
Proving Grounds owned at any point). Fresh seeds 3887-3890
([played_timelines_s3887.txt](played_timelines_s3887.txt)), with retirements (10-14 runs a
timeline):

| Seed | Timeline 1 | Timeline 2 |
|---|---|---|
| 3887 | 4/9, 6/8, 5/8 (1,211 pts; intervened) | 3/9, 4/8, 4/8 (912; passive alone) |
| 3888 | 3/9, 3/8, 4/8 (771; intervened) | 3/9, 4/8, 4/8 (912; passive alone) |
| 3889 | 3/9, 3/8, 4/8 (729; passive alone) | 3/9, 4/8, 4/8 (972; intervened) |
| 3890 | 3/9, 3/8, 4/8 (729; passive alone) | 3/9, 4/8, 4/8 (912; passive alone) |

Industry, Space, Society. Every passive-alone timeline lands on the closed form (729 in
timeline 1: the reveal comes a few weeks into 2120). The generalist sometimes intervenes
(its Act 2 Earth Tech is meant to be off: `agents/arc.rs`; not traced here); seed 3887's
timeline 1, with about 480 points of Active a track, reached Ranger Yards (Space 6/8).
Every passive-alone timeline 1 fell in wave 1; two passive-alone timelines 2 (3888, 3890)
won wave 1 (production runs from 2100 there; not a placeholder rule).

## Numbers tied to Earth Tech amounts

- **Introspection 50 → 45.** Matt (message 7660): on passive alone it must come before a
  timeline's second run. The gap alone gives `0.025 × 1,825 = 45.6`, so 45 holds however
  short the first run (timeline 1's first Act 2 run may start the day before its retirement).
  Pinned by `passive_alone_reaches_introspection_by_a_timelines_second_run`.
- **Earth industry** `ship_points_per_track` industry 0.05 → 1, and the draw's
  `track_boost` 0.0001 → 0.002 (both × 20, Matt approved): production and draw multipliers
  from passive time are what they were. Active points now weigh 20× more toward both.
- **Quests 3.1, 3.2, 4.1** unchanged: they count Active (Earth Tech made), which this item
  didn't slow. Made now counts Active after the Rationalist multiplier.

## Timeline 1's own fleet still falls in wave 1

Calendar only, no runs, fresh seeds 3871-3886 ([fresh_timeline1_wave1.txt](fresh_timeline1_wave1.txt)):
every fleet (26-37 ships; was 18-37 in 236) is wiped out in wave 1. Passive alone opens
Picket, Cutter, Hornet, Tender and Carrier. The placeholder rule holds.

## Focus, the multiplier, replacement nodes

- **Focus** `focus_per_rank` 0.01: each open track gives up that share × positive ranks
  (summed over the axes) of its passive, pooled to the checked tracks; nothing checked,
  nothing moves. Not in the retirement gap (no run plays; the gap is passive only, 232).
- **Rationalist multiplier** `rationalist_active_per_rank` 0.025 on the day's stock (funnel
  and Proving Grounds) as it goes to Earth.
- **Replacement nodes:** a `forever` row's `replacement` (content field). Introspection's is
  Quiet Mind (placeholder: boredom grows 5% slower), reached at 45 in any timeline after the
  one Introspection was first reached in.

The view: [check.mjs](check.mjs) (browser) and the engine tests
`focus_redirects_a_share_of_passive_to_the_checked_tracks`,
`rationalist_standing_multiplies_active_only`,
`a_kept_forever_row_shows_its_replacement_in_a_later_timeline`.
