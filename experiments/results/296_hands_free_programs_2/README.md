# 296: hands-free programs, second pass

The hands-free benchmark (`hh-sim handsfree`, [docs/handsfree.md](../../../docs/handsfree.md))
from the new start: Act 2's first run owning every programming unlock and Artificial
Cognition's permanent unlock (Introspect, the Cortex, its free point). The shipped set
(`configs/sim/handsfree/`, 30 lines, three programs) destroys the mothership in timeline
2; the generalist wins in none of 20. Rules revision 106, unchanged (no rules or balance
change).

Reads: `--timelines 8`, seeds 1-6 unless named, 3 threads a read. Score = timeline of the
win (no win counts 9). Fleet = mean strength at the arrival, timelines 2 on.

## Final read: fresh seeds 4183-4188, paired, 20 timelines

| | Shipped set (30 lines) | Generalist (`--reference`) |
|---|---|---|
| Score | **2.00** (all six win in timeline 2) | 21 (no win in 20) |
| Mean wave-1 ratio, all timelines | 2.05 (timeline 2 alone 3.41) | 0.98 |
| Mean fleet at the arrival, timelines 2 on | 522 | 163 (range 107-210) |
| Credits a run, timelines 2 on | 25.9k | 24.8k |
| Waves won | 18 of 24 (all 18 in timeline 2) | 27 of 147 |
| Wall time a career (box short of threads; 1 and 2 threads) | 8-9 s (2 timelines) | 169-174 s (20) |

Seed 4183, a row a timeline (fleet | most points earned | credit mult | Nationalist |
Earth Tech record | Insight record | credits a run | wave 1):

| | Set | Generalist |
|---|---|---|
| t1 | 116 / 16 / x1.158 / - / 122k / 46k / 20.9k / 0.65 | 107 / 3 / x1.081 / N7 / 3.0k / 2.0k / 8.8k / 0.69 |
| t2 | 521 / 20 / x1.223 / - / 205k / 81k / 26.2k / 3.85, won | 129 / 6 / x1.178 / N10 / 12k / 7.4k / 19.7k / 0.96 |
| t3-20 | | 161-200, 7 points, ET 16k+, Insight 8.3k+, wave 1 ~0.9-1.1 |

Talent points (most earned in the timeline): 16 in timeline 1, 20 in timeline 2 (the
earner's `10x introspect` on ~5 processors, plus the 0.2 carry of timeline 1's record);
the generalist's 3-7. The prompt expected about 10 from one steady processor.

## The 34-line set W on fresh seeds 4177-4182, paired, 20 timelines

W (a separate Introspect tab, 4 processors in timeline 1) before Introspect moved into
the earner:

| | Set W (34 lines) | Generalist (`--reference`) |
|---|---|---|
| Score | **2.17** (five win in timeline 2, 4177 in 3) | 21 (no win in 20) |
| Mean wave-1 ratio, all timelines | 2.23 | 0.97 |
| Mean fleet at the arrival, timelines 2 on | 523 | 165 |
| Credits a run, timelines 2 on | 24.4k | 24.7k |
| Waves won | 20 of 27 | 22 of 142 |
| Wall time a career (box short of threads; 1 and 2 threads) | 9-13 s (2-3 timelines) | 171-196 s (20) |

Every seed's timeline 2 reached Industry row 11 and Aerospace 10 and completed AEGIS
(2198); 4177 then lost wave 3 at 0.50 and won in timeline 3. Talent points: 18 in
timeline 1 (4 processors on Introspect), 14 later (one).

## The checkpoint set on fresh seeds 4171-4176, paired, 20 timelines

The 58-line set (C5H, committed as a checkpoint before the later passes):

| | Checkpoint set (58 lines) | Generalist (`--reference`) |
|---|---|---|
| Score | **3.00** (all six win in timeline 3) | 21 (no win in 20) |
| Mean wave-1 ratio, all timelines | 2.63 | 0.96 |
| Mean fleet at the arrival, timelines 2 on | 433 | 161 |
| Credits a run, timelines 2 on | 26.2k | 24.9k |
| Waves won | 29 of 41 | 33 of 153 |
| Wall time a career (3 threads each, both at once) | 20 s (3 timelines) | 178 s (20) |

