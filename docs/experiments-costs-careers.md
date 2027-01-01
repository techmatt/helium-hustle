# Experiment costs and recipes: career reads

What a read of `timelines` or `handsfree` careers costs on this machine and its recipe. Split from
[experiments-costs.md](experiments-costs.md) (618; every other read's cost and recipe).

**A tier's fleet** (433): `timelines --timelines 4 --player TIER --ideology AXIS --json --lean`,
the fleet that met each arrival in `falls[].end.fleet_strength` (its timeline `end.number`; `fleet.strength` is that morning's, for the split by maker, and can differ),
paired by `python scripts/farm_pair.py --mean 2-4 --keys strength BASE=F ARM=F ...`: 24 seeds farmed ~45-60 s,
48 seeds ~90 s (a commit's first farm job ~2 min more; 484's grown careers: 24 seeds 75-210 s; 657's on the main box alone: 24 seeds × 3 timelines
75 s casual, 130 s medium and skilled, 48 × 4 210 s and 350 s; 659's with the laptop: 48 × 4 190-260 s, casual 100 s; on the main box alone, for a
`--content-set` arm, 320-420 s). A timeline's fleet moves by about 10 with where the arrival cuts its last run, so a difference under that wants more than one calendar
(`--set timeline.arrival_year=N`) or both fresh sets (659).

**An adversary's cost to the player's fleet** (307): `hh-sim timelines --json` gives each
timeline's `fleet` (its strength in three parts, [simulator-measuring.md](simulator-measuring.md)),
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
paid by estimate and always (the generalist's `appease` 0, 1, 2), on paired seeds; the metric is the player's part of the fleet up to each seed's
first win.

**Ships at a fall** (337): handsfree's fall line reads `fleet N ships ... own P` (P: the
player's Ships-group completions by wave 1's day; N less P the yards'), each wave `kept a/b`
(b: the ships that met it); `timelines --json` has each timeline's `fleet.ships` and
`own_ships`. `scripts/falls.py` reads either ([experiments.md](experiments.md), *Farm reads*).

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
(a run number restarts in each timeline, 345).

**A timeline's income by source:** the `ship funding` line of `hh-sim timelines --timelines 2`
(`earned X commands Y`; the rest is launches). Credits have not been a strong player's limit since 484.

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
