# Experiments

Grid reads with `hh-sim` (`ladder`, `experiment`, `compare`, `balance`, `trace`): the spec,
the output, what each measure means, what a read costs, and recipes for reads against another
revision. The commands themselves: [simulator.md](simulator.md); the seed ledger: [seeds.md](seeds.md); the
players: [agents.md](agents.md); the targets: [principles.md](principles.md).

**Kept outputs.** An item's `out/keep/<name>/` leaves the worktree when it ends: conductor
moves it to `C:\Code\helium-hustle-control\.conductor\kept\helium-hustle\<name>\`, and no
worktree or the main checkout has it afterwards. A write-up citing `out/keep/<name>/` means
that folder; a script a later item must rerun belongs under `experiments/results/`, committed.
Write each read's exact command lines to a `recipe.txt` beside its output in `out/<item>/`
(319: recovering them after a context compaction cost a transcript grep).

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
`achievement_row`, `wave_achievement`, `project`, `research`, `unlock`, `retired`,
`forced_retirement`, `act1_end`, `timeline`, `victory`, `swarm_repelled`, `timeline_end`,
`earth_tech`, `scouts` (`wave_<wave>_<count>`, `escaped_<scout>`, `destroyed_<scout>`, `cleared_<wave>`),
`warships` (`launched_<type>`), `battle` (`GameState::note` calls). `--at T`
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
| Forced | Share of runs the engine ended: boredom's cap, or Act 1's end at the Telescope (the rest retired by choice). |
| Cmd boredom | Boredom's share from commands net of Dream, of all boredom gained (the rest is daily growth). |
| Idle | Share of ticks with nothing to buy: no building and no research affordable. |
| Piles at cap | Resources at their cap, as a share of ticks (top three, 5% or more). |
| Overflow lost | Production lost to caps, as a share of production (top three, 5% or more). |
| Ticks/s | Simulated ticks per wall second, agent and measurement included. |
| Milestones | Per milestone, medians: career ticks (`t`), retirements before it (`r`; it fell in run r+1) and that run's day (`d`); `k/n` when only k of n seeds reached it. |
| Run credits, Peak cr/day, Ships/run | Credits earned and shipments a finished run (means); each career's best credit rate over the milestones' longest `credit_rate` window, 100 days (median over seeds). |
| Real time | With `humans`: per player and model, run 1's real minutes (median), a finished run's (mean), minutes a decision, and each milestone's minutes from the career's start (median). |
| Hands-off | With a `handsoff` player and an `author` one: how far the best known loadout (`configs/sim/handsoff_loadout.txt`, loaded at each reset once `if` opens) carries a run. From a new game it funds Conditional Logic until `if` opens (326); its read is still `experiments/handsoff.json`, the golden start with `if` open (203). Credits a finished run from run 2 on (mean) and milestones first met from run 2 on (summed over seeds), each against the author's on the same seeds and as a share of it (runs until `if` opens, and that one, are the expert's at medium's looks; since 221 the ladder reads the expert against the generalist medium). Its runs end by its backstop hand retirement (`stale_days` with nothing bought) or the boredom cap (317's loadout has no `retire` line of its own: its excavator a pass keeps a run buying while free land lasts). |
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

**Farm reads** (345): `python scripts/falls.py BASE.jsonl [ARM.jsonl ...]` reads `handsfree`
text records and `timelines --json` records alike: each read's careers that fell the mothership
(a timeline ending `won`), the first fall's median and mean (never = `--never`, default 9),
Earth's ships and the player's own ships at it, own ships a timeline, and each arm's paired
first fall against the first file with its SE; `--upto T` reads timelines 1-T, `--json` gives
the rows.

**From a frozen state** (366): `hh-sim handsfree --seeds A,B --save DIR` writes each career's
state as it stops (the set stops at its first win: the next timeline's day 0) to
`DIR/<seed>.json`, and `hh-sim timelines --save F` the same for one career. `hh-sim timelines
--from F --timelines N --player P [--ideology X] [--knobs K] [--config C]` plays N more
timelines from that state (its `achievements` list counts what the career already held),
under its own saved config or, with `--config`, under C (375; 367 had to patch its
checkpoints' `config` instead). A set's state keeps its startup program, so Bootstrap would load
the set's hypervisor each run: set `career.startup` to null before a generalist plays it.
`{seed}` in F is the seed, so `--from DIR/{seed}.json` plays each seed's own state and farms
with the states under `experiments/results/<item>/farm/` ([farming.md](farming.md)). 366's boredom-tools read played
each tool hard with the generalist's measuring knobs: Domes `cap_at=0`; Dream (any axis, its
Gardens bought as the Dome is, once Dream is open) `dream_tool=1,tool_at=0,tool_procs=8`;
Theorize (the Rationalist's tool) `tool_at=0,tool_procs=8`; the Abstract Theorems as focus
research once the table's rows are bought `theorems=1`; its table:
`experiments/results/366_winning_generalist/tools_tab.py`. Since 367 `theorems` is on by
default and `dream_tool` for the Humanist, and Dream takes seats for the day's growth;
367's arms turn them off for the base (`experiments/results/367_dream_and_theorems_boost/`).
370 added `dream_any=0` (no off-axis Dream; with `theorems=0,dream_tool=0,cap_at=100,tool_at=100`
a player with no tool at all: the Humanist needs `tool_at=100`, Dream being its own tool),
`dream_extra=N` and `both=1` (Dream beside Theorize). Its arms, the content back-offs it
farmed with `farm-seeds --at` on a commit made and reverted:
`experiments/results/370_break_boredom_tools_overnight/`. Any read's arms table, paired by
seed against its first file: `python scripts/tab.py careers BASE.jsonl ARM.jsonl …` (370's
`tab.py`; its `runs` and `left` modes in [experiments-costs.md](experiments-costs.md)).

## Costs and recipes

What a read costs, and the recipes (tuning a sim player, past run 1, Act 2, which build
reads configs when): [experiments-costs.md](experiments-costs.md); ship cost reads and battle
odds: [experiments-costs-battle.md](experiments-costs-battle.md).

## Reads against another revision

Every read of another tree runs from that tree's root (*Paths*, above): a base binary run in
the branch's worktree reads the branch's `configs/` and may fail to load them.

**Judge an A/B on the bar's own number**, not a proxy (248's Fuel Cells barely moved
credits but cut the sends 20×). **A bar quoted from an earlier read holds at that read's
revision** (its write-up names it): if `RULES_REVISION` or the player moved since, say so
before reading against it (369).

**A sim-player change is read for every tier, not just its target.** The builder and the
author are shared, and a loss can show only on a fresh seed (154: one plan-run player lost
Lunar Cartography on 3172 alone). The quick read is the three tiers' careers side by side:
`hh-sim experiment experiments/balance.json --agents skilled=SPEC,medium=SPEC,casual=SPEC
--seeds 4 --retirements 3` (the specs: `agents::{skilled, medium, casual}`), about a second
a career in release.

**After a review fix to a tuned agent rule**, or any change that moves play after a search,
rerun one tuning arm on the new code before the fresh read (330, 337).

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
  `author` knob `plan=<path>.json` plays a plan file instead (the path from the working
  directory; a farm read's from its file tree, docs/farming.md), with no rebuild.
- **Golden plays the same** (a refactor, or a state-only change): diff a pre-change binary's
  `run --policy script --scenario golden_start --seed 18446744073709551615 --ticks 2000` printout against the new
  one's; when play is unchanged only the fingerprint lines differ. A config-only change
  (a new key) that plays the same moves no fingerprint at all (the fingerprint leaves the
  config out), so the ladder's pins prove it directly.
