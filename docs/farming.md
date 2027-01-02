# Farming a read

A read of many independent careers (a `handsfree` batch, `timelines` careers on several seeds)
runs through conductor's `farm-seeds`, which spreads its seeds over the remote workers Matt has
joined (a browser tab on the laptop) and the main box. The table is the one a local run prints,
less each career's wall time. The contract is `[remote]` in the control folder's
`conductor.toml` (conductor's `docs/remote-workers.md`, *The project contract*); this page is
the repo's side of it (308).

## A before/after read

**Two revisions may be farmed in any order after each one's first build:** conductor keeps two built, each in its
own farm tree, so going back to either skips both builds (~8 s to extract and compare files stays). Three or more in
rotation still rebuild, so farm those one at a time, all of a revision's calls together. A handy form: copy this to
`out/<item>/pair.sh`, put the read's calls (each tier, ideology and batch) in `calls`,
and run `sh out/<item>/pair.sh before=SHA after=SHA` (shas, never `HEAD`):

```sh
calls() {  # $1 the sha, $2 its side's name
  farm-seeds --at $1 1 12 out/<item>/$2.medium.jsonl timelines --timelines 2 --player medium --json &&
  farm-seeds --at $1 1 12 out/<item>/$2.skilled.jsonl timelines --timelines 2 --player skilled --json
}
for side; do calls ${side#*=} ${side%%=*} || exit 1; done
```

- The change isn't committed yet: the before side needs nothing from it, so farm it now, in the background
  (`before=SHA` alone), and `after=SHA` once its commit is final. A fix after the read reruns only `after=SHA`.
- Two sides that differ by a number or a knob need no second commit (below).

## How a tuning item farms a read

The order that keeps a worker busy (449):

- Right after a commit you will farm, fire a two-seed farm of it before the tests, so its bundle is built when
  the real read starts.
- No heavy build or test lane on the main box while a farm runs, where the order allows.

**Plan around the bundle build (Matt, Dec 28; 544, 557).** Each new state of the Rust, `content/` or
`configs/` builds twice in the farm tree, one after the other: conductor's `native_build` (a release
`hh-sim`, ~100 s after an engine edit), then the bundle (cargo's `farm` profile, incremental, no `wasm-opt`:
~14 s after an engine edit, up to ~40 s after one to content or the revision, ~100 s in a farm tree that has never
built one or after `Cargo.toml` or the compiler changes). The main box waits up to 90 s for the bundle, then starts
without the laptop. So:

- **Few commits, many calls.** The first call at a commit with an engine edit spends ~2 min before play
  (557: 190 s for 12 seeds), the next ones at it none.
- **A change in a number needs no commit:** `--content-set FILE.ID.PATH=VALUE`, `--battle-config F`,
  `--config F` or `--knobs` plays it on the bundle already built.
  A `--set` or `--knobs` arm shares the laptop; a `--content-set` arm must be `--native-only` (576: 24 medium or skilled seeds of
  3 timelines, 105-145 s against 160-200 s).
- **Commit what a farm will read only when it is final:** a comment in `configs/` or `crates/` changes the key
  too; docs don't. Farm before such an edit, or after all of them.
- **Under about 2 minutes of play, stay local:** the two builds cost more than the laptop saves. Use the local
  release `hh-sim` at a few threads. Not so once the commit's bundle is built: 48 seeds of 2 timelines then
  farm in 15 s, where 48 such careers took 163 s locally on 6 threads (602).
- **While they build, start nothing heavy.** Edit docs or read results instead.
- **To see that the bundle moves:** conductor's `.conductor/remote/bundles/<key>.build.log`. The native build
  comes first and prints nothing.

Why this build, against the others tried: [557](../experiments/results/557_faster_farm_bundle/README.md).

The steps:

1. Put any candidate files the read uses (a program set, a trial config, a `loadout=` or
   `plan=` file, `timelines --from` states) under `experiments/results/<item>/farm/`, and
   **commit**: a worker reads only the farm's file tree (below). A new or moved player knob:
   first play one seed natively with it (`timelines --seed S --timelines 2 --knobs K`, ~40 s)
   and confirm it acts (its note in `trace --economy`, or a changed `looks` or ships line). A
   knob that never fires farms byte-identical to the base: 378's `dream_procs`, placed behind
   a step that always returned, cost two 10-minute arms.
