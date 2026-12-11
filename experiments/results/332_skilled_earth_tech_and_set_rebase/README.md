# 332: skilled's Earth Tech, and the battle-entry sets re-based

Revision 126 (no rules change; `swarm_scale` 3.0 untouched). The prompt (Matt, Dec 11): 331
left skilled and medium never felling the mothership in 8 timelines at 3.0; carry the
hands-free set's Earth Tech play into the generalist without starving growth (bar: most
careers fall it within 8 timelines, median within about a timeline of the set's), and re-base
328's `iron_wall` and `lean_fleet` sets on 331's retuned set.

Scripts here: `tl.py` (per-timeline medians: Earth Tech made, Proving Grounds, credits, Total
Mobilization's day, the fleet's levers), `table.py` (one row a read), `fleetsrc.py` (the
fleet's player and yard shares), `mix.py` (the fleet's ship types and battle cost); 330's
`falls.py` and `fleets.py`, 331's `bars_hf.py`. Candidate sets: `farm/`. The tuning table:
[tuning.md](tuning.md). Records: `out/keep/332_farm/` (kept).

## What ships

| Thing | Main | 332 |
|---|---|---|
| Skilled (and medium, casual, the live autoplayer) | `pg_run` none, `funnel_day` 0, `fallback` off, `idle_ships` off | `pg_run=6`, `funnel_day=600`, `fallback` on, `idle_ships` on |
| `iron_wall` | 328's set (Nationalist rank 5, funnel 50%) | the shipped set plus `vigilance-profile`, `vigilance-intel` |
| `lean_fleet` | 328's set (Aerospace from the start, no Cutters) | the shipped set without Cutters, Vigilance to `vigilance-x` |
| Measuring knobs | | `pg_run` (new), `vigil=2` (`vigil` adds profile and intel) |

- **`pg_run=6`**: in Act 2 the table's Proving Grounds up to 6 every run, placed after the
  bottleneck, boredom-cap and export-line rows of `pick` and under a project aim too. The
  table's own row (up to 12) sits behind `Aim::Project => return None` and the rest of the
  order and bought 12-14 a timeline (about 1.5 a run); 331's `pg_first` put them ahead of the
  boredom cap and export line and starved the economy.
- **`funnel_day=600`**: from timeline 2, from run day 600 the funnel stays open whatever
  research waits (the set's `FUNNEL_DAY`, 800 there; 600 brought Industry's capstone soonest).
- **`fallback`**: past Industry's capstone, Aerospace. With the two above, skilled ran
  Industry 50,000-70,000 points past its 100,000 capstone a timeline; now that goes to
  Aerospace (rows 8-9, ship tech 1.08 to 1.16).
- **`idle_ships`**: idle credits wait for a ship rather than buying science (330's knob).

## Why skilled trailed, and what is left

331 put the gap in Earth Tech made. With the four defaults skilled makes about as much as the
set (fresh seeds 4979-5002, timelines 3-8, medians but the wave-3 ratio, a mean where fought):

| Player | ET made | Credits | Total Mobilization | Strength | Ship tech | w3 ratio | Fell |
|---|---|---|---|---|---|---|---|
| skilled, main | 80,044 | 554,876 | 88% of the timeline | 457 | 1.08 | 0.36 | 0/24 |
| skilled, 332 | 127,834 | 321,719 | 59% | 566 | 1.16 | 0.53 | 2/24 |
| medium, main | 77,714 | 547,774 | 90% | 437 | 1.08 | 0.35 | 0/24 |
| medium, 332 | 122,862 | 290,982 | 60% | 558 | 1.16 | 0.52 | 0/24 |
| hands-free set (text records: ET and TM from 331's reads) | ~140,000 | | about 55-60% | 655-685 | 1.18-1.20 | 0.87-0.99 | 22/24 |

The fleet that meets wave 1 is still ~15-20% under the set's (strength 530-575 against
655-685; battle cost ~280,000 against ~340,000). Earth's yards build it at `K × fill × L`
(docs/rules/production.md); fill reaches 1.0 by run 3 for both. The rest of `L` and the
fleet differ in many small ways, each read on seed 4908's `handsfree --trace` beside
`--reference`:

- **Launches:** about 95 a timeline against the set's ~200 (its shipper launches the He-3
  pad as soon as it is loaded); the launch factor's share of `L` is a few percent.
