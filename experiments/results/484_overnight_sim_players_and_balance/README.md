# 484: the sim players on the current game, and balance leads

Player code, hands-free programs and docs only: no rule, content or config number moved, and
`RULES_REVISION` stays 194. How the players play now: [docs/generalist-growth.md](../../../docs/generalist-growth.md);
the knobs: [docs/rulings/sim-knobs.md](../../../docs/rulings/sim-knobs.md). This page is the evidence.

## The measure

Fleet strength held at the arrival, the mean of timelines 2-4, one number a career, paired by
seed; beside it, how many of those three timelines were won and the credits a timeline.

```
python q.py <sha> <first seed> <n> <name>[=knob=v,...] --axes nhr --player skilled,medium [--extra "..."]
python cmp.py <base>.jsonl <arm>.jsonl ...     # paired difference and its SE
python pool.py <base1>,<base2> <arm1>,<arm2>   # one arm on two seed ranges, pooled
python mkt.py <file>.jsonl ...                 # launches, Promotes, engines, speculators' cut, ATLAS
```

`queues/` holds the runs behind every arm here (each takes the sha it farmed). Names with `full` run
without `--lean` and so carry the market's numbers. A `trial=` knob in an old queue was a temporary
switch for the change being read, gone now. `farm/battle_*.json` is `configs/battle.json` with
another `swarm_scale`.

## Fresh read

Seeds 6897-6944, 48 careers a cell. "Before" is main at `6ebb4c4c` with its own players, on the same
rules and seeds. Fleet, timelines won of 3, credits a timeline.

| Axis | Player | Before | After | Change (SE) | Over the tier below (SE) |
|---|---|---|---|---|---|
| Nationalist | skilled | 152 / 0 / 219k | 765 / 3.00 / 2,050k | +613 (6) | +391 (7) |
| | medium | 120 / 0 / 88k | 374 / 2.02 / 2,617k | +254 (4) | +114 (4) |
| | casual | 105 / 0 / 105k | 260 / 1.98 / 713k | +155 (3) | |
| | simple | | 336 / 2.04 / 1,379k | | +76 (2) over casual |
| Humanist | skilled | 103 / 0 / 218k | 832 / 3.00 / 2,807k | +729 (6) | +560 (7) |
| | medium | 80 / 0 / 109k | 272 / 1.98 / 3,505k | +192 (2) | +64 (2) |
| | casual | 78 / 0 / 115k | 208 / 0.40 / 727k | +131 (3) | |
| Rationalist | skilled | 99 / 0 / 179k | 555 / 2.98 / 2,011k | +456 (5) | +301 (7) |
| | medium | 77 / 0 / 111k | 254 / 1.98 / 2,688k | +177 (4) | +55 (4) |
| | casual | 72 / 0 / 96k | 199 / 0.21 / 641k | +127 (2) | |

Medium earns more credits than skilled and holds half the fleet: skilled pays its goods and credits
into Carriers and several ships at once, medium launches them and funds one ship at a time.

Careers of 48 that won each timeline (timeline 1 is always lost):

| | Timeline 2 | 3 | 4 |
|---|---|---|---|
| skilled, Nationalist / Humanist / Rationalist | 48 / 48 / 48 | 48 / 48 / 48 | 48 / 48 / 47 |
| medium | 48 / 48 / 38 | 48 / 47 / 48 | 1 / 0 / 9 |
| casual | 45 / 5 / 2 | 47 / 6 / 1 | 3 / 8 / 7 |
| simple (Nationalist) | 48 | 48 | 2 |

The market, means over timelines 2-4 (Nationalist unless said):

| | Launches | Promotes | Engines bought | Speculators' cut of launch pay | ATLAS asked / paid (Insight) | Insight made |
|---|---|---|---|---|---|---|
| skilled | 432 | 52 | 13 | 11% | 22.8k / 4.8k | 10.7k |
| skilled, Humanist | 604 | 61 | 14 | 12% | 33.4k / 8.7k | 14.2k |
| skilled, Rationalist | 448 | 28 | 16 | 12% | 10.7k / 3.0k | 9.5k |
| medium | 508 | 7,188 | 17 | 10% | 36.8k / 4.7k | 9.4k |
| simple | 424 | 8,612 | 0 | 40% | 17.2k / 5.8k | 13.8k |
| casual | 241 | 0 | 0 | 34% | 0.2k / 0.1k | 15.7k |

## Where the old players played badly

From one traced career of each tier through timeline 2:

- One Helium-3 pad for the whole run, on every tier: 20-30 thousand credits a run where the same
  run can earn 200-400 thousand.
- Projects paid from the first day, out of the opening's own titanium and credits. One casual run
  never launched at all.
- Processors and Data Centers bought with no energy for them: a run stood at 0 energy for 2,000 days.
- A pad loading titanium that the next building also wanted: half full, no launch for 300 days.
- The quest's building and a bottleneck's maker saved for ahead of anything that earns.
- The Humanist's Meditation Gardens, bought at any price: two credits in five.
- Pickets, Hornets and Tenders funded where the same goods made Carriers.