What separates them is not credits (equal) but what they buy: the set's Earth Tech is
10-15x the generalist's (Proving Grounds), which takes Industry to its capstone and
Aerospace to AEGIS, and its Cortex spends the free point on `logic-root` (see below). The
checkpoint set was held to timeline 3 because its Insight timeline was timeline 2
(timeline 2 won waves 1-2 on five seeds of six and lost wave 3 at 0.6-0.9); moving that
turn to timeline 1 is what wins in timeline 2.

## The shipped set (30 lines), in full

Notes are in the files (`configs/sim/handsfree/`); the lines:

```
# hypervisor.txt (8 lines)
@startup
@cortex logic-root, serenity-cap, vigilance-nationalist, logistics-head, logistics-steady, rhetoric-income, vigilance-titanium, vigilance-concern, logistics-gather, logistics-power#0, rhetoric-prices, rhetoric-cloud, rhetoric-ranks#1, logic-research, logic-rational, logic-science, serenity-humanist
load cortex hypervisor
focus industry
if run number > 4
  focus space
load earn into 2
assign processors 1 1
assign processors 2 all
load economy into 1

# earn.txt (4)
if credits < 3000
  20x cloud_compute
fund aegis all
10x introspect

# economy.txt (18)
if energy per day < 3
  build solar_panel
build smelter up to 1
build fabricator up to 1
build research_lab up to 3
if run day > 250
  research cheapest
build battery up to 2
build mass_driver up to 1
set mass driver he3
build refinery up to 1
build excavator up to 4
build recreation_dome up to 5
build storage_depot up to 4
if energy per day > 3 and run number < 8
  build proving_grounds up to 12
if free land < 3
  buy land
```

## Passes (seeds 1-6 unless noted)

| Set | Change | Score | Fleet | Lines |
|---|---|---|---|---|
| 294's set, new start | as shipped by 294 | 9 | 140 | 79 |
| v1 | new structure: earner tab, Introspect tab, Cortex setup | 9 | ~136 | |
| v2 | Focus Industry, Geopolitical Intelligence, Funds, Proving Grounds to 12, funnel 70% late (3 seeds) | 2 wins of 3 | 299 | |
| v7b | Nationalist rank cap < 11 | 4.33 | | |
| v10b | Focus Industry, Aerospace from run 5, Society from run 8 | 3.5 | | |
| v11d | AEGIS tab from run 7, funded above 400 credits; Proving Grounds stop after run 7 | 3.67 | | |
| x1 | + Insight specialization every third timeline | 3.00 | 400 | 71 |
| C5 | x1 less 10 statements the drop-one read found free | 3.00 | 437 | 60 |
| C5H (checkpoint) | C5 less the Society switch | 2.83 | 406 | 58 |
| P2 | Insight specialization in timeline 1 (`timeline % 3 = 1`), no Industry clause for timelines 1-2 | 2.00 | 561 | 56 |
| R3 | less Geopolitical Intelligence, the Funds and AEGIS's titanium buy | 2.00 | 514 | 51 |
| S4 | less Basic Blueprints, the opening titanium and ice buys, the first excavator line, the 70% funnel | 2.00 | 494 | 43 |
| U2 | less `send science 0%`; AEGIS's tab is just `fund aegis all` | 2.00 | 493 | 39 |
| V3 | `fund aegis all` moved into the earner, the AEGIS tab gone | 2.00 | 491 | 36 |
| W | less the titanium buy before the Fabricator | 2.00 | 497 | 34 |
| **X1 (shipped)** | Introspect tab folded into the earner (`10x introspect` a pass), no timeline turn | **2.00** | 498 | **30** |

