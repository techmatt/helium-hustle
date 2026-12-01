# Experiments

Grid reads with `hh-sim` (`ladder`, `experiment`, `compare`, `balance`, `trace`): the spec,
the output, what each measure means, what a read costs, and recipes for reads against another
revision. The commands themselves and the seed ledger: [simulator.md](simulator.md); the
players: [agents.md](agents.md); the targets: [principles.md](principles.md).

**Kept outputs.** An item's `out/keep/<name>/` leaves the worktree when it ends: conductor
moves it to `C:\Code\helium-hustle-control\.conductor\kept\helium-hustle\<name>\`, and no
worktree or the main checkout has it afterwards. A write-up citing `out/keep/<name>/` means
that folder; a script a later item must rerun belongs under `experiments/results/`, committed.

## Grids and specs

Grid options (`ladder`, `experiment`, `compare`, `balance`, `trace`) override the spec:
`--agents a,b` (players; knobs stay with their agent: `author:a=1,b=2,greedy` is two;
`casual=author:min_gap=110` names one), `--humans a,b` (human models for the real-time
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
(`projects`; Strategic ones are only in `runs[].projects`), quests,
sub-objectives and achievements at the end, its cell, the fingerprint and `replay_ok`),
appended as each game finishes and rewritten in game order at the end: `summarize` reads it,
a read still running included. The milestones
(`--milestones`) are the oracle's too. Every command exits 1 if a game's record doesn't
replay to its state.
`compare` prints the paired table (B minus A on the same seeds, mean difference and its
standard error, per player; run 1's minutes under the spec's first human model) and both
sides' tables; `--out` writes `compare.md`.

**`trace`** prints the agent's actions and notes (`#`), then the **career log**, one line an
entry: `<tick>  run <n> day <d>  <kind> <id>`, `kind` one of `quest`, `achievement`,
`project`, `research`, `unlock`, `retired`, `forced_retirement` (`state::LogEntry`). `--at T`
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
| Hands-off | With a `handsoff` player and an `author` one: how far the best known loadout (`configs/sim/handsoff_loadout.txt`, loaded at each reset once `if` opens) carries a run. Credits a finished run from run 2 on (mean) and milestones first met from run 2 on (summed over seeds), each against the author's on the same seeds and as a share of it (runs until `if` opens, and that one, are the author's in both: run 2 on most seeds, so "from run 2" can hold author runs). Its runs end by the loadout's own `retire` (`days since a purchase`, researched each run), its backstop hand retirement (`stale_days` with nothing bought) or the boredom cap. |
| Run-1 objectives | With a spec's `objectives`: each objective's median run-1 day against its Godot window (`in`, `early`, `late`). |
| Never built, never used | Buildings never owned and commands never run in any seed's career. |

After `ladder`'s and `experiment`'s tables, the engine's speed natively and in wasm.

## Costs

