# Experiment costs and recipes

What a read costs on this machine and the recipe for each kind of read. Split from
[experiments.md](experiments.md) (specs, output, measures, reads against another
revision); the commands: [simulator.md](simulator.md).

This machine, upper bounds: the ladder (5 players × 3 seeds, 20 retirements) about 19 s on
6 threads; `balance` (4 careers) about 9 s, about as long in the test lanes' build
(`target/debug/hh-sim.exe`, the warning check's since 320: 320 timed both at 21-22 s, an
upper bound on a shared box with nothing beside it, the same output). The
engine natively (`hh-sim speed`, 305): ~60,000 ticks a second plain on the golden game,
~1,480 with a view a tick. One thread (305): `timelines --seed 4031 --timelines 3` ~14.5 s
(429, a browser check beside it: 11.6 s, and 10.3 s with `--lean`, the watch `ab` gives its arms), an
arrival of 1,000 ships ~0.19 s. A program career's time is ~90% plain ticks; a generalist's
shares: *An A/B question* below. Where the
time went before 394 and what is left to gain: [305](../experiments/results/305_sim_speed/README.md)
(262 and 137 before it). Every `experiment` and `ladder` run from the repo root also times the
engine for its table's speed lines (`lab::speed_line`: the golden game, 20,000 plain ticks, then
`scripts/wasm-speed.mjs` when the wasm is built; it names a check build, slower than the page), ~5 s of each: a one-game, 100-tick grid takes
~5.2 s (383).

**The page's own cost**: headless Edge's main thread busy under 10 ms a wall second at 1x,
about 60 (a new game) to 100 (`everything`) at 200x (305); a wake (every 100 ms) ~1.2-3 ms of wasm, the rest Preact's redraw.
`experiments/results/094_profiling_pass/page_profile.mjs` measures it against a `vite
preview` (`npx vite build --minify false` names the functions).

**Tuning a sim player:** one ladder with named knob variants, each a tier's spec
(`agents::{skilled, medium, casual}`, printed by `hh-sim generalist --tiers T --seeds 1`; a
bare tier name takes no knobs) plus the knob tried:
`--agents "a=<spec>,fill=4,b=<spec>,fill=8" --seeds 6` needs no rebuild (a bare `author` is
no tier). Hands-off loadouts the same way: `--agents "a=handsoff:loadout=out/x/a.txt,..."`
plays each file for the built-in `configs/sim/handsoff_loadout.txt` (no commas in a path).

**Act 1's late quests** (Friends in High Places, Deep Space Telescope) read a player on an axis (`trace --agents
skilled`, or a spec with `commit` 1 Nationalist, 2 Humanist, 3 Rationalist; the expert's
`strat=` names its stored strategies). After Friends in High Places: `axes --skills skilled --window DAYS`
plays each case on from rank 5 (or DAYS) and tables what it made and when the Telescope
finished (178). Act 1 is one run (288), ended by
the Telescope; `--follow --last-run N` still plays to run N's end, runs 2 on being Act 2's
([planner.md](planner.md), *The reference opening*). A funding wall: `trace --agents <spec> --at
T` at a tick late in the Act 1 run (`progress:`).
Between two ticks: `trace --at T` twice (`run produced:`); `--at` also prints research,
each axis's score, rank and boredom tool factor, and boredom by source.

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
seeds a side ~2.5 min on 3 workers). The generalist funds the projects that
pay ([generalist-projects.md](generalist-projects.md)).

**The hands-free benchmark** (294, 296, [handsfree.md](handsfree.md), its `--trace` in [handsfree-improving.md](handsfree-improving.md); 305): a program career
~2.2 s a timeline on one thread, ~9,000 ticks a second (the generalist's `--reference` ~4.5 s,
~4,000 over an 8-timeline career, 394); a career stops at its win; 6 seeds × 8 timelines that never win, on 3 threads, ~40 s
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
a commit that changes Rust, `content/` or `configs/` waits for its builds
([farming.md](farming.md), *Plan around the bundle build*): farm a batch of reads after one commit; a read
under a minute locally loses then.
**A tier's fleet** (433): `timelines --timelines 4 --player TIER --ideology AXIS --json --lean`,
the fleet that met each arrival in `falls[].end.fleet_strength` (its timeline `end.number`; `fleet.strength` is that morning's, for the split by maker, and can differ),
paired by `python scripts/farm_pair.py --mean 2-4 --keys strength BASE=F ARM=F ...`: 24 seeds farmed ~45-60 s,
48 seeds ~90 s (a commit's first farm job ~2 min more; 484's grown careers: 24 seeds 75-210 s).

**An adversary's cost to the player's fleet** (307): `hh-sim timelines --json` gives each
timeline's `fleet` (`player_made`: the fleet less Earth's own yards, [simulator-measuring.md](simulator-measuring.md)),
`runs_land` and `atlas` (`credits_earned` is gross: take off `market.command_costs`; `farm_pair.py`'s `net credits`, 585); an arm off is `--set module.key=value`, or a config copy (`--config F`). A
generalist career of 8 timelines takes ~1 min on one thread (48 `--player strong` careers
through `farm-seeds`, one browser worker beside the main box: 7-9 min, 371; the main box
alone, 6 slots: 9-10 min, 378; 385: 6.5 min with the laptop, 11 alone on a loaded box. A
content cost arm (a price ×M): `scale.py` in 385's folder on a commit reverted at once,
farmed with `--at <sha>`, its first farm waiting for the builds; 9-10 runs a timeline of
~2,300-3,400 ticks, the arrival ~day 36,500). Arms diverge chaotically: a toothless change
moves one timeline's player fleet ±12-22%, so 12 seeds × 6 timelines read the arm mean to SE
~2.7%. Wins confound later timelines: a won timeline resets, and the generalist's
next timelines make a smaller fleet, so an arm that helps the player wins more and reads lower
after; read the timelines up to each seed's first win beside all of them. 307's `arms.py` and
`bars.py`: `experiments/results/307_atlas_notice/`. The balance rule's read
([rulings/adversaries.md](rulings/adversaries.md)): arms adversary inert, ignored (pay 0),
partly and fully paid (the generalist's `appease` 0, 50, 100), on paired seeds; the metric is the player-made fleet up to each seed's
first win.

**Ships at a fall** (337): handsfree's fall line reads `fleet N ships ... own P` (P: the
player's Ships-group completions by wave 1's day; N less P the yards'), each wave `kept a/b`
(b: the ships that met it); `timelines --json` has each timeline's `fleet.ships` and
`own_ships`. `scripts/falls.py` reads either ([experiments.md](experiments.md), *Farm reads*).

**What a mix is worth, what a wave leaves, win rates by ratio, arms of `configs/battle.json`** (`hh-sim battle even` and `left`, `hh-sim
odds`, `--battle-config F`): [experiments-costs-battle.md](experiments-costs-battle.md).

**Achievement calibration** (321): `timelines --json` carries each entry's best per
timeline (`bests`) and the career's earned entries; 24 generalist seeds × 6 timelines farm
in ~4-5 min (a laptop worker joined). The hands-free entries (then fixed programs) read from `handsfree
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
**24 skilled seeds × 4 timelines** (519): ~2:40 on the main box alone, ~2:00 with the laptop's browser; casual ~1:00.
Falls and the paired first fall, both record shapes: `scripts/falls.py`; 326's `ana.py` the
ship mix and Telescope year, `hf.py` hands-free's Telescope rebuilds.

