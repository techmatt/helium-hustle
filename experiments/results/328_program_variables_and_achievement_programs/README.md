# 328: program variables and achievement programs

Two parts. **Variables** (Matt, Dec 10): named numbers every program tab shares, `SET`
lines, a variable wherever a number goes, the Variables panel, the Fringe Institute's
unlock. Rules: [docs/rules/programs-variables.md](../../../docs/rules/programs-variables.md);
panel: [docs/ui/programs-variables.md](../../../docs/ui/programs-variables.md); ruling:
[docs/rulings/programs-editor.md](../../../docs/rulings/programs-editor.md), *Variables*.
**Achievement programs:** one hands-free set per entry a program can target, under
[configs/sim/achievements/](../../../configs/sim/achievements/) (its README maps entries to
sets), and what each earns. Rules revisions 123 (variables) and 124 (Hands Off the Lab
12,000; a variable after `%` and as a `SET`'s step).

## The read

Every set and the shipped hands-free set on fresh seeds **4891-4906** (16 careers each),
`handsfree --timelines 3`, farmed at 35a6d02 (revision 124); the third wave's sets (`fixed`,
`railgun`, and `freight_line` and `broad_front` rewritten) on the same seeds at 5a4ee1d,
fresh to them; the fourth wave's battle sets on **4907-4930** (24 careers, `--timelines 8`,
at a571c3b, paired with the shipped set's read below). Tuning used spent seeds 4787-4800.
Each career prints `achievements:` and `bests:` (new in 328, docs/handsfree.md). Full
per-set counts: [fresh-read.txt](fresh-read.txt) (from [summ.py](summ.py) over the farm
records kept in `out/keep/328_farm/`; `--prefix w3_` or `w4_` for the later waves).

Counts are careers earning the entry by timeline 1 / 2 / 3 of 16 (of 24 for the fourth
wave, then its count by timeline 8), then the median timeline and run of the first earning.

