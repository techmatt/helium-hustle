# Experiment costs and recipes

What a read costs on this machine and the recipe for each kind of read. Split from
[experiments.md](experiments.md) (specs, output, measures, reads against another
revision); the commands: [simulator.md](simulator.md).

This machine, upper bounds: the ladder (5 players × 3 seeds, 20 retirements) about 19 s on
6 threads; `balance` (4 careers) about 9 s, about as long in the test lanes' build
(`target/debug/hh-sim.exe`, the warning check's since 320: 320 timed both at 21-22 s, an
upper bound on a shared box with nothing beside it, the same output). The
engine natively (`hh-sim speed`, 305): ~60,000 ticks a second plain on the golden game,
~1,480 with a view a tick. One thread (305): `timelines --seed 4031 --timelines 3` ~14.5 s, an
arrival of 1,000 ships ~0.19 s. A program career's time is ~90% plain ticks; a generalist's
about 40% ticks, 50% its views (a fifth of that the day played on a copy, `peek`). Where the
time goes and what is left to gain: [305](../experiments/results/305_sim_speed/README.md)
(262 and 137 before it).

**The page's own cost**: headless Edge's main thread busy under 10 ms a wall second at 1x,
about 60 (a new game) to 100 (`everything`) at 200x (305); a wake (every 100 ms) ~1.2-3 ms of wasm, the rest Preact's redraw.
`experiments/results/094_profiling_pass/page_profile.mjs` measures it against a `vite
preview` (`npx vite build --minify false` names the functions).

**Tuning a sim player:** one ladder with named knob variants, each a tier's spec
(`agents::{skilled, medium, casual}`, as in `experiments/ladder.json`) plus the knob tried:
`--agents "a=<spec>,fill=4,b=<spec>,fill=8" --seeds 6` needs no rebuild (a bare `author` is
no tier). Hands-off loadouts the same way: `--agents "a=handsoff:loadout=out/x/a.txt,..."`
plays each file for the built-in `configs/sim/handsoff_loadout.txt` (no commas in a path).

