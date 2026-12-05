# 248: Earth Tech redesign

Matt's Earth Tech redesign (Dec 4) and messages 8070, 8075, 8082. Rules revision 84.

## What changed

- **Pacing: 1 Earth Tech = 1 science.** The funnel stays 1:1; tracks end at 84,000 and
  passive is 0.77 a day (was 2,700 and 0.025, ×30.8 both), so Earth alone still reaches
  about a third of each track by the arrival. Proving Grounds (4 a day) and the funnel keep
  their scale, so what a player sends is now small against a track.
- **Fringe** (`opens_with: quinn_forum`, `passive: false`): opens in timeline 1 when Dr.
  Quinn's forum scene fires (2140; message 8070), from day 0 in later timelines. No passive,
  no Focus: only what is sent and its branch project grow it. Scene 1 gains the placeholder
  sentence "She puts you in touch with her research group, who work on fringe science."
- **Fringe's first branch** (2,000): the Fringe Institute Charter opens the global project
  Fringe Institute (6,000 credits, 300 titanium, 800 science), which grants 0.77 Fringe a day
  per completion, passive's rate on the other tracks (message 8075: the relation in the
  rulings, the number in content); or Fringe Dividends, +20% on every credit paid
  (`credit_income_mult`).
- **Capstones** (the last row of each track, 84,000): Total Mobilization
  (`earth_industry_mult` ×1.5 on Earth's warship points a year); AEGIS Program (opens the
  AEGIS project: one AEGIS, a big ship never drawn, joins the fleet at completion); Unity
  (`ideology_cross_mult` 0: Fund no longer lowers the other axes); Swarm Jammer Design
  (opens the Swarm Jammer project: flag `swarm_jammer`, intel −6 a day, never below 0).
  The view marks them (`capstone`) and names the project a row opens (`unlocks`).
- **Electrochemistry** (message 8082) is Industry's first row (4,000) and opens the Fuel Cell
  Array directly; the research and the Chemical Energy Initiative are gone, so Fuel Cells are
  Act 2 only. The research chip reads "Research resets each run; ∞ Kept research lasts
  forever." and the content check refuses timeline-scoped research.
- **Grid Recalibration** (parked P1): its extra cost is 15 titanium (was 80 energy).
- **Battle:** `ship_points_per_track` 0.0325, `track_boost` 0.000065 (rescaled with the
  tracks); the AEGIS row in `configs/battle.json` (hull 9,000, draw weight 0).

Kept unchanged, recorded as decisions: `record_focus_half` (100,000) and quests 3.1/3.2/4.1
(400 / 1,000 / 2,000 Earth Tech made) measure what the player sends, whose scale did not move.

## Fresh-seed read (3983-3988)

`hh-sim timelines --timelines 2 --player skilled`, passive alone and `--earth-tech 20,2` (a
20% funnel, two Proving Grounds, the Charter bought first), on the generalist that never buys
Fuel Cells (below). Seeds 3989-3994: [fresh_read.md](fresh_read.md); script
[fresh.sh](fresh.sh), tally [tally.py](tally.py).

- **Earth alone:** 26.8% of each passive track at timeline 1's arrival, 32.7-33.7% at
  timeline 2's. The third holds.
- **Proving Grounds and labs, timeline 2: 6,303-18,650 sent** (median about 13,700), 8-22% of
  one 84,000 track, spread over the tracks the funnel feeds. Short of "about half a track"
  (42,000) by two thirds. On 3983-3988 (seen while diagnosing, so not the read) the same
  player sent 16,959-36,265 ([fuel_cell_ab.md](fuel_cell_ab.md), `knob248` rows). Not tuned
  in 248 (one read, on a sim player patched the same hour): the levers are Proving Grounds'
  4 a day (about 3× for half) or smaller tracks with passive scaled to keep the third.
- **Kept bars:** Introspection (1,350) comes on passive after 1,753 days (246's 45 at 0.025:
  1,800), inside timeline 1's first gap (12 runs, about 10,400 run days in 80 years), so
  before the second run. Each track's second ship row is past its half (Industry's
  Dreadnought Yards 46,000, Space's Ranger Yards 43,500, Society's Ark Yards 43,500).
  Timeline 1's own fleet fell in wave 1 on all 12 runs of 3989-3994; on the first read
  (3983-3988, the generalist still buying Fuel Cells) seed 3984 passive alone won it (7 ships
  against intel rank 2): see parked P2.

### Why the first read sent almost nothing: Fuel Cells

The first fresh read (3983-3988, [first_read_3983.md](first_read_3983.md)) had the skilled
player send 76-1,389 in timeline 2, where main's build sends 27,075-49,038 (seeds 2 and 3983).
With passive 0 this build plays timeline 1 exactly as main (seed 1: 77,800 credits both);
with passive on, seed 1's run 7 forks on a 5-credit difference (Assembly Lines arriving a
few hundred days later) and the career's credits fall 71,686 → 44,216. The fork is noise,
but timeline 2's collapse was not: Electrochemistry (Industry 4,000, early in every later
timeline) opens Fuel Cells, which the generalist bought for energy as its energy maker
(`resolve`) and bottleneck maker. Their propellant upkeep starved shipping: timeline 2
credits about halved and the Charter (250 science each run) never afforded. A build where
Fuel Cells never open sent 6,762-34,962. The fix is a sim-player row, not a rule: the
generalist's `Never` case (`generalist/cases.rs`), Fuel Cells never bought, not even as a
maker. Fuel Cells' rule (Act 2, message 8082) stands; whether they hurt a real player too
is a balance question for Matt. (`skip_ab.sh`'s `HH_AB_*` switches were a temporary A/B
build, removed.)

## Capstone checks

The test `the_capstones_end_each_track_and_do_what_they_say` holds each capstone and checks
its effect: K × 1.5, no cross-penalty on Fund, AEGIS joining the fleet once its project
completes, the Jammer taking `jammer_intel_per_day` (6) a day off intel, never below 0. AEGIS's worth against Dreadnoughts in the battle mock
and the Jammer's hold on intel over a timeline were not read (no time left).

## Sim changes

`hh-sim timelines --earth-tech P,N` refuses a P off `funnel_step` (246's "25%" reads were 0%:
the funnel refused 25 and the error was dropped), buys all the land a Proving Grounds needs at
once, and runs the generalist with `charter=1` (it saves for the Charter first once it owns a
lab). The generalist never buys Fuel Cells (above). The arc agent plays Earth Tech from Act 3 only (Fringe now opens in Act 2). Message
8082's re-search: no stored plan, strategy or checkpoint names Fuel Cells; the generalist never
bought career-flag research, so its Act 1 never had them.
