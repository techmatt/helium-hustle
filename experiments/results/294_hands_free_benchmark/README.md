# 294: the hands-free benchmark

Saved programs, put in place at Act 2's first run, play the career alone. How to run and
improve them: [docs/handsfree.md](../../../docs/handsfree.md). The programs:
`configs/sim/handsfree/` (v7: hypervisor 4 lines, earn 2, economy 73: 79). Command:
`hh-sim handsfree --seeds 4153,4154,4155,4156,4157,4158 --threads 3` (and `--reference`).

## Score

No career wins in 20 timelines, the programs' or the generalist's: the score is 21 (no win)
for both on every seed. The fallback measure, the fleet against the waves (fresh seeds
4153-4158, 20 timelines each; timeline 1 is mostly Act 1's generalist, the hand-over coming
in its last runs):

| Seed | Programs: wave-1 ratio | waves won | best | fleet (t2-20) | Generalist: wave-1 ratio | waves won | best | fleet |
|---|---|---|---|---|---|---|---|---|
| 4153 | 0.73 | 0 of 20 | 1.14 | 130 | 0.98 | 6 of 26 | 1.32 | 157 |
| 4154 | 0.83 | 1 of 21 | 1.43 | 141 | 1.01 | 4 of 24 | 1.40 | 163 |
| 4155 | 0.76 | 0 of 20 | 1.10 | 132 | 0.94 | 4 of 24 | 1.23 | 156 |
| 4156 | 0.75 | 1 of 21 | 1.05 | 133 | 0.95 | 2 of 22 | 1.35 | 165 |
| 4157 | 0.74 | 1 of 21 | 1.08 | 136 | 0.96 | 9 of 29 | 1.50 | 161 |
| 4158 | 0.73 | 0 of 20 | 1.06 | 135 | 0.94 | 2 of 22 | 1.20 | 164 |
| **mean** | **0.76** | **3 of 123** | | **135** | **0.98** | **27 of 147** | | **161** |

The arrival got as far as wave 2 three times for the programs (27 for the generalist), never
wave 3 for either. The earlier sets on their own fresh seeds: v5 0.71 (4141-4146), v6 0.70
with fleet 127 (4147-4152, generalist 0.95). The waves' levers as each wave began: alert
fill 1.0 everywhere; ship tech ×1.08 for both; the yards ×1.08 for the programs against
×1.22. Industry rows are level (4 each), so the yards' gap is launches: the programs
launch a few times a timeline (×1.0-1.02), the generalist about 66 (×1.13, the Mass Driver
carrying circuits from 5 Fabricators). The fleet's other gap closed with Nationalist
funding. The swarm's intel and the ships drawn move one timeline's ratio by ±0.3, so a
difference under ~0.05 in a mean over 3 seeds × 8 timelines is noise.

Kept reads (`out/keep/294/`): `v7_programs_4153-4158.log`, `reference_4153-4158.log`, and
the v6 and v5 reads beside them.

## The passes (mean wave-1 ratio, seeds 1-3, 20 timelines unless noted)

| Set | Ratio | What changed |
|---|---|---|
| v1, v2 | 0.68, 0.67 | First plain sets: build, ship by pads, fund Artificial Cognition. The fund line (`if credits > 800`) held credits under 800 for good; pads never launched. |
| v3 | 0.70 | Energy spiral found (a Data Center unpaid stops its processor; every line then fails slowly): consumers gated on stored energy, a titanium depot first, earn-first gate (`if credits < 200`), the Mass Driver. ~14 launches a timeline. |
| v4 | 0.69 | Batteries to 4, earning only above the driver's 200 energy, 2 Refineries: ~10-20 launches. |
| variants | 0.68-0.71 (8 timelines) | Focus Industry, domes first, no Proving Grounds, 2 Labs, Nationalist funding at 250/300/600: all inside the noise. |
| v5 | 0.70; 0.71 on seeds 4141-4146 | Geopolitical Intelligence first (research ordered by stock gates), Nationalist funding, a dedicated earning tab; dead lines dropped (the Cortex load, picks on rows never reached). |
| v6 | 0.69; 0.70 on 4147-4152 (fixed hand: 0.95 for the generalist) | v5 without the funding (from 300 credits it reached rank 1) and its research, a third Refinery with the Mass Driver: 4 lines shorter at an equal score. Its fleets match v5's in timelines 1-12 to the unit: without launches or rank the fleet follows the calendar and the draws, not the program. |