This machine, idle (137's figures, upper bounds): the ladder (5 players × 3 seeds, careers of
20 retirements) about 19 s on 6 threads; `ceiling` about 20 minutes before 137 (not re-read
since; its oracle careers play ~25% faster now, [oracle.md](oracle.md)); `balance` (4 careers) about 9 s (on mimalloc: half the Windows
allocator's time); `playlog --today` on a 158-action log 0.3 s (`vs-human` not re-timed: no
log on disk is on today's rules). The
engine natively: ~79,000 ticks a second bare, ~3,200 with a view a tick (the ladder's
footer). Other careers play 4,000-20,000 ticks a second, slower the more often their player
looks (random and the author often, the casual author at most every `min_gap`): a view
(~190-280 µs over the golden game's ticks 100-1500, more for a committed player) costs ten state copies, so a rollout that plays an agent is view-bound.
Where a skilled career's time goes, and what is left to gain:
[137](../experiments/results/137_profiling_sim_speed/README.md).

**The page's own cost**: headless Edge's main thread while the game runs, busy
milliseconds a wall second, early (a new game) and late (`everything`): under 10 at 1x,
about 35-70 at 200x. A wake (every 100 ms) costs ~1.2-3 ms of engine calls (wasm), and
the rest is Preact's redraw. `experiments/results/094_profiling_pass/page_profile.mjs`
measures it against a `vite preview` (an unminified build, `npx vite build --minify false`,
names the functions); `wake_wasm.mjs` there splits a wake's wasm calls.

**Tuning a sim player:** one ladder with named knob variants, `--agents
"a=author:fill=4,b=author:fill=8" --seeds 6` (9 author variants × 6 seeds about 1-2 minutes),
needs no rebuild. Hands-off loadout variants the same way, natively: `--agents
"a=handsoff:loadout=out/x/a.txt,b=handsoff:loadout=out/x/b.txt"` plays each file in place of
the built-in `configs/sim/handsoff_loadout.txt` (a path without commas).

**Past run 1** (1.5, 1.6, the Telescope) read the axis skilled players
(`trace --agents oracle:profile=4,commit=k,plan=axis_<axis>_skilled`, `commit` 1
Nationalist, 2 Humanist, 3 Rationalist): the `skilled` plan plays run 1 only well. What a
run makes after 1.5: `axes --skills skilled --window DAYS` plays each case on from rank 5
to its retirement (or DAYS) and tables what it made, a day and in all, and when the
Telescope finished (178; 12 oracle careers about 1 minute on 6 threads). The three-run arc
(180): `axes --skills skilled --window 100000 --follow --last-run 3` stops at run 3's end and
tables what the Telescope was paid by then (12 oracle careers about 50 s on 6 threads). The
plan-runner's arc on any seeds, a few seconds: `search --tier axis_<axis>_skilled --eval
axis_<axis>_skilled --first-seed S --seeds N`. Find a funding wall with `trace --agents
author:commit=k,plan=... --at T` at run 3's last tick (its `progress:` line) before an
oracle read. What a run made between two ticks: `trace --at T` twice, its `run produced:` line.

**Tuning a committed player (`hh-sim axes`):** a skilled read (`--skills skilled --seeds 3`,
9 oracle careers) is about 75 s on 6 threads, one seed (3 careers, the default) about 35 s
(idle threads play the last cases' rollouts), the medium one a second. A run-1 question needs only run 1:
`--skills skilled --runs 1`; `--axes a,b` narrows further. Change one
thing a read: 131 tested bank, cap-rate funding and gating together and three reads went to
untangling them (one variant deadlocked every career). A paired before/after uses the same
`--first-seed`; the seed-to-seed spread of run-1 project completion is wide (fresh seed triples of one player
differ by as much), so a 3-seed difference of one or two cases is noise.

## Farming a search

An arc search step (`hh-sim search --arc`, [agents.md](agents.md)) is one batch of cases,
conductor's "seed range" being the case range: `hh-sim farm <batch args> --seed F --games C
--out O` plays cases F to F + C (`--fingerprint`: rules, content and plan-file hashes, two cases' hash).
`--farm DIR` hands each step to `farm-seeds` (`scripts/farm/farm-seeds`, first on PATH, is a
native stand-in for a test without a broker); without it the step plays on `--threads`.
The wasm bundle is `crates/hh-farm`, built by `node scripts/farm/build.mjs BUNDLE`;
`node scripts/farm/run.mjs BUNDLE F C OUT -- <batch args>` plays a shard in Node, and its
output is byte-identical to native's (183: 12 cases on each axis,
fingerprints equal). Wasm has no clock: sim code a bundle runs keeps `Instant` behind
`cfg(not(target_arch = "wasm32"))` (it panicked as `unreachable`). Cost (183, quiet box):
a case is ~0.35 s native, one thread, ~0.53 s in Node; a step of 26 coordinates is up to
53 plans × seeds (424 cases at 8 seeds), ~30 s on 6 local threads. 185: browsers took most
shards, merged output byte-identical to local. No worker joined? `chrome.exe --headless=new
--user-data-dir=<out dir> <url>` (`url`: conductor's `.conductor/remote/broker.json`) joins
this box. The section for
`conductor.toml` (planner's file):

```toml
[remote]
dir = "."
port = 5339
native_build = ["cargo", "build", "--release", "-p", "hh-sim"]
native = ["target/release/hh-sim.exe", "farm", "{args}", "--seed", "{first}", "--games", "{count}", "--out", "{out}"]
build = ["node", "scripts/farm/build.mjs", "{bundle}"]
bundle_js = "farm.mjs"
fingerprint = ["target/release/hh-sim.exe", "farm", "--fingerprint"]
shard_seeds = 8
seed_seconds = 0.5
main_slots = 6
```

## Reads against another revision

Every read of another tree runs from that tree's root (*Paths*, above): a base binary run in
the branch's worktree reads the branch's `configs/` and may fail to load them.

**A sim-player change is read for every tier, not just its target.** The builder and the
author are shared, and a loss can show only on a fresh seed (154: the skilled proxy lost
Lunar Cartography on 3172 alone). The quick read is one player's run-1 table a seed:
`hh-sim search --tier casual --agent SPEC --seeds N --first-seed S`, well under a second a
seed (`experiments/results/154_sparse_look_play/read.sh` loops it over specs).

- **Main, or any commit:** `python scripts/baseline.py <rev>` extracts it (`git archive`, no
  worktree registered) to `out/baseline/<sha>/`, builds its release `hh-sim` in its own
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
- **Another plan file, same binary** (an old commit's plans, a search's unwritten plan):
  plans are read from the cwd's `configs/sim/plans/`, so copy `configs/` to a folder under
  `out/`, put the plan file there and run this tree's binary from that folder (171's
  `final2.sh` reads 170's plans so, paired).
- **Golden plays the same** (a refactor, or a state-only change): diff a pre-change binary's
  `run --policy script --scenario golden_start --seed 18446744073709551615 --ticks 2000` printout against the new
  one's; when play is unchanged only the fingerprint lines differ. A config-only change
  (a new key) that plays the same moves no fingerprint at all (the fingerprint leaves the
  config out), so the ladder's pins prove it directly.