2. Farm the last commit, **`farm-seeds --at HEAD`**, the read's own arguments after the output
   file, without seeds or threads:

   ```sh
   farm-seeds --at HEAD 1 6 out/<item>/set.jsonl handsfree --timelines 8 --programs experiments/results/<item>/farm/set
   farm-seeds --at HEAD 1 6 out/<item>/ref.jsonl handsfree --timelines 8 --reference
   farm-seeds --at HEAD 4031 8 out/<item>/tl.jsonl timelines --timelines 3 --knobs ship_reach=60
   farm-seeds --at HEAD 1 48 out/<item>/act1.jsonl generalist --tiers skilled,casual   # Act 1's readout (519)
   ```

   Plain `farm-seeds` (no `--at`) farms the **working tree as it stands at each call**,
   uncommitted edits copied in (with a warning): an edit made while a script of several farms
   runs reaches its later arms (327), and each call on a changed tree
   waits for a new wasm bundle (340). With `--at HEAD` the working tree may be edited while a
   farm runs, but HEAD is read as each farm starts: a script of several farms reads the sha once,
   at its top, or a commit made mid-script reaches its later arms (385).
   Use plain `farm-seeds` only to farm an uncommitted change on purpose.
   Its last stderr line says where the shards ran. Log it raw (`> out/<item>/farm.log 2>&1`): a `| sed` or `| grep` before
   the log holds its lines until the farm ends, so a wait on the log sees nothing (659). `--native-only` keeps a job off the browsers;
   `--shard-seeds N` puts N seeds in a shard, so a batch on the main box alone takes fewer
   threads (311: 12 handsfree seeds × 8 timelines in 3 shards, ~130 s with no wins). With
   another item running beside you, pass it (330: 24 seeds at `--shard-seeds 8`, 3 threads;
   the default, a shard a seed, filled the box). A battle-config arm (a `swarm_scale`, a
   rescale, a color's damage) passes `--battle-config F` among the read's options (337; any
   hh-sim command takes it): the shards play F, a file in the farm's tree, in place of the
   compiled-in `configs/battle.json`, so no off-branch commit is needed. A baseline-config
   arm likewise passes `--config F`. **A `--from` read farms** (375): one saved state a seed,
   named with `{seed}` (`timelines --from experiments/results/<item>/farm/cks/g{seed}.json
   --timelines 2`; seeds with no state fail), each played on under its own saved config or,
   with `--config F`, under F; `--save` can't farm. Every file under a `farm/` folder goes
   into each later bundle, and a late-timeline state runs to megabytes (a debug checkpoint's
   ~2 MB): commit only the states the read uses, and with many, `--native-only`.
   `farm-seeds --cancel` stops this item's farms. Run it after conductor's `stop` on a multi-arm farm
   script too: the script ends, the farm-seeds job it was on goes on (335, 519).
3. Print the table: `hh-sim farm --table out/<item>/set.jsonl`. For handsfree that is each
   seed's report and the mean-score line, as `hh-sim handsfree --seeds 1,...,6` prints them, so
   a reader of that text (296's `summ.py`) reads it unchanged, except a reader of the wall times
   (296's `speed.py`), which finds none. `timelines --json` records carry
   each career as `career` (its `wall_s` 0): read the JSON lines directly (what each field holds:
   [simulator-measuring.md](simulator-measuring.md), *Every field of a timeline*). With `--json`, a
   handsfree record also carries `falls` (each timeline as `timelines --json` writes it),
   `achievements` and `bests` beside its text (345). `scripts/falls.py` reads either shape;
   `scripts/farm_diff.py A B` lists where two reads of the same careers differ, field by field;
   `hh-sim ab --read BASE.jsonl ARM.jsonl` says which is better: waves, wins, fleet and credits,
   paired by seed with their standard errors; `scripts/farm_pair.py BASE=FILE ARM=FILE ...` says so
   timeline by timeline, for any measure in the records
   ([the list](simulator-measuring.md), *Ready-made measures*) (`win NAME=FILE ...`: each read's first win).
   A career that ran out of ticks short of the timelines asked for (a stalled one) carries `stopped`
   (513): the table and `falls.py` both count these and list each one's timeline, day and quest.
   A `timelines` table and `farm_pair.py` end with the tools a tier stopped using, if any (575;
   [simulator.md](simulator.md)).

Seeds are spent as in any read: a fresh read takes them from the ledger ([seeds.md](seeds.md)).
A read that needs every seed's score at once (`handsfree --stop-losing`) can't farm.

## The command

`hh-sim farm [--threads T] READ [its options] --seed F --games C [--out O]` plays seeds
F .. F + C of READ (`timelines`, `handsfree` or `generalist`, with any of their options but seeds), one career
a seed, and writes a JSON line a seed in seed order: `seed`, `cmd`, `text` (the seed's text as
the plain command prints it, less the wall time), and for handsfree `score`, `cap` (the no-win
score) and `length` (the mean line's); for generalist `players` (name and spec) and `act1` (a career a player, in
that order, `ticks` its days played) in place of `text`. `--threads`, before the read's name only, spreads the careers natively; the bytes are
the same on any count. `hh-sim farm --table FILE` prints the read; `hh-sim farm --fingerprint`
the native reference: rules revision, content hash, the file tree's hash, and the hashes of a
short generalist career and a short program career (~1 s).

**The file tree** (`crates/hh-sim/src/files.rs`): in a farm run every file a career reads
(`--config`, `--programs`, `loadout=`, `plan=`, the strategies) comes from the `.json` and `.txt`
files under `configs/` and `experiments/results/*/farm/`, natively walked from disk, in wasm
the copy the bundle was built with. A path outside it fails on every worker alike.

**The wasm bundle** (`crates/hh-farm`, built by `node scripts/farm/build.mjs BUNDLE`, ~14 s warm, ~100 s cold):
`farm.mjs` (`init()`, `fingerprint()`, `run(first, count, args)`, `engine()`), the wasm, and
`files.mjs`, the tree. A panic prints its message to the console before wasm's `unreachable`.
`node scripts/farm/run.mjs BUNDLE FIRST COUNT OUT [--fingerprint] -- READ...` plays a shard in
Node: its bytes equal `hh-sim farm`'s for the same range.

## Shard sizes and cost

`[remote]` sets `shard_seeds` (one career a shard) and `seed_seconds` (the size check that
keeps a small job local, and the first rate guess); the planner owns both.

- **A job of no more shards than the main box's slots** (`main_slots`) can stay whole on the
  main box: placement gives a shard to the slot expected to finish it first, by the rates it
  has measured. A read sized past that reaches the laptop.
- **The bundle's key** hashes the build inputs, `experiments/results/*/farm/` among them: commit
  every arm config of a sweep together, before its first farm, or each commit rebuilds it.
- **Run one job at a time.** Two jobs started together split the shards, and the second's go
  to the main box while the laptop is busy (339). `--shard-seeds 3` keeps a 24-seed read
  mostly on the laptop.

What a career and a farmed read cost: [experiments-costs.md](experiments-costs.md), [experiments-costs-careers.md](experiments-costs-careers.md); 308's proof
read and its tables: `experiments/results/308_farm_careers/`.