## What moved the fleet

Development seeds 6657-6680, 24 careers, Nationalist, skilled. Each row against the build before it,
so rows don't add.

| Change | Fleet | (SE) |
|---|---|---|
| The growth rules (several pads and goods, priced purchases) with the talent path | 154.5 to 444 | |
| Society alone until Carrier-class (`YardsFirst`) | +110 | 9 |
| The best class first, and paid while the run grows | +81 | 12 |
| Each project takes its goods from what those before it leave | +36 | 12 |
| The Dome's blueprints before Promote's research | +65 | 9 |

**Dropped, level or worse:** the AEGIS Program's track after the Carrier's, +111 (10), as good as the
Carrier's alone; the AEGIS Program's instead of it, -54 (7); goods kept off the pads for the best class,
-31 (11) against launching them; growing on purchases up to 100 days -1 (14); credits paced over the days
left (`spread` 0 and 70) 0 (10), 0 (12); Theorems left out or capped +19 (12), +18 (14), at the cost of
timeline 1; the review's four changes to what is bought (a project's draw in the energy plan, a
half-full Buy Power test, a payable check on the quest, no growth late) -11 to 0 (0-8). Engines bought
ahead of the waves, resting a good, a reserve for the first days and goods saved for the best class
were read on earlier builds and were level or worse too.

## Balance arms

Seeds 6657-6680, 24 careers (6657-6704 where a row says 48), Nationalist unless said. Fleet,
timelines won of 3, credits a timeline; each difference is paired against the same player on the shipped numbers.

Shipped: skilled 760 / 3.00 / 2,055k, medium 379 / 2.04 / 2,585k, simple 338 / 2.04 / 1,379k.

**How hard the arrival is.** Percent of careers that win timelines 2 / 3 / 4 (48 careers, 24 where
marked *); the hands-free set on fresh seeds 6945-6968, six timelines: the timeline of its first win.

| Arm | skilled | medium | simple * | casual * | Hands-free set's first win (of 24) |
|---|---|---|---|---|---|
| shipped (`swarm_scale` 2.2, `ship_price_mult` 0.7) | 100 / 100 / 100 | 100 / 100 / 2 | 100 / 100 / 4 | 94 / 98 / 6 (fresh 48) | 2 (20 careers), 3 (4) |
| swarm 3.3 | | 96 / 100 / 4 * | 54 / 63 / 21 | 4 / 4 / 0 | 2 (5), 3 (6), 4 (7), 5 (2), never (4) |
| swarm 4.4 | 100 / 100 / 33 | 60 / 31 / 15 | | | never |
| swarm 6.6 | 13 / 79 / 71 | 0 / 0 / 0 * | | | never |
| ship price 1.4 | 100 / 100 / 88 | 73 / 94 / 27 | | 21 / 33 / 42 | not read (`handsfree` takes no `--set`) |
| ship price 1.4 and swarm 3.3 | 92 / 100 / 8 * | 0 / 0 / 0 * | | | not read |
| ship price 1.4 and swarm 4.4 | 25 / 75 / 50 * | | | | not read |

Ships the player builds a timeline, as shipped and at ship price 1.4: skilled 19.7 and 9.3, medium 10.8
and 5.4, casual 5.5 and 3.2. Skilled's 19 (fresh seeds) are 10 Cutters, 6 Pickets and 3 Carriers of a
fleet of 27.

**One number at a time**

| Arm | Player | Fleet (SE) | Credits (SE) |
|---|---|---|---|
| ship price 1.4 | skilled, 48 careers | -344 (6) | +8k (15) |
| | medium, 48 careers | -137 (5) | +49k (32) |
| Carrier at 216,000 credits (144,000 shipped) | skilled, 48 careers | -110 (7) | -6k (19) |
| Carrier at 288,000 | skilled | -169 (10) | -24k (31) |
| Projects take 60 credits a day, not 30 | skilled | -10 (13) | +31k (32) |
| ATLAS never paid | skilled, 48 careers | +16 (9) | +290k (19) |
| ATLAS paid half his price | skilled | +20 (11) | +170k (24) |
| never paid | skilled, Humanist | +19 (16) | +139k (34) |
| | skilled, Rationalist | 0 (12) | +97k (26) |
| | medium, 48 careers | +8 (4) | +262k (21) |
| | simple | +1 (2) | +33k (4) |
| ATLAS asks at most 4 a day, not 8 | skilled | +8 (14) | -26k (29) |
| at most 2 | skilled | -2 (10) | -18k (33) |
| at most 1 | skilled | +24 (8) | +5k (31) |
| ATLAS's blows harder (below), paid | skilled | -4 (11) | -70k (29) |
| the same, never paid | skilled | -2 (7) | +203k (25) |
| Two Proving Grounds a run | skilled | -99 (11) | -245k (22) |
| Eight a run | skilled | -407 (9) | -1,116k (22) |
| Eight a run, making 8 Earth Tech a day, not 2 | skilled | -374 (11) | -996k (21) |
| the same, at 200 credits and 1 energy a day | skilled | -284 (7) | -889k (24) |
| Fuel Cell Arrays allowed (`cells=1`) | skilled | -341 (14) | -264k (29) |
| the same, making 30 energy, not 15 | skilled, 48 careers | -34 (10) | +662k (22) |
| | skilled, Humanist | -53 (20) | +853k (39) |
| No Arbitrage Engines | skilled | -115 (10) | -508k (25) |
| | medium | +7 (5) | -712k (22) |
| No Promote (nor its research) | medium, 48 careers | +4 (5) | -108k (22) |
| Trade Promotion at 200 science, not 600 | medium, 48 careers | +1 (5) | +61k (19) |
| One good only | medium | -32 (5) | -532k (24) |
| Vigilance's Nationalist and smaller-wave talents | skilled | -74 (12) | -276k (23) |
| those, the Promote talent and Patriotic cover | skilled | -106 (9) | -319k (25) |

