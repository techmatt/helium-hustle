# Experiments

Grid reads with `hh-sim` (`ladder`, `experiment`, `compare`, `balance`, `trace`): the spec,
the output, what each measure means, what a read costs, and recipes for reads against another
revision. The commands themselves: [simulator.md](simulator.md); the seed ledger: [seeds.md](seeds.md); the
players: [agents.md](agents.md); the targets: [principles.md](principles.md).

**Kept outputs.** An item's `out/keep/<name>/` leaves the worktree when it ends: conductor
moves it to `C:\Code\helium-hustle-control\.conductor\kept\helium-hustle\<name>\`, and no
worktree or the main checkout has it afterwards. A write-up citing `out/keep/<name>/` means
that folder; a script a later item must rerun belongs under `experiments/results/`, committed.

## Grids and specs

Grid options (`ladder`, `experiment`, `compare`, `balance`, `trace`) override the spec:
`--agents a,b` (players; knobs stay with their agent: `author:a=1,b=2,greedy` is two;
`slow=generalist:min_gap=200` names one), `--humans a,b` (human models for the real-time
table), `--seeds N`, `--first-seed S`, `--retirements N`, `--max-ticks N`, `--config F`,
`--set module.key=value` (repeatable; added to every variant), `--threads T` (default 6),
`--human-models F`, `--milestones F`; `--out DIR` for `ladder`, `experiment` (default
`out/experiments/<name>/`) and `compare`. `compare`, `balance` and `trace` default to
`experiments/balance.json`'s grid; `compare` drops the spec's variants (side A is the plain
config, side B `--config-b` and the `--set`s). `trace` plays the first cell's first seed.

**A spec** (`experiments/*.json`): `name`, `note`, `configs`, `variants` (optional, `[{"name",
"set": ["module.key=value", "module.variant=name"]}]`), `agents` (players, `[name=]agent[:knobs]`,
names unique), `humans` (optional, human models), `seeds`, `first_seed`, `retirements`,
`max_ticks`, `scenario` (optional, an embedded scenario laid over each new game), `objectives`
(optional, a Godot optimizer scenario file such as `reference/scenarios/run1_fresh.json`: its
objectives scored on run 1, as `objectives` scores them, in a *Run-1 objectives* table). The
grid is configs × variants × players, each cell `seeds` games; results are in game order
whatever the thread count.

**Paths** (a spec, `configs/`, `configs/sim/`, `reference/scenarios/`) resolve from the
working directory, not the binary: run any `hh-sim`, a copied one included, from the root of
the tree whose files it should read.

**Output.** The tables on stdout and in `report.md`; `results.json` (`hh-experiment/1`: the
spec, revision, content hash and each cell's summary); `games.jsonl` (a line a game: every
measure, each run's ticks, decisions and projects completed (`runs[].projects`, every scope),
every building bought, the career's best ranks, the career's `timeline` and `forever` projects
(`projects`), quests,
sub-objectives and achievements at the end, its cell, the fingerprint and `replay_ok`),
appended as each game finishes and rewritten in game order at the end: `summarize` reads it,
a read still running included. Every command exits 1 if a game's record doesn't
replay to its state.
`compare` prints the paired table (B minus A on the same seeds, mean difference and its
standard error, per player; run 1's minutes under the spec's first human model) and both
sides' tables; `--out` writes `compare.md`.

**`trace`** prints the agent's actions and notes (`#`), then the **career log**, one line an
entry: `<tick>  run <n> day <d>  <kind> <id>`, `kind` one of `quest`, `achievement`,
`project`, `research`, `unlock`, `retired`, `forced_retirement`, `timeline`, `victory`,
`swarm_repelled`, `timeline_end`, `earth_tech`, `scouts`, `battle` (`GameState::note` calls). `--at T`
prints the state at tick T instead: resources, buildings with their next price, each
non-empty program (`program <n> procs <p>:`, then its lines one to a row, numbered as the
editor shows them, `>` marking a body line), markets, the agent's last note and the career's
goals.

## Measures

| Column | Meaning |
|---|---|
| Ret | Retirements reached (mean). |
| Run 1 ticks, Run ticks | Run 1's length (median), every finished run's (mean). |
| Run 1 dec, Dec/run, Ticks/dec | Decisions (looks that acted) in run 1 (median) and a finished run (mean); career ticks a decision. |
| Forced | Share of runs ended by boredom (the rest retired by choice). |
| Cmd boredom | Boredom's share from commands net of Dream, of all boredom gained (the rest is daily growth). |
| Idle | Share of ticks with nothing to buy: no building and no research affordable. |
| Piles at cap | Resources at their cap, as a share of ticks (top three, 5% or more). |
| Overflow lost | Production lost to caps, as a share of production (top three, 5% or more). |
| Ticks/s | Simulated ticks per wall second, agent and measurement included. |
| Milestones | Per milestone, medians: career ticks (`t`), retirements before it (`r`; it fell in run r+1) and that run's day (`d`); `k/n` when only k of n seeds reached it. |
| Run credits, Peak cr/day, Ships/run | Credits earned and shipments a finished run (means); each career's best credit rate over the milestones' longest `credit_rate` window, 100 days (median over seeds). |
| Real time | With `humans`: per player and model, run 1's real minutes (median), a finished run's (mean), minutes a decision, and each milestone's minutes from the career's start (median). |
| Hands-off | With a `handsoff` player and an `author` one: how far the best known loadout (`configs/sim/handsoff_loadout.txt`, loaded at each reset once `if` opens) carries a run. From a new game `if` never opens (its first player does not fund Conditional Logic): its read is `experiments/handsoff.json`, the golden start with `if` open (203). Credits a finished run from run 2 on (mean) and milestones first met from run 2 on (summed over seeds), each against the author's on the same seeds and as a share of it (runs until `if` opens, and that one, are the expert's at medium's looks: from a new game every run, so since 221 the ladder's table reads the expert against the generalist medium; from `handsoff.json` run 1, where `author` is that expert too). Its runs end by the loadout's own `retire` (`days since a purchase`, researched each run), its backstop hand retirement (`stale_days` with nothing bought) or the boredom cap. |
| Run-1 objectives | With a spec's `objectives`: each objective's median run-1 day against its Godot window (`in`, `early`, `late`). |
| Never built, never used | Buildings never owned and commands never run in any seed's career. |

After `ladder`'s and `experiment`'s tables, the engine's speed natively and in wasm.

**Where each read starts:** `ladder`, `balance` and a spec without `scenario` a new game;
hands-off's read (`experiments/handsoff.json`) `golden_start`; `axes` skilled a new game,
medium the medium start (Blueprint Archive, Lunar Cartography, Foundation Grant done;
`--fresh`: a new game); `strategy read ID` and `checkpoints vs ID` the checkpoint
(`strategy read new`: a new game).

**A search's find is committed beside its read** (206's audit, 207): its `--file` entry,
not only the read text, so a later item can replay it (`strategy read new --file F --key K`):
`python experiments/results/207_telescope_10k_warm_start/keep_found.py SRC KEY DEST`.

## Costs

This machine, idle (137's figures, upper bounds): the ladder (5 players × 3 seeds, careers of
20 retirements) about 19 s on 6 threads; `balance` (4 careers) about 9 s (mimalloc);
`playlog --today` on a 158-action log 0.3 s. The engine natively: ~79,000 ticks a second bare, ~3,200 with a view a tick (the ladder's
footer). Other careers play 4,000-20,000 ticks a second, slower the more often their player
looks (random often, medium and casual at most every `min_gap`): a view
(~190-280 µs over the golden game's ticks 100-1500, more for a committed player) costs ten state copies, so a search that plays an agent is view-bound.
Where a skilled career's time goes, and what is left to gain:
[137](../experiments/results/137_profiling_sim_speed/README.md).

**The page's own cost**: headless Edge's main thread while the game runs, busy
milliseconds a wall second, early (a new game) and late (`everything`): under 10 at 1x,
about 35-70 at 200x. A wake (every 100 ms) costs ~1.2-3 ms of engine calls (wasm), and
the rest is Preact's redraw. `experiments/results/094_profiling_pass/page_profile.mjs`
measures it against a `vite preview` (an unminified build, `npx vite build --minify false`,
names the functions); `wake_wasm.mjs` there splits a wake's wasm calls.

**Tuning a sim player:** one ladder with named knob variants, each a tier's spec
(`agents::{skilled, medium, casual}`, as in `experiments/ladder.json`) plus the knob tried:
`--agents "a=<spec>,fill=4,b=<spec>,fill=8" --seeds 6` needs no rebuild (a bare `author` is
no tier). Hands-off loadouts the same way: `--agents "a=handsoff:loadout=out/x/a.txt,..."`
plays each file for the built-in `configs/sim/handsoff_loadout.txt` (no commas in a path).

**Past run 1** (1.5, 1.6, the Telescope) read a player on an axis (`trace --agents
skilled`, or a spec with `commit` 1 Nationalist, 2 Humanist, 3 Rationalist; the expert's
`strat=` names its stored strategies). After 1.5: `axes --skills skilled --window DAYS`
plays each case on from rank 5 to its retirement (or DAYS) and tables what it made and when
the Telescope finished (178); the three-run arc (180): `--window 100000 --follow --last-run
3` tables what the Telescope was paid by run 3's end (run 3's net: that less *After rank
5*). A funding wall: `trace --agents <spec> --at T` at run 3's last tick (`progress:`).
Between two ticks: `trace --at T` twice (`run produced:`); `--at` also prints research,
each axis's score, rank and modifier, and boredom by source.

**Tuning a committed player (`hh-sim axes`):** a three-run career is about a second or
less (release, one thread; no rollouts; what a search of the expert's strategies costs:
[strategies.md](strategies.md)). **Act 2:** `hh-sim timelines --timelines 2` (the skilled
player through a fall into timeline 2, the read an Act 2 item needs; with Earth Tech's rows
reached at each arrival, 237; `--earth-tech P,N[,T+T]` sends P% and keeps N Proving Grounds, 246, ticks T, picks branches, 255; P a `funnel_step` multiple, 248) ~7 s;
the arrival-wave bar's read: 255's `read.sh`, `tally.py` (`experiments/results/`). A run-1 question needs only run 1:
`--skills skilled --runs 1`; `--axes a,b` narrows further. Change one
thing a read: 131 tested bank, cap-rate funding and gating together and three reads went to
untangling them (one variant deadlocked every career). A paired before/after uses the same
`--first-seed`; the seed-to-seed spread of run-1 project completion is wide, so a 3-seed difference of one or two cases is noise.

**Ship cost reads:** `scripts/shipcal/` (`calib.py` singles, mixes and the fit; `trial.py`
a trial battle config; `pipeline.py` both end to end; `waves.py` the per-wave table; `--out`
for each item's rows), on `hh-sim battle arrival`, 6 threads; a played check: `hh-sim
timelines --timelines 3`. Singles about 1 min, a few mixes about 1 min, with leave-one-out
about 3. The mixes grid steps about 23% a budget: confirm a smaller difference on a finer
grid around its B50 (`--budgets 200,600,14`; 236's 16% "gain" was 1% there).

**Which build reads configs when:** `configs/baseline.json` is read at run time (an edit
needs no rebuild); `content/` and `configs/battle.json` are compiled in (rebuild first).
**Two builds play apart:** diff their `hh-sim timelines --json` chronicles run by run
first; it finds the fork in one step (248 spent ~45 min of A/B builds before trying it).

**Wasm has no clock:** `hh-sim` code the wasm build may run keeps `Instant` behind
`cfg(not(target_arch = "wasm32"))` (183: it panicked there).

## Reads against another revision

Every read of another tree runs from that tree's root (*Paths*, above): a base binary run in
the branch's worktree reads the branch's `configs/` and may fail to load them.

**A sim-player change is read for every tier, not just its target.** The builder and the
author are shared, and a loss can show only on a fresh seed (154: one plan-run player lost
Lunar Cartography on 3172 alone). The quick read is the three tiers' careers side by side:
`hh-sim experiment experiments/balance.json --agents skilled=SPEC,medium=SPEC,casual=SPEC
--seeds 4 --retirements 3` (the specs: `agents::{skilled, medium, casual}`), about a second
a career in release.

- **Main, or any commit:** `python scripts/baseline.py <rev>` extracts it (`git archive`, no
  worktree registered) to `out/baseline/<sha>/` (the 7-character short sha), builds its release `hh-sim` in its own
  target dir and prints the copy's root and binary: run the binary from that root. It sees
  committed files only.
- **New rules, old agents:** `python scripts/baseline.py HEAD --agents-from main` lays main's
  `crates/hh-sim/src/agents/` over a copy of `HEAD`. Agents and engine must still compile
  together.
- **A UI before/after:** `python scripts/baseline.py main --web` builds the copy's page
  (this tree's `web/node_modules` linked in, its own wasm, `vite build`; ~2 min cold) and
  prints its `vite preview` line: serve it on the item's port, beside this tree's preview
  (its play logs stay in the copy, never the synced folder).
- **A content or config what-if** (a readonly item included): a copy as above, edit its
  `content/` or `configs/`, rebuild there with an absolute `CARGO_TARGET_DIR`
  ([README](../README.md#build-and-test)), run from it. A `--set` is enough for a param.
- **Another plan file, same binary:** `econ_arc` is built in (`agents/plan.rs`); the
  `author` knob `plan=<path>.json` plays a plan file instead (native only, the path from
  the working directory), with no rebuild.
- **Golden plays the same** (a refactor, or a state-only change): diff a pre-change binary's
  `run --policy script --scenario golden_start --seed 18446744073709551615 --ticks 2000` printout against the new
  one's; when play is unchanged only the fingerprint lines differ. A config-only change
  (a new key) that plays the same moves no fingerprint at all (the fingerprint leaves the
  config out), so the ladder's pins prove it directly.