From here, seeds 1-3 × 8 timelines, judged by the fleet (t2-8) as well as the ratio: the
fleet is the steadier read ([summ.py](summ.py) over the full output; [cmp.sh](cmp.sh) and
[variants.py](variants.py) make and run the variants).

| Set | Ratio, fleet | What changed |
|---|---|---|
| e1, e3, e5 | 0.68-0.70, 129 | Cloud Compute only above 285 energy, so the Mass Driver keeps its 200 (it had sat full of He-3 at ~180); cheaper panels; Labs off while science stands. The driver still fires ~1 a run: once built, energy barely covers upkeep. |
| pad1, h1 | worse | Launch Pads for the idle He-3 (a launch pays ~1,000): energy-starved, ~1 a run. Refineries before the second Data Center: earning 5.9k to 3.8k a run. |
| o1, o2 | worse | Chaining: a short opening program that loads the economy over itself. The first 600 days are bound by the one processor either way (about 300 credits by day 100). |
| g1-g6 | 0.74-0.82, 128-140 | Geopolitical Intelligence first, then Fund Nationalists. From 300 credits (v5's gate) little; from 150 credits (g2, 30 a pass) the fleet gains ~10%; more funding adds nothing (fleet 140 at a record rank 8-9). |
| k1-k3 | 0.77-0.83, 140 | Funding at run end (the gap runs the alert at the retired rank): no further gain. |
| j1-j3, L1, L2 | ≤0.75, 124-132 | Energy or credits moved from funding to panels or the driver: yards ×1.10 at best, the fleet smaller. |
| s1-s4, x1, d1, d2 | 0.71-0.80, 133-140 | Shortening: the funnel band out (s1, no loss), domes and Proving Grounds out (s3, ~5% lower on seeds 4-9); Industry row 1's pick (x1: credit income ×1.05, unpicked before) for Aerospace row 5's never reached. Domes from 400 credits: no change. |
| **v7 (shipped)** = x1 | 0.80, 137 on seeds 4-6 × 20 (v6: 0.67, 124) | g2 + s1 + the pick: 79 lines. |

**No timeline specialization.** Matt's starting idea, a cycle of specialized timelines feeding
the records, was weighed against the records' params and not built: the Earth Tech record
gives Focus control `0.25 × E / (E + 100,000)` (the programs' 200-1,200 Earth Tech a
timeline: under 0.3%; even the generalist's 10,000-12,000: 2-3%), the credits record `×(1 + C / (C + 1,000,000))` (~80,000 a timeline: ×1.07 already,
a dedicated timeline perhaps ×1.09), an axis's investment only softens the Fund
cross-penalty, and Insight feeds the Cortex, which never opened. Each timeline plays the same
economy; the hypervisor ticks Aerospace (control is 0.25% a positive rank: about 2% of the
other tracks' passive at the ranks v7 reaches, so the tick moves little).

## What limits it

- **Earning.** A run earns ~6,000 credits against the generalist's 13,000-20,000. Every
  line costs a step, so the build loop spends about half its steps on lines with nothing to
  do; the generalist buys by direct action at no step cost. Its runs also last ~1,600 days
  to the programs' ~1,100 (Recreation Domes raise the boredom cap; the programs rarely
  afford the 300 science and the domes), so fewer calendar days fall in retirement gaps.
- **Launches.** The Mass Driver opens at Aerospace row 2, mid-timeline, and is rebuilt
  each run after ~600 days of build-up, then fires once per 100 He-3 with 200 energy on
  hand, which a run near its energy balance rarely has: a few launches a timeline (×1.0-1.02)
  against about 66 (×1.13). v4 reached 10-20 on seed 1, inside the noise; L1 bought launches
  with the Funds' energy and lost fleet.
- **Nationalist rank, now matched.** Funding from 150 credits (v7) brings the fleet from
  ~125 to ~138; more funding adds nothing. Its cost is the launches: energy and credits
  spent on Funds can't charge the driver, and the reverse trade (L1) lost 10% of the fleet.
- **The readings.** Process Telemetry (building counts, energy a day, run day) waits on
  quest 2.2 (Artificial Cognition: 25,000 credits, 1,000 titanium, 1,000 circuits, 2,000
  science); Bootstrap (every `%` and the run and timeline readings, `focus`, `pick`, `send
  science`) on Fringe row 7. Neither came in any career, so the hand played Bootstrap's
  lines throughout and the Cortex never opened. Artificial Cognition sits on Society row 1
  and keeps its progress across a timeline's runs, so a timeline given over to it (about
  60,000 credits' worth with the titanium and science bought, a timeline of this economy's
  earnings) might open Telemetry for the rest of the career: not tried, and its readings
  would need a rewritten economy to pay.
