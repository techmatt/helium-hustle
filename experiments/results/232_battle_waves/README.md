# 232: the arrival's battle in three waves

Rules revision 70 → 71. The rules: [docs/rules/arrival.md](../../../docs/rules/arrival.md);
Matt's rulings: [docs/rulings/act2.md](../../../docs/rulings/act2.md), *Battle at the arrival*.

## What was built

- Module `arrival` (variant `waves`): on 2200's first day the swarm arrives (career flag
  `swarm_arrived`) and wave 1 is fought that day; each wave is one tick battle of that wave
  (`BattleStart.wave`) against the fleet as it stands (each ship's hull, `BattleStart.hull`),
  intel's strength on the swarm's hull and fire, and intel's extra units (`BattleStart.extra`).
  Survivors keep their hull; every day each ship mends `1 / repair_days` of its full hull; the
  next wave comes `wave_gap_repairs × repair_days` days later (0.5 × 730 = 365). The fleet
  wiped out (or a wave unfinished at `max_ticks`): the fall. Wave 3 (the mothership) beaten:
  the timeline ends `won` (message 7409), `battle_won` holds, the next timeline is in Act 3.
- Patterns per wave (`configs/battle.json`): `point` (1 entry), `spread` (12), `vectors` (3),
  evenly round the edge from a seeded turn, each nudged by up to a quarter of the spacing.
- Ship types open on Earth Tech `ship` rows (six `*_yards` rows); production picks the open
  type furthest below its `warships.mix` share. Warships carry a hull.
- No retirement from the arrival; a forced one has no gap. P1: the gap grows Earth Tech.
- Debug timeline cheats `warships {count}` and `to_arrival` (Options → Cheats).

## The read (fresh seeds 3799-3806)

`HH_ARRIVAL_READ=1 SEEDS=3799,...,3806 TYPES=all|noheal|start cargo test -p hh-core --release
arrival_read -- --ignored --nocapture` (~30 s per TYPES, release). Cheat fleets of `n` ships
dealt in `warships.mix` order from the arrival's eve, then the calendar played on (repair,
production: none, as the cheat game has no concern); and timeline 1's own fleet from its
calendar alone (no runs played; production from its scouts and concern). Raw:
[read_fresh.txt](read_fresh.txt); table by [summarize_read.py](summarize_read.py).

| Fleet | Types | Outcomes (8 seeds) | Ships left after wave 3 (wins) |
|---|---|---|---|
| 10 | all | fell in wave 1: 8 | - |
| 20 | all | fell in wave 1: 6, wave 2: 2 | - |
| 40 | all | fell in wave 3: 8 | - |
| 80 | all | won 8 | 6-15 |
| 120 | all | won 8 | 60-73 |
| 160 | all | won 8 | 125-131 |
| 20 | no healers | fell in wave 2: 8 | - |
| 40 | no healers | fell in wave 3: 8 | - |
| 80 | no healers | won 8 | 16-19 |
| 120 | no healers | won 8 | 67-71 |
| 160 | no healers | won 8 | 117-123 |
| 40 | Picket, Cutter | fell in wave 2: 8 | - |
| 80 | Picket, Cutter | fell in wave 3: 8 | - |
| 120 | Picket, Cutter | won 8 | 31-58 |
| 160 | Picket, Cutter | won 8 | 126-140 |
| timeline 1's own (31 ships, intel rank 2-6) | its build | fell in wave 1: 6, wave 2: 2 | - |

- **Timeline 1 falls at the arrival**: its 31 ships fall in wave 1 at intel rank 4 to 6
  (strength 1.46-1.77, 8-12 extra Lancers) and get past wave 1 only at rank 2 (seeds 3800,
  3801), to fall in wave 2. Earth Tech's ship rows are all reached by then: its fleet is
  every type.
- **Healing is not needed** (the brief: no ship type mandatory): without Tender and Ark, 80
  ships win with more left (16-19) than the full mix (6-15); at 160 slightly fewer. The two
  start types alone need about 120. So no basic-ship healing was added.
- **Repair shows**: after wave 1 a 160 fleet has 8-14 ships hurt, none or one past half;
  after wave 2, 20-28 hurt, 1-6 past half, which wave 3 meets still hurt
  (`hurt-at-start`). Ships at half or better are whole by the next wave.
- **The debug timeline** (`tests/arrival.rs`): 4 cheat ships fall in wave 1; 160 beat waves 1
  and 2, mend partway between (some whole, some not) and win wave 3, ending the timeline
  `won`.

## Limits

- Every number is a placeholder; costs and pairings are later items. No sim player builds
  a fleet near 80 ships, so no honest game wins yet; the autopilot's 2.11 "wall" stays.
- Scouts and the arrival share the rows and the same hull and fire numbers (`coarse_hit`),
  but scouts never fire, so no calendar fight hurts a warship; the Space screen draws hurt
  ships' hull bars, and each arrival wave replays in the battle view.