Reading them:

- **ATLAS.** Paying is each player's default (`appease=100`, the engine's own). Unpaid, his three
  actions land whole and the Insight buys talents instead. His top price at a half or a quarter changes
  nothing. Harder blows (grid 50-90%, not 25-60; fracking 80-100%, not 50-80; land rush 3-9 times, not
  1-3) don't make paying worth it either: under them the player who never pays earns 273k (28) more.
- **Proving Grounds** are bought early in each run by `pg_run`, ahead of growth that would have paid
  back, so part of the loss is the player's timing. What doesn't rest on that is the pair with the same
  eight: four times the Earth Tech, +33 fleet (SE 10).
- **Fuel Cells** at 30 energy earn a third more, and the fleet falls a little: they burn the propellant
  that Pickets and Cutters are paid in.
- Medium's credits don't become fleet: it funds one ship at a time and a project takes 30 credits a day.

### Speculators

Skilled and casual on the final players; medium, simple and the engines' price on an earlier build.

| Player | Fleet with none | Credits with none | Speculators' cut of launch pay as shipped |
|---|---|---|---|
| skilled (engines) | +97 (13) | +325k (43) on 2,055k | 11% |
| medium (engines and Promote) | +60 (7) | +571k (31) on 2,367k | 10.5% |
| simple (two pads, Promote, no engines) | +37 (2) | +438k (16) on 1,329k | 39-42% |
| casual (no counter at all) | +96 (3) | +854k (19) on 715k | 34% |

Arbitrage Engines at half price: -3 (15) fleet, -22k (33) credits: their price isn't what decides.
One good only (`steer=0`), final skilled: -119 (11) fleet, -603k (25) credits. Two pads and no Mass
Driver instead of as many as pay, earlier build: +31 (13), +32k (24).

### Talents (an earlier build, but for War Footing)

Against skilled's path (War Footing, boredom's cap, launch income and prices, then logistics):

| Path | Fleet | Credits |
|---|---|---|
| without War Footing (final player) | -141 (8) | +68k (37) |
| with Vigilance's Nationalist-gain and smaller-wave talents | -72 (15) | -198k (26) |
| with the larger-pad branch | -53 (15) | -164k (31) |
| with the Promote talent | -44 (13) | -112k (34) |
| the simple order medium and casual take | -157 (12) | -191k (24) |

## Ships for their price

Battle strength for each 10,000 credits of a ship's whole price (its goods at what the player's
program pays for them):

| AEGIS | Carrier | Ark | Dreadnought | Cutter | Picket | Tender | Ranger | Hornet |
|---|---|---|---|---|---|---|---|---|
| 6.6 | 4.3 | 2.7 | 2.3 | 2.1 | 1.8 | 1.0 | 0.8 | 0.7 |

## Hands-free programs

`handsfree --timelines 8`; "before" is the shipped sets on rules 194.

| Set | Aim | Before | After (seeds 1-24, or 8 of them) |
|---|---|---|---|
| `handsfree` (the benchmark) | the mothership | 0 of 12 | 24 of 24: 21 in timeline 2, 3 in timeline 3 |
| `full_roster` | Full Roster | 0 of 2 | 24 of 24 |
| `iron_wall` | Iron Wall; Overwhelming Force | 2 of 2; 0 of 2 | 20 of 24; 22 of 24 |
| `lean_fleet` | Lean Fleet | 0 of 2 | 8 of 8, timelines 2 to 6 |
| `two_minds` | Conscience Vote | 0 of 2 | 8 of 8 |
| `squeeze_play` | Powerhouse | 0 of 2 | 8 of 8 |
| `quick_start` and the rest | | still earned | unchanged |
| `twin_capstones`, `broad_front` | | 0 of 2 | not reached by any program tried: rows are 83,333 points apart |

**Fresh seeds 6945-6968** (six timelines, 24 careers each): the benchmark first wins in timeline 2 in 20
careers and timeline 3 in 4; its Full Roster 23, Iron Wall 20, Overwhelming Force 22. The Lean Fleet set
earns Lean Fleet in 23 of 24: timeline 2 in 9, 3 in 9, 4 in 2, 5 in 3.
