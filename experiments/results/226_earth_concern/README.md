# 226: Earth concern

Rules: [docs/rules/scouts.md](../../../docs/rules/scouts.md), *Earth concern* and *Production*;
pacing relations: [docs/scaffold.md](../../../docs/scaffold.md), *Scouts*; ruling:
[docs/rulings/act2.md](../../../docs/rulings/act2.md), *Earth concern*. Rules revision 70.
Every number is a placeholder.

## What it is

A bar of `concern_max` (10,000) starting at `concern_start` (10%). Warship output = Earth
industry (225's `K`) × the bar's fill. Each day it gains `concern_per_day` (0.1), each
positive Nationalist rank × `concern_per_rank.nationalist` (1, a placeholder), and
`concern_per_scout_day` (10) per scout here; never past full, never down. Timeline 1: the
bar and production start at the first wave, which is `first_wave_size` (1) scout, so the bar
fills in about 2.4 years (9,000 / 10.1 a day = 892 days) with no Nationalist rank. Later
timelines: from their first day (2100), at 10%. A fall starts it over; a retirement's gap
runs it day by day like the rest of the calendar.

## Calibration re-check (no player, calendar only)

`cargo test -p hh-core --release scouts::read -- --ignored --nocapture`, timeline 1 of each
seed. On 225's tuning seeds 1-40 ([read_seeds_1_40.txt](read_seeds_1_40.txt)) and on fresh
seeds 3759-3798 ([fresh_read.txt](fresh_read.txt), docs/seeds.md). Nothing was tuned.

| Wave | 225 fresh (3719-3758) | 226, seeds 1-40 | 226 fresh (3759-3798) |
|---|---|---|---|
| 1 | 111 scouts, all escape | 40, all escape | 40, all escape |
| 2 | 78 of 108 destroyed, median 6.0 y | 75 of 106, 6.1 y | 78 of 101, 6.1 y |
| 3 | 105 of 105, 3.9 y | 100 of 100, 4.0 y | 99 of 99, 4.0 y |
| 4 | 86 of 94, 3.3 y | 104 of 106, 3.8 y | 101 of 103, 3.2 y |
| 5 | 96 of 98, 2.9 y | 115 of 115, 3.4 y | 101 of 101, 3.0 y |
| Fleet at the arrival | 46 | 45 | 45 |

Wave 2 still falls in about 6 years and wave 1 always escapes: no drift, scout hull and base
industry unchanged. The ramp costs about one ship by the arrival (45 vs 46). The 225 and 226
columns are not paired: the seeds differ, and timeline 1's first wave no longer draws its
size, which shifts every later draw of the stream.

## Browser check

[check.mjs](check.mjs), against `vite preview` (from `web/`:
`HH_URL=http://localhost:57121/ node ../experiments/results/226_earth_concern/check.mjs`).
Shots in [shots/](shots/), also in the shared folder as `226_*.png`. All checks pass:

- `t1_first_scout`: 2160, the lone first scout; the bar at 1,051 / 10K (five days in), Earth
  industry 1,428 ship points a year (150 at its concern).
- `t1_filling`: a year and a half on, 65%; 939 of 1,442.
- `t1_full`: three years on, full; the output is the whole industry.
- `t2_start`: timeline 2, 2100: the bar at 1,000 / 10K (10%), 1,200 (120), no scout yet.
- `t2_building`: 2115, Earth's first warship, still before any scout.

The script retires once at 2153: a run ending on its own in 2157 put the first wave inside a
retirement's gap, whose days the screen never shows.