**A timeline's ship funding** (340): `timelines` and `handsfree` print it per timeline, no
debug build ([generalist-ships.md](generalist-ships.md)); `timelines --json` carries it as
`ship_funding` (credits by project, credits spent by source, days at the cap, the looks).
Where a single timeline's credits went: `trace --agents skilled --first-seed S --at T` at a
tick in that timeline, or `trace --economy --timeline T --max-ticks M` for its runs over time
(a run number restarts in each timeline, 345). 340's `summ.py` tables a `timelines --json` farm (falls, own ships, strength,
launches, ship credits) and pairs it against a base; its first fall is any ending but `fell`
(`super` and `victory` too), `scripts/falls.py`'s only `won`.

**A timeline's income by source:** the `ship funding` line of `hh-sim timelines --timelines 2`
(`earned X commands Y`; the rest is launches). Credits have not been a strong player's limit since 484.

**Which build reads configs when:** `configs/baseline.json` is read at run time (an edit
needs no rebuild); `content/`, `scenarios/`, `configs/battle.json` and four files of `configs/sim/`
are compiled in (rebuild first; which: README, *Build and test*).
**Run lengths per timeline** (361): `timelines --json` holds them at
`career.falls[].end.chronicle.runs[].days` (skip `start.act1` runs and each timeline's last,
cut short); `python scripts/tab.py runs F.jsonl` tables a farm's run by run (days, credits,
launches, forced retirements, the share of a timeline in runs; processors are not in the
record) and `tab.py left` its ship funding (credits left in unfinished ships, 378);
`tab.py careers` is the arms table ([experiments.md](experiments.md), *From a frozen state*), `tab.py ck DIR` the same over `timelines --from`
checkpoint files. No kept read holds a run's science income.
370: two timelines `--from` a late checkpoint ~15 s (release, one thread), 1,369 such jobs
~85 min at 6 threads on a busy box; a 48-career × 8-timeline `timelines` farm on the main box
alone (no browser joined) ~9-11 min.

**An A/B question** (394, `hh-sim ab`, [simulator.md](simulator.md)): arms diverge from the
first day the number is read, and pairing then removes almost none of the noise in timelines
won (the paired difference's spread is that of two unrelated careers), so `won` is bought
with seeds: 48 seeds read a difference in wins a career to SE ~0.12 whether the arms play 8
timelines or only timelines 3-4, where the strongest player's wins are (nearly none before 3
or after 5: a third of the days for the same answer). The strong Humanist and Rationalist won no timeline in 8 on 48 seeds (394), so on
those axes read `waves` or `credits`. A measure near the changed number
(`credits` in the timeline it first matters) settles on 24 seeds. Where a strong career's time goes
(since 394's fixes and the generalist's one view a look): 55% real days, 24% the
player's views (7% the day played on a copy), 9% its decisions, 11% `timelines`' own per-day
reads (400's profile of a 3-timeline career); 96 seeds forked at timeline 3 for 2
timelines, two arms, ~10 min on 6 threads.
Times and the profile:
[394](../experiments/results/394_ab_eval_profiling_and_speed/README.md).

**An audit of every rule against what the game shows** (488): five readers by area, then five
checkers, cost about $29 of helpers in 7 minutes; over half of what they read, another of them had
read too. The checkers refuted none of 63 findings, corrected details in 23 and added 10 new ones,
one of them major. Likely cheaper (not tried): open the built game first and give each reader its
panels' text, use three readers, and check only the major findings.

**Two builds play apart:** diff their `hh-sim timelines --json` chronicles run by run
first; it finds the fork in one step (248).

**Wasm has no clock:** `hh-sim` code the wasm build may run keeps `Instant` behind
`cfg(not(target_arch = "wasm32"))` (183).
