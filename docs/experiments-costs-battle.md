# Experiment costs and recipes: battle reads

What a battle read costs on this machine and its recipe. Split from
[experiments-costs.md](experiments-costs.md) (every other read's cost and recipe); the
battle rules: [rules/arrival.md](rules/arrival.md).

**What a mix is worth** (542): `hh-sim battle even --fleets F.json [--wave W] [--against
drone=60]` finds, by halving, the size at which each fleet wins half its fights, and prints its
strength before the mix against the wave's (its *worth*); 15 fleets a wave in ~3 s on 6
threads. The first win and the first wave 1 won, from a farm's `timelines --json` records:
`python scripts/farm_pair.py win NAME=FILE ...`.

**Battle odds** (278): `hh-sim odds collect` keeps every arrival wave's start from skilled
careers (`--knobs K=V`; 12 seeds × 4 timelines ~2 min on 6
threads); `odds read --starts F` replays each at target ratios (`--waves all`; 33k fights
~25 s on 6 threads); the scripts in 278's results table them, 281's `at_ratio.py` the narrow
bins at `ratio_for_90`. The reader drops a battle-start field this revision lacks (a pre-281
file's `fortune`) and names it on stderr; any other changed field still refuses to load.
319: `odds collect` is a seeded career batch (farm it); instead farm `timelines --json` and turn
its fights into starts (`scripts/shipcal/to_starts.py`); 207 starts × 10 ratios × 8 battles (16.6k
fights) ~50 s on 3 threads. A
`hh-sim timelines --json` farm of 24 generalist seeds × 8 timelines ~4-6 min. The threat re-fit (319, 337): `odds read --starts F --targets
0.7,…,1.5 --battles 8 --waves own`, then `scripts/shipcal/fit_played.py` (each wave's threat
× c, and `ratio_for_90`) and `odds_table.py ROWS R90` (shown odds against won); 417 starts × 8
× 8 (27k fights) ~1 min on 3 threads. Threat starts need no farm:
`to_starts.py` on a kept skilled `timelines --json` read (342: 340's 48 careers, 843 starts × 8
× 8, ~1-2 min on 3).

**Arms of `configs/battle.json`** (337): any hh-sim read takes `--battle-config F`, farm
reads too; no rebuild or off-branch commit. A `waves.swarm_scale` arm refits `strength_scale` (old scale × old strength ÷ new):
`python scripts/battle_arms.py experiments/results/<item>/farm SCALE ...` writes one file a scale. 24 seeds × 6 timelines take ~3-4 min a player on
this box; a step of 0.2 in the scale can move a median first win by a timeline, so 24 careers don't settle it (551). Threats and `strength_scale` move no fall (342:
a threats-only arm replayed main's falls exactly); costs do.
