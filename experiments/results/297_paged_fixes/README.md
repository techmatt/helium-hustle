# 297: paged fixes before the sim-speed work

Reads for parked P1 (Logic root +3 processors) and for the generalist's new rows. All reads
use `hh-sim handsfree`, 8 timelines a seed. "Score" is the mean timeline of the win, with a
seed that never wins counted as 9. Fleet and credits are means over timelines 2 on. Tables
come from `summ.py 8 LOG...`; the logs were in `out/297_paged_fixes/runs/` and are not kept.

## Parked P1: Logic root +5 to +3 processors (revision 107)

296's shipped set (`configs/sim/handsfree`) on seeds 1-6, same seeds before and after:

| Read | Score | Win (per seed) | Wave-1 ratio | Fleet | Credits a run | Waves won |
|---|---|---|---|---|---|---|
| +5 (main) | 2.00 | 2 2 2 2 2 2 | 2.40 | 498 | 25,922 | 18 of 24 |
| +3 | 8.00 | - - - 3 - - | 1.44 | 230 | 23,214 | 46 of 88 |

The set's Insight record in timeline 1 fell from 44.6k to 23.5k, and its talent points from
16 to 12. Two probes of the earning line (`20x cloud_compute`, `15x introspect`) also scored
8.00 with a fleet near 232. So the set does not fail because its assign lines expect 6
processors. It fails because two fewer processors leave it short of Insight, and changing the
assign lines does not get that back. The +3 stays as ruled.

## The generalist

296 listed what the generalist gets wrong:
- Its Cortex path takes `logic-root` 9th, `logistics-head` 19th and `serenity-cap` 28th.
- It ticks Fringe on top of its Earth Tech track.
- It builds no Proving Grounds.
- It never funds AEGIS.

Each fix below is a plain row or rule in `crates/hh-sim/src/agents/generalist/cases.rs` or
`generalist.rs`, with its reason.

| Row | Rule |
|---|---|
| Cortex | `logic-root`, `logistics-head`, `serenity-cap` first, then 266's order |
| TrackFirst | Industry to `total_mobilization`, then Aerospace to `aegis_program` |
| Build (new kind) | Up to 12 Proving Grounds once open, ahead of the bit of everything, never under a project |
| Project | Fund `aegis` once open |
| Fringe | Ticked only until Fringe Dividends; before, it was ticked always and took half of what was sent |

### Development reads (seeds 1-6, not fresh)

The variant binaries came from `variants.py` and `variants2.py`, which edit the source as it
stood at G1 and G2. They no longer apply to the shipped source.

G1 is the first three rows together. Each `no…` read is G1 with one row dropped. G2 is G1
plus the AEGIS row.

| Read | Score | Win (per seed) | Wave-1 ratio | Fleet | Credits a run | Waves won |
|---|---|---|---|---|---|---|
| before (main's generalist) | 9.00 | - - - - - - | 1.00 | 168 | 24,142 | 15 of 63 |
| G1 | 8.33 | - - - - 5 - | 1.72 | 238 | 128,439 | 61 of 105 |
| G1 without the Cortex order | 9.00 | - - - - - - | 0.94 | 155 | 26,217 | 13 of 61 |
| G1 without Proving Grounds | 9.00 | - - - - - - | 1.24 | 183 | 64,712 | 34 of 82 |
| G1 without the TrackFirst rows | 9.00 | - - - - - - | 1.31 | 192 | 80,810 | 43 of 91 |
| G1, Introspect 10% (not 25%) | 9.00 | - - - - - - | 1.21 | 192 | 60,438 | 29 of 77 |
| G2 (+ fund AEGIS) | 6.17 | 8 4 7 8 5 5 | 1.80 | 249 | 109,475 | 52 of 83 |
| G2 + Fringe stop (shipped) | 4.83 | 6 4 6 6 3 4 | 2.07 | 338 | 77,912 | 46 of 69 |
| G2, 20 Proving Grounds (not 12) | 7.67 | 5 - - - 7 7 | 1.71 | 243 | 117,257 | 57 of 97 |

Dropping any one of the first three rows lost fleet and wave-1 ratio. Introspect stays at 25%, and Proving Grounds at 12.

Act 1 is unchanged. Every row acts only in Act 2: the Cortex, Proving Grounds and Earth Tech
all open there. On seeds 1-3, `timelines --player skilled` gives the same Act 1 tick count
before and after (3,298, 3,376 and 3,335).

### Fresh seeds, paired

These go beside 296's shipped set, played by the same build (`handsfree`, revision 108).

Seeds 4189-4194 were read before the Fringe stop (G2). That read is superseded, but kept here:

| Read | Score | Win (per seed) | Wave-1 ratio | Fleet | Credits a run | Waves won |
|---|---|---|---|---|---|---|
| before | 9.00 | - - - - - - | 0.89 | 156 | 23,129 | 7 of 55 |
| G2 | 8.67 | - 7 - - - - | 1.79 | 249 | 118,011 | 66 of 112 |
| 296's set | 9.00 | - - - - - - | 1.49 | 228 | 23,221 | 54 of 102 |

The final read, seeds 4195-4200, uses the shipped generalist:

| Read | Score | Win (per seed) | Wave-1 ratio | Fleet | Credits a run | Waves won |
|---|---|---|---|---|---|---|
| before (main's generalist) | 9.00 | - - - - - - | 0.89 | 161 | 23,320 | 7 of 55 |
| after (297's generalist) | 5.17 | 4 - 3 6 5 4 | 2.03 | 333 | 75,906 | 46 of 71 |
| 296's shipped set (at +3) | 9.00 | - - - - - - | 1.42 | 228 | 23,306 | 49 of 97 |

The best Earth Tech record in any timeline was 18.9k before, 323k after, and 206k for 296's
set. Credits a run rise with the rows because Proving Grounds pay credits too, and the
Cortex's head start feeds the economy. They fall again with the Fringe stop, because Fringe
Dividends' credits come later in a timeline.

Timeline 1 does not change: wave 1 is lost on every seed, and Earth Tech gets about 11k
against 1.3k before. Proving Grounds open with the charter in timeline 1, but the fleet that
fights is the timeline's own.

## Browser check

Script: `browser.mjs` (from `web/`, `HH_URL` set; shots go beside it, not kept). It ran
against `vite preview` at 1280×800 on
`?seed=1`.

The `qdeep_space_telescope` checkpoint completed by cheat, and Act 1's end told 9 pages. The
status bar behind every page read "Year 5, day 137 · Run 1", which is the ended run. Act 2's
day 0 had the Retirement tile.

Thirty days on, every date read "2120, day N":
- Recent Activity
- Stats ("This run (run 2, 2120, day 31)")
- Retirement ("This run (2120, day 31)")

No "Year N, day D" appeared anywhere on the page. Stats' bests read "(Act 2 runs)".

Act 2's scenes are full-screen pictures, so the base shows only behind the Telescope's card.
e2e sections 1, 6 and 9 passed.
