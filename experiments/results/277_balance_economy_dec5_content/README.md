# 277: economy fixes to the Dec 5 content

Rules revision 96. Player: the generalist (skilled), `timelines --timelines 3`, judged on
timeline 2. Tuning seeds 1-8; the confirming read on fresh seeds 4075-4082 (docs/seeds.md).

## Scripts

- `read.py BINARY TAG SEEDS [--jobs N] [--knobs k=v]` plays the careers into
  `out/277_balance_economy_dec5_content/reads/TAG/`; `read.py --table TAG [BASE]` prints the
  timeline-2 table: copies, credits share and all-costs share per building (`Fall::spent`),
  the Act 2 beats (median day an Earth Tech row was reached, `chronicle.pins`), t2 credits,
  waves won and fleet strength.
- `late_rows.py BINARY TAG SEEDS` runs `hh-sim late-row` for the Fusion Plant and the
  Superconductive Data Center: from timeline 2's start with the row granted, 20,000 days with
  the building allowed and barred.

Each content candidate was a release build of its own (content is embedded). Candidates and
their setb lines: `tables/candidates.txt`. Every read's table: `tables/`, `late/`.

## The passes (seeds 1-8)

| Pass | Read | t2 credits | What it showed |
|---|---|---|---|
| Baseline | main | 909,424 | Vault 50.7% of credits spent; Fusion, Fuel Cell, Garden, SDC never bought; 13-14 runs a t2 |
| Player | p1 | 1,012,492 (+11%) | boredom priced, Dream where it pays: 8-9 runs, Domes 52 → 9; Vault 78% (long runs) |
| Mass Driver | p2_nomd, p3, md1, md2 | md2 −1.3% vs p1 | barring it −13%; 400 cr + 80 Ti: none bought; md2 kept |
| Vault | v1-v7, p5_novault | v5 −9.8% vs md2 | barring it −24%; v5 33.2% (max 36.8%); v7 moved the share to Depots (39%) |
| Proving Grounds | v5pg1 | ≈ v5 | 4 land alone moved nothing (the payback cut binds on credits) |
| Fuel Cell, RE, Garden, PG | fx1-fx12 | fx9 −5.1% vs p1 | Fuel Cell at 2 propellant −41%; PG 400 → 64 bought, 1,000+ → none; fx9 kept |
| Late rows | L0-L4 | (late table) | below |

Proving Grounds' price is a cliff for the player (the 100-day payback cut under a rank): 400
credits read 64 bought a t2, 500-600 about 40, 700 and up few and Act 2's early beats +54-85%.

## Late rows (seeds 1-8, from timeline 2's start, 20,000 days)

| Candidate | Fusion: copies, credits vs barred | SDC: copies, credits vs barred |
|---|---|---|
| L0: as found (Fusion 5,000 cr + 750 energy; SDC 1,500 cr) | 4-5, −3.9% (2 of 8 better) | 0, ±0 |
| L1: Fusion 3,000 cr, 750 energy; SDC 600 cr | 0, −12.9% (saves for it, never builds) | 5-7, +6.3% (7 of 8) |
| L2: L1 with Fusion 0.5 He-3; SDC 300 cr ×1.3 | 0, −9.5% | 6-15, +10.9%, Earth Tech made −45% |
| L3: Fusion 3,000 cr, 200 energy | 7-11, −2.5% (1 of 8) | as L1 |
| **L4: Fusion 5,000 cr, 200 energy; SDC 600 cr** | **7-9, +6.5% (8 of 8)** | **5-7, +6.3% (7 of 8)** |

The 750-energy ignition was the Fusion Plant's problem, not its credits: the player saves
energy it cannot hold for long against the day's draw. At 200 it is bought and pays.

## The confirming read (fresh seeds 4075-4082)

| Bar | main | player fixes alone | final |
|---|---|---|---|
| Largest credits share in t2 (mean, max) | Vault 48.4%, 51.8% | Vault 79.8%, 81.7% | Excavator 25.2%, 26.2% |
| Dec 5 buildings bought in t2 (of 8) | 3 (Vault, Driver, RE 0.2) | 3 (Vault, Driver, PG) | 8 |
| t2 credits | 889,279 | 1,051,452 | 1,068,049 |
| Waves won (3 timelines × 8) | 26 | 29 | 31 |
| Runs a t2 | 13.75 | 8 | 8.25 |

Act 2's beats on timeline 2 (median day; final against player fixes alone, and against main):

| Beat | main | player fixes | final | vs fixes | vs main |
|---|---|---|---|---|---|
| proving_grounds_charter | 175.5 | 153.0 | 156.5 | +2% | −11% |
| fringe_first | 851.0 | 711.5 | 710.5 | −0% | −17% |
| lava_tube_vaults | 790.5 | 817.5 | 842.5 | +3% | +7% |
| artificial_cognition_tech | 1707.0 | 1041.5 | 1121.0 | +8% | −34% |
| price_growth_cut | 2792.5 | 1558.5 | 1920.0 | +23% | −31% |
| mass_driver_tech | 3042.0 | 1346.0 | 1467.0 | +9% | −52% |
| regolith_electrolysis_tech | 8429.5 | 5839.0 | 6096.0 | +4% | −28% |
| broadcast_tower_tech | 13189.0 | 11467.0 | 10029.5 | −13% | −24% |
| space_launch | 14549.0 | 9994.0 | 6837.5 | −32% | −53% |
| qearths_armada | 22403.5 | 21765.0 | 22289.5 | +2% | −1% |

Against main, the player fix moves the early beats far earlier (its runs last longer). Against
the player fix alone (the comparison the content passes were tuned on), 8 of 10 beats stay
within ±15%; `price_growth_cut` (+23%) and `space_launch` (−32%) do not. Space Launch comes
earlier with every candidate that made the Fuel Cell and Regolith Electrolysis worth buying
(fx1-fx12: −12% to −40%); `price_growth_cut` moves with the Proving Grounds' price (500: +3%,
600: +23%, 700: +54% on seeds 1-8), so no one price holds both.

## The two outlying beats (seeds 1-8, against the player fix)

| Read | Mass Driver | PG | t2 credits | Drivers / PGs a t2 | price_growth_cut | broadcast | space_launch |
|---|---|---|---|---|---|---|---|
| fin18 (committed) | ×1.3 | 600 | +2.9% | 32.6 / 36.1 | +49% | −14% | −26% |
| b1 | ×1.45 | 550 | +16.9% | 24.1 / 54.4 | +17% | −21% | −38% |
| b2 | 300 cr + 60 Ti + 40 circ, ×1.6 | 550 | +24.9% | 17.9 / 62.0 | +12% | −40% | −40% |

Fewer Mass Driver segments make the economy stronger (credits, Proving Grounds, waves 31 →
36-37), so the player overbuys them at ×1.3; but the stronger economy brings Space Launch and
the Broadcast Tower earlier still. Neither candidate holds the beats; the committed prices stay
the closest to the player fix's pacing. `price_growth_cut` reads +23% to +49% across the same
prices on different seed sets: its median is noisy at 8 seeds.

Final copies a t2 (fresh seeds): Fuel Cell 46.5, Proving Grounds 36.8, Mass Driver 31.6,
Meditation Garden 19.9, Regolith Electrolysis 13.0, SDC 7.5, Vault 7.0, Fusion 1.1, Research
Lab 26.4 (copies are summed over a timeline's runs; per run the Research Lab is about 3 in
every read).