**Act 1's late quests** (1.6, 1.7, the Telescope) read a player on an axis (`trace --agents
skilled`, or a spec with `commit` 1 Nationalist, 2 Humanist, 3 Rationalist; the expert's
`strat=` names its stored strategies). After 1.6: `axes --skills skilled --window DAYS`
plays each case on from rank 5 (or DAYS) and tables what it made and when the Telescope
finished (178). The three-run arc's bars (180) are gone with the arc: Act 1 is one run (288), ended by
the Telescope; `--follow --last-run N` still plays to run N's end, runs 2 on being Act 2's
([planner.md](planner.md), *The reference opening*). A funding wall: `trace --agents <spec> --at
T` at a tick late in the Act 1 run (`progress:`).
Between two ticks: `trace --at T` twice (`run produced:`); `--at` also prints research,
each axis's score, rank and modifier, and boredom by source.

**Tuning a committed player (`hh-sim axes`):** a career of a few runs is about a second or
less (release, one thread; no rollouts; what a search of the expert's strategies costs:
[strategies.md](strategies.md)). **Act 2:** `hh-sim timelines --timelines 2` (the skilled
player through a fall into timeline 2; with Earth Tech's rows
reached at each arrival, 237; `--earth-tech P,N[,T+T]` sends P% and keeps N Proving Grounds, 246, ticks T, 255; P a `funnel_step` multiple, 248; players pick branches, 258; its cost: above);
the arrival-wave bar: 255's `read.sh`, `tally.py`; each Cortex talent alone on a played
Act 2 state (its rule, its days, a retirement): `hh-sim cortex-read` (266, ~4 s); the investor alone: 258's (~10 min, 6 seeds). A run-1 question needs only run 1:
`--skills skilled --runs 1`; `--axes a,b` narrows further. Change one
thing a read (131: three reads untangled three changes made together). A paired before/after uses the same
`--first-seed`; the seed-to-seed spread of run-1 project completion is wide, so a 3-seed difference of one or two cases is noise.

**An axis's fleet** (283): `hh-sim timelines --timelines 2 --player medium --ideology AXIS`
prints each timeline's "fleet N ships at the arrival, strength X" and Earth Tech rows, ~23 s a
career (release, one thread); 283's `fleet_read.py` pairs Nationalist and Humanist per seed (8
seeds a side ~2.5 min on 3 workers). No sim player funds the rank-5 ideology projects.

**The hands-free benchmark** (294, 296, [handsfree.md](handsfree.md), its `--trace` in [handsfree-improving.md](handsfree-improving.md); 305): a program career
~2.2 s a timeline on one thread, ~9,000 ticks a second (the generalist's `--reference` ~4.7 s,
~4,150); a career stops at its win; 6 seeds × 8 timelines that never win, on 3 threads, ~40 s
(`--reference` ~76 s). In wasm (node) a career takes ~1.25× native. `--stop-losing MEAN`
cuts a clearly losing batch short. Drop-one and combination scripts (`dropone.py`, `combo.py`,
`abl.sh`, `summ.py`): `experiments/results/296_hands_free_programs_2/`. Read the fleet
(steadier than the ratio, but often bimodal by seed: read six seeds for a drop-one);
8 timelines × 3 seeds
tells apart only effects of about 0.05 in the mean wave-1 ratio, since intel and the ships
drawn move a timeline's ratio by ±0.3.

**Farmed** (308, [farming.md](farming.md); revision 112, the laptop's tab with 8 cores beside the
main box's 6 slots): 12 seeds × 8 timelines in 25 s (shipped set) and 70 s (`--reference`),
against 89 s and 211 s locally on 3 threads. A career on the laptop's wasm ~15 s (set) and
~57 s (reference), native with the 6 slots busy ~23 s and ~66 s; `timelines --timelines 2`
~14 s and ~10 s (12 seeds ~18 s farmed, 37 s locally three at a time). The first farm of
each commit (a doc-only one too) waits for the bundle's build, ~100 s cold, ~36 s warm, up to
90 s: farm a batch of reads after one commit; a read under a minute locally loses then.

**An adversary's cost to the player's fleet** (307): `hh-sim timelines --json` gives each
timeline's `fleet` (`player_made`: the fleet less Earth's own yards, [simulator-measuring.md](simulator-measuring.md)),
`runs_land` and `atlas`; an arm off is a config copy (`--config F`; `timelines` takes no `--set`). A
generalist career of 8 timelines takes ~1 min on one thread (48 `--player strong` careers
through `farm-seeds`, one browser worker beside the main box: 7-9 min, 371; 9-10 runs a timeline of
~2,300-3,400 ticks, the arrival ~day 36,500). Arms diverge chaotically: a toothless change
moves one timeline's player fleet ±12-22%, so 12 seeds × 6 timelines read the arm mean to SE
~2.7%. Wins confound later timelines: a won timeline resets, and the generalist's
next timelines make a smaller fleet, so an arm that helps the player wins more and reads lower
after; read the timelines up to each seed's first win beside all of them. 307's `arms.py` and
`bars.py`: `experiments/results/307_atlas_notice/`. The balance rule's read
([rulings/adversaries.md](rulings/adversaries.md)): arms adversary inert, ignored (pay 0),
partly and fully paid, on paired seeds; the metric is the player-made fleet up to each seed's
first win.

**Ships at a fall** (337): handsfree's fall line reads `fleet N ships ... own P` (P: the
player's Ships-group completions by wave 1's day; N less P the yards'), each wave `kept a/b`
(b: the ships that met it); `timelines --json` has each timeline's `fleet.ships` and
`own_ships`. `scripts/falls.py` reads either ([experiments.md](experiments.md), *Farm reads*).

**Ship cost reads:** `scripts/shipcal/` (`calib.py` singles, mixes and the fit; `trial.py`
a trial battle config; `pipeline.py` both end to end; `waves.py` the per-wave table; the
battle fit's below; `bars.py` timeline 1's wave-1 wins, the first wave-1 win and the first
fall from `timelines --json`; `--out` for each item's rows, default `out/shipcal/`), on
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
`fit.py`'s worths, `refit.py`'s costs, 238's bar at two `swarm_scale` values on battle seeds
5027-5042) ~1.5 min on 6 threads, ~3 on 3 with the box busy (337's, with its `counters.py`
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

**Achievement calibration** (321): `timelines --json` carries each entry's best per
timeline (`bests`) and the career's earned entries; 24 generalist seeds × 6 timelines farm
in ~4-5 min (a laptop worker joined). The fixed program entries read from `handsfree
--timelines 3 --trace` (8 seeds ~4 min: per-run credits, Earth Tech, run days); the
hands-off spec and the expert keep no run fixed in Act 2. Scripts:
`experiments/results/321_achievements_overhaul/`.

**Every player's Act 2** (326): 24 seeds × 8 timelines, a laptop worker joined: skilled
~2.5-3.5 min, medium ~2.5, casual and hands-free ~0.5-1, the expert and hands-off ~2 (12
seeds). A player's ship mix and Telescope year are each fall's chronicle `project` entries
(`ship_*`, `deep_space_telescope`); `handsfree` writes text lines whose `score` is the
first fall's timeline (`cap` = never). Native `timelines --seed S --json` prints one pretty
career, not a farm line. A casual career's stall shows at once in `hh-sim trace --agents
SPEC --seeds S --economy --every 100` (from the repo root: it reads `experiments/`).
Falls and the paired first fall, both record shapes: `scripts/falls.py`; 326's `ana.py` the
ship mix and Telescope year, `hf.py` hands-free's Telescope rebuilds.

**A timeline's ship funding** (340): `timelines` and `handsfree` print it per timeline, no
debug build ([generalist-ships.md](generalist-ships.md)); `timelines --json` carries it as
`ship_funding` (credits by project, credits spent by source, days at the cap, the looks).
Where a single timeline's credits went: `trace --agents skilled --first-seed S --at T` at a
tick in that timeline, or `trace --economy --timeline T --max-ticks M` for its runs over time
(345: a run number restarts in each timeline and a plain trace stops at its retirements, so
340's `--economy --run N` printed nothing). 340's `summ.py` tables a `timelines --json` farm (falls, own ships, strength,
launches, ship credits) and pairs it against a base; its first fall is any ending but `fell`
(`super` and `victory` too), `scripts/falls.py`'s only `won`.

**Which build reads configs when:** `configs/baseline.json` is read at run time (an edit
needs no rebuild); `content/` and `configs/battle.json` are compiled in (rebuild first).
**Run lengths per timeline** (361): `timelines --json` holds them at
`career.falls[].end.chronicle.runs[].days` (skip `start.act1` runs and each timeline's last,
cut short); 361's `runs.py` tables them. No kept read holds a run's science income.
370: two timelines `--from` a late checkpoint ~15 s (release, one thread), 1,369 such jobs
~85 min at 6 threads on a busy box; a 48-career × 8-timeline `timelines` farm on the main box
alone (no browser joined) ~9-11 min.

**Two builds play apart:** diff their `hh-sim timelines --json` chronicles run by run
first; it finds the fork in one step (248).

**Wasm has no clock:** `hh-sim` code the wasm build may run keeps `Instant` behind
`cfg(not(target_arch = "wasm32"))` (183).