Tried from P2 and after, and dropped: Proving Grounds through run 9 (fleet 464, one seed
223), 4 Introspect processors in every timeline (7.50), 6 in timeline 1 (3.00), AEGIS
from run 6 (same), earning while credits < 5000 (3.00), 5 Introspect processors (2.00,
fleet 458); two Cortex orders, one swapping `vigilance-nationalist` for
`logic-introspect#0` (2.33, fleet 244) and one taking the branch tips `logic-x`,
`vigilance-x`, `logistics-x` (2.00, fleet 219). V3's drop-one (17 statements of the
economy and earner, which X1 keeps but for the one W removes): every one costs a timeline
or the win. From X1: `20x introspect` (2.17, fleet 276, four seeds ~180), `5x` (2.00,
fleet 449, one seed 166), Cloud Compute without its credit mark (boredom: no win);
Introspect in the earner beside a timeline-1 `50x` (2.00, fleet 498, 2 lines longer);
Proving Grounds through run 8 (no change); Aerospace from run 4 (fleet 434).

Dropped on the way: fuel cells (starved credits), more Labs at funnel 100% (collapse),
Proving Grounds' charter researched first (delays Geopolitical Intelligence), no Introspect
tab (collapse), a points-gain Cortex path (fewer credits, smaller fleet), unconditional
AEGIS funding, AEGIS from run 6. Drop-one (35 statements of x1's economy, aegis and earn,
then 5 of C5's hypervisor) and combinations: `dropone.py`, `combo.py`, `abl.sh`, `summ.py`.
Removals are not additive: x1 less the titanium-before-Fabricator line or the second
Fabricator is fine alone, but with the others drops to fleet ~295. The fleet is often
bimodal by seed (seed 1: 290 or 450), so a drop-one reads six seeds.

## What makes the difference (#9885)

Ablation from x1 (the best set at the time, 71 lines: fleet 400, wave-1 2.19, score 3.00),
one thing removed at a time, seeds 1-6, 8 timelines (score 9 = no win). Not rerun on W;
V3's drop-one (above) covers what is left.

| Removed | Fleet | Wave 1 | Score |
|---|---|---|---|
| `logic-root`, any setup, the Cortex unlock, or the old start | 127 | 0.67 | 9 (one processor, 0-900 credits a run) |
| Process Telemetry | 138 | 0.79 | 9 |
| Introspect tab | 153 | 0.92 | 9 |
| `serenity-cap` | 174 | 1.01 | 9 |
| `research cheapest` (Proving Grounds' charter) | 174 | 1.05 | 9 |
| 295's point cost and carry (pre-295 config) | 186 | 1.20 | 9 |
| Proving Grounds | 202 | 1.30 | 9 |
| Focus | 217 | 1.42 | 9 |
| `logistics-head` | 238 | 1.52 | 9 |
| Bootstrap (its lines by hand) | 259 | 1.66 | 8.5 (partly an artifact: the hand never plays a `build`, so Proving Grounds stop at 2) |
| launches (Mass Driver) | 278 | 1.72 | 4.0 |
| Focus Industry only | 289 | 1.92 | 6.5 |
| AEGIS | 304 | 1.79 | 3.33 |
| Insight specialization | 329 | 2.09 | 3.67 |
| funnel 70% late | 343 | 2.07 | 3.5 |
| Nationalist rank cap | 354 | 2.12 | 3.17 |
| Funds | 362 | 1.93 | 3.0 |

The last four are what the later passes dropped or moved: Funds and the funnel went (W),
and the Insight turn moved to timeline 1, which is worth a whole timeline.

294's set from the new start: fleet 140; with a Cortex setup added, 155 and 9k credits a
run. The generalist given the same unlocks (`--reference --granted`): fleet 163 against 159.

**Seed 1, timeline 3, beside the generalist:** 30 ships, strength 630 with AEGIS, against
9 ships, 158. Yards x2.09-2.52 against x1.24 (Industry's capstone x1.5, Nationalist 10
x1.2, launches); ship tech x1.20 against x1.08. Rows: Industry 11 and Aerospace 10 against
4 and 4, from an Earth Tech record of 197k against 15k (Proving Grounds). Insight record
90.6k (timeline 2's specialization) against 8.5k.

**Out of line (reported, not fixed):** `logic-root`'s +5 processors for the free point (a
set without it collapses); Proving Grounds' x1.1 price growth, which puts Industry's
capstone in reach every timeline; `logistics-head`'s +100 of every good at each run
start (circuits have no buy command); `serenity-cap` doubling the boredom cap; AEGIS is
decisive (every timeline that completed it won); the Insight carry makes one timeline of
4 Introspect processors pay for the next. No unfair benchmark grant: the grants are
exactly the flags, the free point the same one a player gets.

**What the generalist fails to do:** its Cortex path takes 8 Rhetoric talents first
(`logic-root` 9th, `logistics-head` 19th, `serenity-cap` 28th); its Earth Tech ticks
Fringe first with the funnel at 100%; it builds no Proving Grounds in Act 2 (Earth Tech
12-17k a timeline: no capstone, Aerospace row 4); a quarter of its earner's steps on
Introspect (7-8k Insight a timeline); Nationalist rank 5 in its runs; a slow opening
(880 credits by day 300).

## The old start (`--old-start`)

The shipped set from 294's start (Programming and Conditional Logic only, Bootstrap's
lines by hand) earns **0 credits** (seeds 1-3, 8 timelines; fleet 129, wave-1 0.67, no
win, Earth Tech and Insight records 0; W and the checkpoint set C5H read the same). Without `logic-root` there is one processor, the
hypervisor leaves it on the economy, whose loop has no earning line, and with no science
source no research comes, so every building stays locked. It gets nowhere toward any of
the three: no research, Fringe row 0 (Bootstrap is Fringe row 4's project), Process
Telemetry and Artificial Cognition never researched.

Two small tries on the checkpoint set (traced, seed 1): **O1**, an earning line atop the economy
(`if credits < 3000` / `20x cloud_compute`), earns ~1,800 credits a run and still no
science; **O2** adds `if science < 100 and credits > 200` / `10x buy_science`: ~3,200
credits a run, Basic Blueprints each run, 4 Excavators, a Smelter, 3 Depots, Earth Tech
~1,200-1,500 a timeline, Industry and Aerospace rows 4 by timeline 2, Fringe still 0
(Focus is never Fringe), fleet ~10 ships. An old-start set needs its own opening (one
processor: earn, buy science, research, a Lab and Data Centers) before the new-start
program, and Focus on Fringe until row 4. One set for both starts would have to tell
them apart from the basic gauges: `free processors` needs Process Telemetry, and the
gauges open with `if` (rates, `owned`, `run day`) don't see `logic-root`'s processors.

## Wanted and couldn't say (no new lines)

- A reading of Earth Tech rows reached, or a track's points: Focus switches on the run
  number, which is brittle (a slow seed switches before its Industry rows are in).
- Whether a project is open or completed: `fund aegis all` runs every pass from the first
  run, whether Aerospace row 12 has opened the project or not.
- Funding rates per resource (`fund aegis all` or a number only).
- Whether a research is done (294's), and a `build` that takes the cheapest of several.
- Which start it is in (see the old start above).

## Scripts

Run from a copy in `out/296_hands_free_programs_2/` (they write `runs/` and read `bin/`
beside themselves; the binary a copy of `target/release/hh-sim.exe`, so a read doesn't block
a rebuild). `run.sh NAME SET|ref [args]` one read; `abl.sh LIST SEEDS` a list of sets in turn
(8 timelines, 3 threads); `dropone.py BASE FILE...` a set per top-level statement removed;
`combo.py BASE NEW FILE:n,n` several removed; `mk.py` text edits to a copy; `summ.py LOGS`
score, wins, wave-1, fleet and credits from timeline 2 on, length; `prog.py` a trace's run
ends; `speed.py` the timing harvest; `fresh*.sh` the three paired fresh-seed reads. Logs: `out/keep/296_hands_free_programs_2/`.
