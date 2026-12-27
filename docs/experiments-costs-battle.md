# Experiment costs and recipes: battle reads

What a battle or ship-cost read costs on this machine and its recipe. Split from
[experiments-costs.md](experiments-costs.md) (every other read's cost and recipe); the
battle rules: [rules/arrival.md](rules/arrival.md).

**Ship cost reads:** `scripts/shipcal/` (`calib.py` singles, mixes and the fit; `trial.py`
a trial battle config; `pipeline.py` both end to end, these with `calib.py --fit` the method held until 319, on the cost scale before 337: `cycle.py` is the current one; `waves.py` the per-wave table; the
battle fit's below; `bars.py` timeline 1's wave-1 wins, the first wave-1 win and the first
fall from a farm's `timelines --json` records; `--out` for each item's rows, default `out/shipcal/`), on
`hh-sim battle arrival`, 6 threads; a played check: `hh-sim timelines --timelines 3`. Singles about 1 min, a few mixes about 1 min, with leave-one-out
about 3. The mixes grid steps about 23% a budget: confirm a smaller difference on a finer
grid around its B50 (`--budgets 200,600,14`; 236's 16% "gain" was 1% there).

**Battle odds** (278): `hh-sim odds collect` keeps every arrival wave's start from skilled
careers (`--knobs ships=4`: ship focus from timeline 4; 12 seeds × 4 timelines ~2 min on 6
threads); `odds read --starts F` replays each at target ratios (`--waves all`; 33k fights
~25 s on 6 threads); the scripts in 278's results table them, 281's `at_ratio.py` the narrow
bins at `ratio_for_90`. The reader drops a battle-start field this revision lacks (a pre-281
file's `fortune`) and names it on stderr; any other changed field still refuses to load.
319: `odds collect` is a seeded career batch (farm it); instead farm `timelines --json` and turn
its fights into starts (`scripts/shipcal/to_starts.py`); 207 starts × 10 ratios × 8 battles (16.6k
fights) ~50 s on 3 threads; 25k random-mix fights for a worth fit ~22 s on 3 threads. A
`hh-sim timelines --json` farm of 24 generalist seeds × 8 timelines ~4-6 min. `calib.py mixes
--budgets LO,HI,STEPS` takes thousands (`80,300,16`); a mix of every type has no B below the
sum of one of each. The threat re-fit (319, 337): `odds read --starts F --targets
0.7,…,1.5 --battles 8 --waves own`, then `scripts/shipcal/fit_played.py` (each wave's threat
× c, and `ratio_for_90`) and `odds_table.py ROWS R90` (shown odds against won); 417 starts × 8
× 8 (27k fights) ~1 min on 3 threads. A worth fit plus calib singles and mixes for one counter
table: `scripts/shipcal/cycle.py` (342's: a table by name from 342's `tables.json` or a file,
`fit.py`'s worths, `refit.py`'s costs, 238's bar at each `--scales` value, BASE's own by default, on
battle seeds 5027-5042; timed at two) ~1.5 min on 6 threads, ~3 on 3 with the box busy (337's, with its `counters.py`
lean, ~6-8 min on 3); `bar238.py` the bar alone on configs as they stand (~40 s a config on
3); `battlecfg.py` rescales a config or sets a field by path. The worth fit reads a
random-mix start set (`mixes.py N SEED`): keep one seed across the tables compared, and check a
winner's worths on a second set (`cycle.py` pins 342's, `2800 342`, unless `--starts`). A worth
fit is systematic: it repeats on independent start sets (342: Ranger's on two), so a worth that
moved between items moved with the rules, not the starts. Threat starts need no farm:
`to_starts.py` on a kept skilled `timelines --json` read (342: 340's 48 careers, 843 starts × 8
× 8, ~1-2 min on 3). The bar moves 2-3 points between near-equal tables on 16 seeds: read a
winner again on fresh battle seeds.

**Arms of `configs/battle.json`** (337): any hh-sim read takes `--battle-config F`, farm
reads too; no rebuild or off-branch commit. Threats and `strength_scale` move no fall (342:
a threats-only arm replayed main's falls exactly); costs do (the draw weights 1 / cost: 342's
refit costs alone moved hands-free's first fall +1.3 timelines at a fixed `swarm_scale`).