| Set (lines) | Targets | Also earned on every seed (by t3) |
|---|---|---|
| `fixed` (50) | Set in Stone, Autopilot Fortune, Hands Off the Lab, Year of Rails 16/16/16 (t1 r4); Pure Research 16/16/16 (t1 r7) | Deep Thought, Long Haul, Sweet Dreams, Endless Run; Full Mind (t2) |
| shipped before 11731 (38) | Set in Stone 16/16/16 (t1 r3); Autopilot Fortune 16/16/16 (t1 r7); Year of Rails 16/16/16 (t1 r5); Pure Research 16/16/16 (t1 r7); Hands Off the Lab 0 (best 6,567 / 12,000) | Deep Thought |
| `helium_flood` (42) | Helium Flood 16/16/16 (t1 r8) | Deep Thought, the four fixed |
| `two_minds` (58) | Two Minds 16/16/16 (t1 r8); Conscience Vote 0/12/15 (t2 r6) | Deep Thought, the four fixed |
| `endless_run` (45) | Endless Run, Long Haul, Sweet Dreams 16/16/16 (t1 r4) | Deep Thought, Full Mind (t2), the four fixed; Powerhouse 10/16 |
| `full_roster` (42) | Full Roster 0/16/16 (t2 r8); Overwhelming Force 0; Iron Wall 0 | Deep Thought, Full Mind 15/16 (t3), the four fixed |
| `broad_front` (72) | Broad Front 0 (best 3 of 5 rows on all 16); Hands Off the Lab 16/16/16 (t1 r9); Twin Capstones 0/14/16 (t2 r7) | Deep Thought, Long Haul, Sweet Dreams, Full Mind, Set in Stone, Autopilot Fortune; Endless Run 0/3/16 |
| `twin_capstones` (49) | Twin Capstones 0/16/16 (t2 r10); Hands Off the Lab 16/16/16 (t1 r4) | Deep Thought, Full Mind, Set in Stone, Autopilot Fortune, Year of Rails (t2) |
| `quick_start` (63) | Quick Study 16/16/16 (t1 r4); Boomtown 16/16/16 (t1 r5) | the four fixed (t2) |
| `squeeze_play` (48) | Squeeze Play, Powerhouse 16/16/16 (t1 r2) | the four fixed |
| `big_earner` (55) | Big Earner 16/16/16 (t1 r5); Timeline Tycoon 0/16/16 (t2 r5); First Profit 15/16/16 (t1 r4) | Endless Run, Long Haul, Sweet Dreams, Deep Thought, Full Mind, the four fixed |
| `generous_neighbor` (42) | Generous Neighbor 16/16/16 (t1 r4); Deep Thought 16/16/16 (t1 r7) | Full Mind (t3), the four fixed |
| `arbitrageur` (63) | Arbitrageur 16/16/16 (t1 r7) | Timeline Tycoon, First Profit, Big Earner, the four fixed |
| `freight_line` (64) | Freight Line 0/8/15 (t2 r6; the miss's best 199 / 200; bests 199-224) | Deep Thought, Endless Run, Long Haul, Sweet Dreams, Full Mind, the four fixed |
| `railgun` (61) | Railgun 16/16/16 (t1 r6) | Deep Thought, Endless Run, Long Haul, Sweet Dreams, Full Mind, the five fixed (Hands Off the Lab and Year of Rails in t2) |
| shipped (42, 11731) | Iron Wall 11 of 24 by t8; the mothership 24/24 (median t3) | the four fixed, Deep Thought |
| `iron_wall` (47) | Iron Wall 0/10/15, 17 of 24 (t2); Overwhelming Force 0/9/14, 16 of 24 (t2) | Deep Thought, the four fixed; the mothership 24/24 (median t2) |
| `lean_fleet` (43) | Lean Fleet 21 of 24 (median wave-3 win t5; printed t6, a timeline late, below) | Deep Thought, Full Mind, the four fixed; Iron Wall 6 of 24 |

"The four fixed": Set in Stone, Autopilot Fortune, Year of Rails, Pure Research. Every set
plays fixed programs (the hand never acts after the hand-over), so the fixed entries come
with any working economy; Hands Off the Lab needs a set written for it. 29 of the 30
entries are earned by some set: 24 on all 16 careers by timeline 3 (Conscience Vote and
Freight Line on 15), the three battle entries on 16-21 of 24 by timeline 8. By row: 6, 6,
5, 6 and 6 of 6, so a program player can pay every row (a row pays with five); only Broad
Front is out of reach.

## The shipped hands-free set plays Nationalist rank (amendment 11731)

327 (revision 122) made each Nationalist rank's Alert drive Earth's yards, and the shipped
set, playing rank 0, stopped falling the mothership. Its earner now funds Nationalists up to
`RANK = 3` (a variable; skilled's Act 2 rank) once a run, from timeline 2, in the `else` of
its timeline-1 Artificial Cognition line, so timeline 1 runs exactly the old steps (any
extra step there, even an `if` false every pass, cut that timeline's records to a third).
Fresh seeds **4907-4930**, `handsfree --timelines 8`, paired ([handsfree-falls.txt](handsfree-falls.txt),
[handsfree_falls.py](handsfree_falls.py)):

| Arm | Fell | Median first fall | Mean | New minus arm (SE) |
|---|---|---|---|---|
| **new set** (8ad76e6) | **24/24** | **3.0** | 3.33 | |
| 327's set, same rules (bc3d73e) | 0/24 | never | 9.00 | −5.67 (0.32) |
| main before 327 (25df4a736f) | 16/24 | 6.5 | 6.42 | −3.08 (0.54) |

(327's own read, 4867-4890: 0/24 against main's 18/24, median 6.0.) Fleet ~410-450 from
timeline 2 against ~260-320. Three arms were tuned on spent 4787-4800: rank alone (13/14
fell), rank with the Telescope rebuild (12/14) and skilled's Act 2 split with the Telescope
(11/14). The Telescope rebuild never paid: rank 3 fills the Alert bar in about three runs,
and a rebuild's Alert is under a fifth of rank 3's, so it only took credits from Cutters and
the economy. RANK 2, 3 and 5 tied; from 7 the climb outruns the energy and stalls the earner.
Gaps: no reading of a project's state, a ship class's worth, an axis's score or a failed line.

## Out of reach, and why

- **Broad Front** (Matt's five rows on every track by 2150): 3 rows on every career. The
  fifth rows need ~192,000 points; passive growth gives ~50,000 by 2150 and the Fringe
  Institute ~10,000, so ~130,000 must be sent. The best set (6 Proving Grounds, the funnel,
  endless_run's long runs, serenity-retire) sends ~85,000; even four rows need ~97,000.
  Land binds: Grounds take 8 each and past ~120 land ATLAS drains Insight. Five rows would
  need ~1.5x the Earth Tech income (Grounds on less land, or a second Earth Tech building).

**Reached in the third wave**, both out of reach in the first two:
- **Freight Line** (Matt's 200 a run): bests 199-224, in a timeline's fifth run, when
  Momentum Tether (Aerospace row 3) halves propellant a launch; before it a set makes
  ~180-190. Two He-3 pads and a second shipper processor (the 4th Data Center's), in
  endless_run's long runs (5,000-6,600 days). The shipper's steps bound it (propellant is
  bought a unit a step), not energy, once Introspect stops running freely after its goal:
  the earlier "power is the bound, ~100 is a hard bar" was the short-run sets'. The bar
  sits just past what a set does without the tether: right for a hard entry.
- **Railgun** (321's 3,500 cargo): Focus on Aerospace plus half of science sent to Earth
  Tech brings row 2 (the Mass Driver) into timeline 1's run 4; long runs do the rest. The
  best run moves 6,700-7,000 (one career 9,600); energy, not cargo, bounds the driver (a
  launch needs 200 stored). At 7,000, 3 of 16 careers would earn it.

**Reached in the fourth wave**, on the shipped set's Nationalist play (fleet ~410-450, wave 1
won at ×1.8-2.2, against ~260-290 and ×0.6-1.2 before):
- **Iron Wall** comes down to wave 2's ratio (earned at ×2.3 and up). `iron_wall` brings
  Industry's capstone, Total Mobilization (yards ×1.5), into timeline 2: Proving Grounds every
  run, the funnel at `FUNNEL = 50` once the Nationalist climb is done, `RANK = 5`, Aerospace
  focus after `SPACE_YEAR = 2185`. A career ends at its first mothership fall, so a strong set
  gets few tries at wave 2.
- **Overwhelming Force** (×2.45) comes with the same set, about as hard. A set aimed at it
  alone (Aerospace from 2100, vigilance-intel) got 5/14 tuning careers and 2/24 fresh, and was
  dropped: wave 1 met at intel 0 decides it, and a program can't read intel. ~2.35 would make
  it a stretch rather than mostly luck.
- **Lean Fleet** (under 220,000 at wave 1; Earth's yards' ships count): Aerospace focus (its
  rows add strength, free under the cost rule; Industry's add hulls and cost) and no Cutters,
  their credits to Introspect. The shipped Industry fleet is 10-15% over. The read's
  `achievements:` line stamped it `t<N+1> r1 d0`, a timeline late (wave 3 ends the timeline);
  fixed after it. The median wave-3 win is timeline 5, from the timeline lines.

## Recalibrated (321's numbers)

- **Hands Off the Lab: 25,000 → 12,000 Earth Tech in a run** (revision 124). 321 set it at
  ~80% of the hands-free set's p50, reading the trace's `ET made`, which is the timeline's
  total after the track multipliers, summed over its runs; the entry counts one run's own
  points (the funnel's and Proving Grounds', `run.stats.produced`). Per run the shipped set
  makes ~6,000 (best 6,567) and a set written for it ~14,000-18,000 (`fixed`, alternating
  research and Earth Tech runs), so 12,000 is 321's 80% rule against such a set.
- Nothing else moved. The other bars of 321 a set reaches every time (Deep Thought, Quick
  Study, Boomtown, Squeeze Play, Powerhouse, Sweet Dreams, Big Earner, Generous Neighbor,
  Arbitrageur, the fixed four) were set against the generalist, which reaches them 10-30% of
  the time; a program written for one is meant to get it. Candidates if Matt wants programs
  to work harder: Deep Thought (every set earns it, even the shipped one; ~3,000 still comes
  by run 4), Railgun (7,000), Arbitrageur's 6% share (trivial with one Arbitrage Engine: the 20,000 of pay a
  year is the real bar; ~3% would make timing matter), Set in Stone (any set).

**Matt's own entries no set reaches:** Broad Front (above). Reached: Helium Flood, Freight
Line, Long Haul, Two Minds, Endless Run, Full Roster, Conscience Vote, Twin Capstones.

## What the sets found

- **Variables earn their place** as named thresholds shared by two tabs (`RICH`,
  `RESERVE`, `MIN_DEMAND`), a director steering another tab (`ENERGY_KEEP`, raised by the
  economy, read by the earner), counters for what no reading shows (`FILL`: a pad's cargo),
  one-shot blocks (`if OPENED = 0 ... SET OPENED = 1`), steering windows (`SWITCH_YEAR`,
  Broad Front's four years) and `--vars` sweeps. They restart each run: no memory across
  runs (by design), so "which project is still missing" was keyed on `run number % 2`, as
  was `fixed`'s research-or-Earth-Tech mode (`LAB_RUN`, set by the hypervisor, read by the
  economy).
- **Language gaps** the sets ran into: no reading of a pad's cargo, a research done, a
  project's progress, land owned (ATLAS's measure), a track's points or rows, Insight
  paid, this run's science or Earth Tech made, talents owned, intel, the fleet; a condition
  takes two clauses; no arithmetic between readings; `SET X = run number % 2` is refused;
  `3x` repeats a command, not a verb (`3x load pads he3`).
- **Rules worth knowing:** early runs deadlock on energy (compute and Introspect hold it at
  0, so no Smelter or second panel); Proving Grounds' energy and land; a buy priced over its
  resource's cap is refused; a locked `while` body stalls its tab; Insight paid to ATLAS and
  science sent to Earth Tech don't count as made; the `rhetoric-ranks#0` talent (2 credits a
  day a positive rank) out-earns every other income in a long run at rank 14-16 (Big
  Earner's lever; maybe overtuned); programs are paid before building upkeep, so a tab
  that Introspects or Dreams every pass leaves refineries and Data Centers unpaid;
  endless_run's `fund artificial_cognition all` starves later runs of credits (railgun
  funds it only from credits past a floor).
- **Gaps fixed in 328 from the sets:** a variable after `%` and as a `SET`'s step (the
  spec's "anywhere a number goes"), the trace printing a variable line's stand-in number, a
  game name in capitals giving a misleading error, and the `bests:` line.