- **Industry's capstone** about a run later on that seed (run 6 against 5), so ×1.5 shipyard
  output for less of the timeline.
- **Ship mix:** cheaper ships (16-18 each of Tenders and Pickets), ship tech 1.16 against 1.20.
- **The player's ships:** none (main's skilled built 2-3 a timeline). Without `idle_ships`
  idle credits go to science once the funnel opens; with it they are held while a ship class
  is open, yet no ship is funded, nor with `ship_share=30`. Why was not read.

So the bar is out of reach with Earth Tech levers alone at 3.0. 23 variants read on 4907-4930
(table: [tuning.md](tuning.md)) sit at a wave-3 ratio of 0.52-0.58 and 0-5 careers of 24
felling the mothership. These were no better: `pg_run` 4, 8 or 10; `funnel_day` 400 or 800;
`act2_rank=5`; `vigil` 1 or 2; `industry=1`; `telescope=0`. Also the Charter wait below.
Matt's answer (Dec 11, message 12139): ship these defaults, no scale change; a follow-up item
ports the set's launch cadence and fleet funding into skilled and rereads at 3.0.

**A starvation case found and not fixed.** With the funnel forced open from day 600, a run
that hasn't bought the Proving Grounds Charter by then sends its science (bought science
too) to Earth, and builds no Proving Grounds that run (seed 4908, timeline 3, runs 6-8).
Waiting for the Charter read no better on 4907-4930 (0 of 24 against 5, ET +2,000), so it
was backed out.

## The re-based sets (scale 3.0)

Tuning on 4907-4930 (24 careers, timelines 1-6, 331's `bars_hf.py`):

| Set | Iron Wall | Overwhelming Force | Lean Fleet | Fell |
|---|---|---|---|---|
| a: RANK 5 + profile, intel | 0 | 0 | 0 | 1/24 |
| b: RANK 5 | 0 | 0 | 0 | 0/24 |
| **c: + profile, intel (shipped `iron_wall`)** | **9** | **10** | 1 | 24/24 |
| d, e: Cutters from 6,000 credits (± talents) | 0 | 0 | 0 | 0/24 |
| **lf a: no Cutters, + profile, intel, x (shipped `lean_fleet`)** | 1 | 0 | **5** | 18/24 |
| lf b: no Cutters | 5 | 0 | 4 | 21/24 |

Rank 5 (328's choice) and Cutters from 6,000 credits each fell no mothership at 3.0 and earn
nothing; why was not read apart.

## Fresh read (seeds 4979-5002, 24 careers × 8 timelines; main at 51580f9f72, the branch at dd1dabb)

Paired on the same seeds; never = 9. The shipped build differs from dd1dabb by a comment.

| Player | Main | 332 | Paired (SE) |
|---|---|---|---|
| skilled | 0/24, median 9, mean 9.00 | 2/24, median 9, mean 8.75 | −0.25 (0.17) |
| medium | 0/24, 9, 9.00 | 0/24, 9, 9.00 | 0 |
| hands-free (shipped set) | 22/24, median 3.0, mean 4.08 | the same (records identical) | 0 |

The set's first falls: 13 in timeline 3, 4 in 4, 5 in 5, 2 never; none in timeline 2.

Battle entries earned (careers of 24, timelines 1-6):

| Set | Iron Wall | Overwhelming Force | Lean Fleet |
|---|---|---|---|
| `iron_wall`, main (328's) | 0 | 0 | 1 |
| `iron_wall`, 332 | **10** | **7** | 0 |
| `lean_fleet`, main (328's) | 0 | 0 | 0 |
| `lean_fleet`, 332 | 3 | 0 | **8** |
| shipped set (both) | 7 | 5 | 1 |

`iron_wall` fells the mothership about as often as the shipped set on the fresh seeds (23 of
24, median 4.0, against 22, median 3.0) and in all 24 tuning careers (9 in timeline 3). The
two Vigilance talents are not a clear gain for the shipped set itself.