- **Bootstrap is out of reach for any player here, not only these programs.** Fringe has no
  passive growth and starts each timeline at 0; row 7 is `100,000 × 7 / 12` = 58,333
  Earth Tech within one timeline, from science sent and Fringe's own project (the Fringe
  Institute, 0.92 a day, ~33,000 a timeline at best, itself behind row 1). The programs make 200-1,200 Earth Tech a
  timeline in all, the generalist 10,000-12,000 (its Fringe row: 0 in every timeline). So
  the ruling's "the programs fund Bootstrap themselves" can't be met, and the set sends no
  science (the hypervisor's `send science 0%`): research needs every unit.

## What a program wanted to say or read and couldn't (suggestions, not built)

1. **How many of a building it owns** (before Telemetry): to say "a panel per Data Center",
   "the Mass Driver is up", "stop at 4 depots". Suggest `owned <building>` open with
   Conditional Logic.
2. **Energy a day** (net): consumers were gated on the stored energy instead, which reads
   full while idle and empty while the driver charges. Suggest `<resource> net`.
3. **Whether a research is done:** research is ordered by stock gates
   (`if science > 400`), and Labs can't stop once it is all bought (a science band
   didn't help). Suggest `researched <item>` (and `not`).
4. **A done line that costs nothing:** a met `build ... up to` or `research` still takes a
   step, about half of every pass. Suggest done lines pass free like notes, or an `every N
   days` block.
5. **Funding per cost:** `fund <project> N` sets one rate on every cost, but Artificial
   Cognition's costs differ 25×. Suggest `fund <project> <resource> N`.
6. **More than one and/or a condition** (`if A and B or C`): split into nested ifs, which
   aren't allowed either (an indented `if` is refused). Suggest one level of nesting.
7. **The run's day, the year or the alert level:** to fund Nationalists or launch late in
   the run, or push the run before the arrival. All three wait on Process Telemetry (the
   hand treats the run day as open, but under it plays only its `load`, `assign
   processors`, `research` and `retire` lines and Bootstrap's verbs, never a `build` or a
   command such as Fund). Suggest `run day`, `year` and `alert level` open with Conditional
   Logic: they are the clock a program plans by.
8. **Bootstrap within reach:** 58,333 Fringe Earth Tech in one timeline (above) is several
   times what any player makes. Suggest Fringe's progress carried across timelines, or
   Bootstrap on an early row.
9. **A run's Cortex** never opened (quest 2.2 never done), so a saved setup had nothing to
   load: the shipped set carries none.
10. **The Mass Driver's cargo and charge:** it sat full of He-3 for whole runs while Cloud
    Compute and Funds kept energy under its 200; the program can only guess from the He-3
    stock at its cap. Suggest a `driver cargo` reading (or `driver full`), so earning and
    funding hold back only while the driver waits.

## Defaults taken (open rulings, staging Dec 7)

Programming and Conditional Logic granted at the hand-over if missing (every career here
lacked `programming` and `logic_if` at the hand-over); Cortex setups written straight into the library; the generalist
plays live to Act 2. 293 landed whole, so no 293 gap needed working around.
