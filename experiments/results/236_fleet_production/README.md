# 236: Earth's ship production (one seeded draw) and the cost refit

Rules revision 74 → 75. Matt's rulings (2026-12-04, design doc Storyline tab, Act 2 build
table row C): the player doesn't choose what Earth builds; unlocks are rewarded; battles
look diverse on both sides; the start's pair is a little worse per industry.

## The model: a cost-weighted draw (not the yard model)

Each new ship is drawn from the open types, type `t` with weight
`warships.draw.weight[t] × m_t / cost[t]`, `m_t = 1 + track_boost × the points of the Earth
Tech track whose upgrade opens t` (1 for Picket and Cutter). Seeded: the game's `warships`
stream (declared by the `scouts` module); the mock and the sweeps draw from
`Stream::new(seed, "warships")`. The drawn ship waits in `Swarm::next` until the points pay.
`battle::fleet::draw`; config `configs/battle.json` `warships.draw` (`placeholder: true`,
every base weight 1, `track_boost` 0.0001 a point).

Why the draw and not the yard model: the game's production already pays a ship the day its
points are in, with no yards (225's shipyards are display only); a yard model would add yard
state, queues and timing to `scouts::day`, while a draw changes only which type comes next.
Cheap ships come more often (count ∝ 1/cost, so each open type gets about the same share of
points at equal weights); every unlock adds a type with `m ≥ 1`, so the start's share falls.

`track_boost` 0.0001: Earth Tech's passive growth alone (0.5 a day per open track) puts every
track near 7,000 points by 2160 and 14,000 by 2200 in timeline 1, so every type is open
before production starts and `m` is about 1.7 at 2160 and 2.5 at 2200. A first try at 0.001
crowded the start's pair out entirely (17 ships at the arrival, none a Picket or Cutter).

## The old orders' jobs and what took them over

| Job | Old | Now |
|---|---|---|
| The game's production order | `warships.mix` via `fleet::next_type` (232) | `fleet::draw` over `earth_tech::ship_draw` (open types and track multipliers), `Swarm::next` |
| The warships cheat | `warships.mix` over every type | the draw over every type, multiplier 1, the game's `warships` stream |
| The arrival read's cheat fleets (`tests/arrival_read.rs`) | `next_type` | the draw, `Stream::new(seed, "warships")` |
| The battle mock's fleet (`build_fleet`, wasm `battle_fleet`) | the last `fleet.stages` stage whose types are unlocked, its mix by smooth round robin | the draw over the unlocked types, `FleetInput.seed` (the mock's seed); yards unchanged |
| The mock's unlock buttons | the stages | `start` and `all` presets (`battleData.ts` `UNLOCKS`) |
| `hh-sim battle --count/--industry` fleets | `first_ships` / the stage | `drawn_ships(…, --seed)` / `build_fleet` |
| `hh-sim battle sweep --mixes` | a mix replaced the stage's | a mix sets the draw's weights (a type not named is never drawn) |
| `hh-sim battle arrival` fleet order | `next_type` with the counts as the mix | the same interleave, local to hh-sim (`arrival_order`), so 233/235 figures compare |
| `--stage` | a stage's types | removed; `--unlocked` |

## Swarm diversity

Every wave fielded Lancers and Drones; wave 1 nothing else. Wave 1 gains one Scout (an
existing row), so every wave has three rows or more. Wave sizes unchanged.

## Cost refit (`calib.py singles --fit`, rank 5, 16 seeds)

Tuning seeds 1-16 ([tune_singles_r5.txt](tune_singles_r5.txt)) gave the fit; fresh seeds
3839-3854 ([fresh_singles_r5.txt](fresh_singles_r5.txt)) are the table in
docs/rules/arrival.md. The counts are cost-free, so the start's penalty was then cut from
× 1.25 to × 1.15 on the fresh counts (`--reuse`): at 1.25 Picket and Cutter needed about 34%
more points to win than the others' mean, more than "slightly less value per industry". At
1.15: Picket 398k, Cutter 407k; the others 314k-367k (mean 333k), so the pair is about 20%
worse per point than the mean type and 8-11% worse than the dearest other (Carrier).

| Type | Cost (was) | B50 fresh |
|---|---|---|
| Picket | 1700 (1500) | 398k |
| Cutter | 2200 (1900) | 407k |
| Hornet | 2350 (2500) | 316k |
| Tender | 1400 (1400) | 314k |
| Ranger | 2200 (2150) | 337k |
| Carrier | 10200 (9850) | 367k |
| Dreadnought | 11550 (11200) | 331k |
| Ark | 6250 (6200) | 325k |

## Production's own mix ([fresh_mixes_r5.txt](fresh_mixes_r5.txt))

By budget share as the draw gives it with every type open: `drawn_flat` (all multipliers 1)
368k, `drawn_2200` (track types at 2.5, about timeline 1's arrival) 368k, the start's pair
alone 382k. So production's mix needs about 15-17% more than the best single type (Tender
314k), over 235's ~10% bar for an all-type mix; part is the pair's 15% penalty and wave 1's
Scout. Leave-one-out: dropping Tender, Dreadnought or Cutter lowers B50 12-15%; Hornet and
Ark are worth their share (+3%).

**Is unlocking rewarded per point?** Only a little. On the confirm seeds 3855-3870 (budgets
200k-600k, a finer grid, [weights_confirm_r5.txt](weights_confirm_r5.txt)): the pair alone
379k, `drawn_flat` 356k, `drawn_2200` 346k, so a fleet with every type open needs 6-9% fewer
points than the pair alone; the rest of the pair's ~20% handicap is eaten by mixing, which
costs 10-13% against the best single type. (235's fresh read had the pair alone, 332k, at
least as good as an even all-type mix, 339k: unlocking was not rewarded per point before.)
Wave 1's Scout is not the cause: with it removed (tuning seeds) the drawn mix and the pair
alone score the same (379k, 382k).

**Draw weights tried** (spare time): halving Tender's and Dreadnought's weights (the two
whose leave-one-out helped most) read 374k → 315k on tuning seeds 1-16, but on the confirm
seeds with the finer grid 346k → 343k: a budget-grid artifact (the default grid steps ~23%).
Not adopted; every weight stays 1.

## Timeline 1's own fleet still falls in wave 1

Calendar only, no runs, fresh seeds 3839-3854 ([fresh_timeline1_wave1.txt](fresh_timeline1_wave1.txt)):
every seed's fleet (18-37 ships) is wiped out in wave 1. The placeholder rule holds.

## Raw rows

`rows_singles_r5_s3839_fresh.json`, `rows_mixes_r5_s3839_fresh.json` (also kept in
`out/keep/236_fleet_production/`).
