# 337: fewer, stronger ships and counters

Goal (Matt, Dec 11): about 10-20 Earth ships at the mothership's first fall, the yards
building 70% or more, the counter table re-fit along Matt's leans, worth and threat re-fit,
the strongest player's first fall still near timeline 4.

## Baseline on main (rev 126, seeds 5003-5026, 24 careers × 8 timelines)

| read | first falls | ships at wave 1 / 3 (median) | yards' share |
|---|---|---|---|
| hands-free | 24/24; median t5, mean 4.67, none in t2 | 51.5 / 45 | 93.8% (own ships median 3) |
| skilled | 7/24 | 48 / 43 | 97% |

k = 45 / 15 = **3** (the count meeting the mothership, wave 3; wave 1's 51.5 gives 3.4,
also 3). The yards' share already clears 70% on main.

## The rescale (k = 3)

Earth ships only: hull 300 → 900 small, 1500 → 4500 big; every ability's strength ×3;
`cost` (yard points) ×3; the player's ship rows in `content/projects.json` ×3. Pair
reaches × √3 as 239's (each ship stands for three, so it covers as many partners):
carrier_escorts 433 → 750, ranger_spots_hornets 693 → 1200, tender_mends_big 260 → 450.
`build_days` kept (255's ruling, by size: a ship is one project, not a count); the shipyard's
output kept (the yards' points buy a third as many ships); weapon reaches, speeds, the
formation and the swarm unchanged.
`--battle-config` arms: `farm/battle_k3.json` + `farm/baseline_k3.json` (ship_price_mult 6,
the same ×3 as the content rows).

Plain k = 3, hands-free 5003-5026: 18/24 fell, median t7, one in t2, ships 19 / 18 at
waves 1 / 3, yards 94.7%; skilled 5/24, 16 ships, 100%.

## Counter table (238's bar, `cycle.py`)

calib rank 5, 16 seeds, B50 = points to beat all three waves on half the seeds.

| table | best single | best mix | margin |
|---|---|---|---|
| main (k 1) | Dreadnought 823k | even_all 654k | +20.5% |
| old table at k 3 | | | +25% |
| Matt's leans, Ranger Drone-leaning (1.0-2.5 spread) | Ranger ~470-530k | | −14%, −4%, −16% |
| Ranger Drone 1.1 / Lancer 0.7 / mothership 1.4 / fast 1.5 (UI) | | | +8.3% |
| UI + Carrier escort pair × 2 (UM) | | | +12.5% |
| UM, Picket and Cutter fast 0.6 (shipped) | Ranger 580k | ranger_carrier 507k | **+12.6%** |

The Ranger's rail one-shots rank-5 Drones once its Drone counter passes ~0.97, so a lone
Ranger fleet stays best under any Drone lean on it; its lean goes to the mothership and fast
ships instead (asked as question 1, default shipped). Lower Drone counters on the other small
ships also lower their fitted worth, so the margin barely moves with them.

Shipped worths (319's random-mix fit, k 12.31): Picket 0.53, Cutter 1.24, Hornet 0.91,
Tender 0.81, Ranger 0.88, Carrier 1.42, Dreadnought 1.39, Ark 1.20; costs moved with each
worth (strength per point unchanged; rounded to 50).

## Threats (278's played re-fit)

417 starts from the k 3 skilled careers × 8 ratios × 8 battles (27k fights), final table:
corrections × 1.018, 0.997, 1.014 on 0.71 / 0.70 / 0.71, so kept; `ratio_for_90` 1.135
(1.13 shipped). Shown against won: within a point across all waves; wave 3 worst 7.8
points (shown higher near even), waves 1-2 within ~2.

## swarm_scale search (hands-free 5003-5026)

On candidate UM (`farm/c1_s*.json`): the shipped table less its last two steps (Picket and
Cutter on the fast role 1 there, 0.6 shipped; worths and costs re-fit after), so the fresh
read below is the shipped table's first.

| swarm_scale | median first fall | in t2 | paired vs main (SE) | ships w1 / w3 | yards |
|---|---|---|---|---|---|
| 2.3 | t2 | 14 | −2.04 | | |
| 2.6 | t3 | 5 | −1.50 | | |
| **3.0** | **t4** (mean 4.33) | **0** | −0.33 (0.40) | 18 / 16.5 | 94.4% |
| 3.3 | t6.5 | 0 (7 never) | +2.12 | | |

3.0, unchanged from main.

## Fresh read 1 (seeds 5027-5050), and what it moved

Main's side at a22bd2b (main's rules, rev 126, with the own-ship counts); the branch at
ec61103, with Picket and Cutter at 0.6 on the fast role (a step after the search, made to keep a
scout test's band).

| read | fell | first fall median (mean) | in t2 | paired vs main (SE) | ships w1 / w3 | yards |
|---|---|---|---|---|---|---|
| hands-free, main | 23/24 | t4 (4.42) | 0 | | 53 / 47 | 93.4% |
| hands-free, branch | 19/24 | t5 (5.62) | 0 | +1.21 (0.62) | 20 / 19 | 95.0% |
| skilled, main | 9/24 | t9 (7.83) | 0 | | 43 / 39 | 97.7% |
| skilled, branch | 5/24 | t9 (8.33) | 0 | +0.50 (0.50) | 18 / 17 | 100% |

(Never counted as 9.) The fall moved: the 0.6 fast role lets more scouts escape (225's read
below), the swarm gains intel, waves come stronger. On the tuning seeds (5003-5026), the
shipped table (paired vs main):

| arm | first fall median (mean) | in t2 | never | paired (SE) |
|---|---|---|---|---|
| fast 0.6, swarm_scale 3.0 | t5 (5.54) | 0 | 4 | +0.88 (0.44) |
| fast 0.6, 2.9 | t5 (5.29) | 0 | 3 | +0.62 (0.41) |
| fast 0.6, 2.8 | t4 (4.58) | 1 | 3 | −0.08 (0.48) |
| **fast 1, 3.0 (shipped)** | **t4 (4.58)** | **0** | 1 | −0.08 (0.45) |
| fast 1, 2.9 | t3 (4.12) | 0 | 0 | −0.54 (0.39) |

No `swarm_scale` met both bars on the 0.6 table, so the next knob was the step that moved
it: Picket and Cutter back to 1 on the fast role, `swarm_scale` 3.0 kept.

Scouts (225's read, `HH_SCOUTS_READ`, timeline 1, seeds 1-20), destroyed of each wave and their
median years: wave 2 16 of 49, 4.0 (main 22 of 49, 5.3; fast 0.6: 11, 6.7); wave 3 46 of 49,
4.0 (main 44 of 53, 4.4; fast 0.6: 29 of 53, 3.8).

238's bar on fresh battle seeds 5027-5042 (rank 5, 16 seeds; the fast role moves nothing
here): best single Ranger 592k, best mix ranger_carrier 516k (range 573k), **+12.9%** on both
tables.

## Players' own ships at the new scale

Skilled finishes no ship of its own (fresh read: 0 in 192 timelines; main 1.16 a timeline
before wave 1, nearly all Cutters); `--knobs ship_share=90` on 5003-5026 still 0, so not its
share. The hands-free set builds one before the fall (19 of 19 falls; main median 3). The
player's price per strength is unchanged (× 3 for × 3 strength); a Cutter now costs a
timeline's ship funding several times over.

## Fresh read 2 (seeds 5051-5074): the final read of the shipped rules

The branch at 9a00812 (fast role 1, `swarm_scale` 3.0) against a22bd2b:

| read | fell | first fall median (mean) | in t2 | paired (SE) | ships w1 / w3 | yards |
|---|---|---|---|---|---|---|
| hands-free, main | 22/24 | t4 (4.71) | 0 | | 53.5 / 48.5 | 94.0% |
| hands-free, branch | 23/24 | t4 (4.71) | 1 | +0.00 (0.51) | 21 / 21 | 95.2% |
| skilled, main | 10/24 | t9 (7.58) | 0 | | 43 / 38.5 | 96.6% |
| skilled, branch | 9/24 | t9 (7.83) | 0 | +0.25 (0.50) | 11 / 11 | 100% |

21 ships, over the band by one: the re-fit's cheaper small ships (Ranger, Hornet) buy more per
yard point than 45/3 assumed. Yards and swarm together (the strength ratio held), tuning seeds:

| arm | first fall median (mean) | in t2 | never | paired (SE) | ships w1 / w3 |
|---|---|---|---|---|---|
| × 1 (fast 1, 3.0) | t4 (4.58) | 0 | 1 | −0.08 (0.45) | 20 / 18 |
| × 0.85 (510 + 20.4, 2.55) | t3.5 (4.46) | 1 | 2 | −0.21 (0.61) | 17 / 17 |
| × 0.8 (480 + 19.2, 2.4) | t4 (4.75) | 1 | 4 | +0.08 (0.49) | 17.5 / 17 |

One career in t2 shows at about 1 in 24 across the arms and the fresh reads alike (main had
one in read 3): fewer ships, lumpier fights.

## Read 3 (seeds 5075-5098): the × 0.8 arm, reverted

The × 0.8 arm shipped for a fresh read (2289988) against a22bd2b:

| read | fell | first fall median (mean) | in t2 | paired (SE) | ships w1 / w3 | yards | own ships |
|---|---|---|---|---|---|---|---|
| hands-free, main | 22/24 | t4 (4.58) | 1 | | 53 / 47 | 94.2% | 3-4 at the fall |
| **hands-free, branch** | 23/24 | **t4 (4.58)** | **0** | +0.00 (0.51) | **17 / 16** | **94.1%** | 1 |
| skilled, main | 9/24 | t9 (7.67) | 0 | | 44 / 42 | 97.4% | 1.21 a timeline |
| skilled, branch | 7/24 | t9 (8.17) | 0 | +0.50 (0.53) | 15 / 15 | 100% | 0 |

It met every fall and count bar, but 238's bar broke: on the same battle seeds (5027-5042)
the margin is +12.9% at `swarm_scale` 3.0 and **+0.1%** at 2.4 (a lone Tender fleet, cheap with
repair, is the best single against the weaker waves: 454k against the Ranger's 493k; seeds
5075-5090 +3.2%). Matt's #12410 left no time for another pass, so 2289988 is reverted: the
shipped rules are read 2's (21 ships at the fall, 238's bar +12.9%). Shrinking the ships
further needs the Tender's cost re-fit at the lower swarm (or its repair trimmed) before the
yards and swarm move.

## Files

- `falls.py`: each career's first fall from handsfree text or timelines JSON; `paired.py`:
  per-read summary and paired first-fall difference with SE.
- `rescale.py K IN OUT`: Earth ships × k (hull, abilities, cost); `--threats`, `--set`.
- `price_arm.py`: a `configs/baseline.json` arm. `counters.py`: Matt's leans table.
  `gen_mixes.py`: 319's with fleet sizes 4-14. `refit.py`: worths in, costs ∝ worth.
- `cycle.py BASE LEAN TAG [--table F]`: counters → odds read → worth fit → refit → calib
  singles and mixes → the margin line.
- `farm/`: the arm configs farmed.
