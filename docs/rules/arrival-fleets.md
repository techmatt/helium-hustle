# Arrival: odds, mixed fleets and ship costs (module `arrival`)

Part of the arrival's rules ([arrival.md](arrival.md): the waves, fleet strength, the record,
params), split from it in 345: the shown odds, counters and pairs, and what a ship costs.

## Odds (278, 281)

Matt's ruling ([../rulings/battle.md](../rulings/battle.md), *Odds*): an even fight (the
battle summary's ratio, Earth's strength over the wave's, 1.0) is about a coin flip and the
odds rise smoothly with the ratio; nothing wins by hidden luck (281: the spread is the
battle's own). `ratio_for_90` is the ratio the battle itself wins about 9 in 10, measured
and set to match, so the summary's odds are true: `arrival::win_odds(r) = r^k / (1 + r^k)`,
`k = ln 9 / ln ratio_for_90`. The odds are display only; no rule reads them.

**Why the battle spreads at all.** A fight is decided by its start (fleet, hulls, seed), but
the estimate is not exact: across real starts the summary's ratio misses the fight by fleet
mix (less since 319's `worth`), by fleet size (a few ships against a big wave do a little better than estimated)
and by the battle seed's formation and targeting. That error is the whole spread.

**Measured** (`hh-sim odds read`, starts from played careers, each scaled to a range of
ratios). 342's read (skilled careers' starts, 54k fights;
[results](../../experiments/results/342_counter_refit_for_swarm_headroom/README.md)): against
the mean of each fight's own shown odds over its bin (a bin spreads its ratios, so this is not
the summary's odds at the bin's mean ratio), all waves together are within 3 points in every
bin, each wave alone within 7 (wave 3 shown a little high near even); one `ratio_for_90`
serves all three (342's re-fit; 319's method:
[results](../../experiments/results/319_battle_overhaul/README.md)).

## Mixed fleets: counters and pairs (238)

Matt's ruling ([../rulings/battle-fleets.md](../rulings/battle-fleets.md), *Mixed fleets*): a mix beats
single types. The battle's rules: [../ui/battle.md](../ui/battle.md), *Counters* and
*Signature pairs*; both tables are placeholders in `configs/battle.json`.

**Counters.** Each ship type does `counters.table[ship][enemy]` times its damage to each swarm
type, and its attacks take the types it counters most first. The swarm's types fall in four
roles (Matt, 238): swarm (Drone), line (Lancer), heavy (the mothership) and fast (the
weaponless Scout and Surveyor). The leans (Matt, Dec 11; 337), loose, each type its own values:

| Leans toward | Ship types |
|---|---|
| swarm (and fast: Hornet) | Picket, Cutter, Hornet (small) |
| fast and heavy, a little swarm; weak on line | Ranger (small; 337, 342: the mix bar's exception) |
| heavy and line | Tender, Carrier, Dreadnought, Ark (capital), AEGIS (248) |

Every wave fields swarm, line and fast (a Scout or Surveyor in each since 236), wave 3 heavy
too, so a fleet of small ships or of capitals alone meets a role it is weak on. 238's bar: the
best mix beats all three waves on half the seeds for 10% fewer points than the best single
type (342's read at rank 5: [results](../../experiments/results/342_counter_refit_for_swarm_headroom/README.md)).

**Signature pairs** (`pairs`): a Carrier boosts the fire of small ships near it (its craft fight
beside them; × 2 since 337), a Ranger the Hornets near it, and a Tender mends big ships near it faster. Big
ships still screen the small (235).

## Ship costs (233; 239; 319; 337; 342)

A ship's `cost` (production points, `configs/battle.json`) tracks its strength in the arrival
battle (319): every type's cost over its estimated strength (`worth` included) is the same
but for the start's pair, Picket and Cutter, × 1.15 (Matt, 236 and 238: noticeably worse value;
a placeholder), and AEGIS (never drawn; its cost and worth 1 are placeholders, not fitted).
337 kept that constant: × 3 for the rescale, then each cost moved with its refit worth (again in 342). So a fleet's points
buy about the same strength whatever the draw, and the strength predicts the fight. The
worth fit, the costs it gave and the mixes read at equal strength:
[342's results](../../experiments/results/342_counter_refit_for_swarm_headroom/README.md) (earlier fits: `337_fewer_stronger_ships_and_counters/`, `319_battle_overhaul/`,
`239_fewer_stronger_ships/`, `238_mixed_fleets/`, `236_fleet_production/`).

**Production** (236) draws each ship from the open types, cheap ones more often and a
track's own as it advances ([production.md](production.md)); the warships cheat draws
from every type. It replaced `warships.mix` and the mock's `fleet.stages`.
