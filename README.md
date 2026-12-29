# helium-hustle

**Helium Hustle**, a sci-fi browser idle game: you are an AI running helium-3 mining on the Moon,
balancing power, shipments and demand, with a longer arc of rival AIs and prestige resets. It is
being restarted from an earlier Godot build as a pure, deterministic **Rust simulation core** with
a **TypeScript UI** in the browser. A native simulator and a wasm build sit on top of the core,
and neither holds any rules.

- [CLAUDE.md](CLAUDE.md): the working contract for executors (engine rules, docs rules, reports).
- [reference/](reference/README.md): a read-only snapshot of the old Godot build, for the rules
  port. Not ground truth for the new game.

## Layout

How the engine fits together: [docs/architecture.md](docs/architecture.md). The rules as
implemented: [docs/rules/](docs/rules/README.md).

| Path | What it is |
|---|---|
| `crates/hh-core` | The rules engine (CLAUDE.md, *Engine rules*). |
| `crates/hh-sim` | Native CLI: runs seeds, replays records, and plays careers with the sim agents ([docs/simulator.md](docs/simulator.md), [docs/agents.md](docs/agents.md)). |
| `crates/hh-wasm` | wasm-bindgen bindings for `web/`, JSON in and out (with `hh-sim`'s library, for the debug autopilot, the live autoplayer and the play record every career keeps). |
| `crates/hh-farm` | The farm's wasm bundle: a read's careers on conductor's remote workers, `hh-sim farm`'s code ([docs/farming.md](docs/farming.md)). |
| `crates/xtask` | The runner behind `cargo test-fast`, `test-all`, `test-slow` and `build-fast` (*Build and test*). |
| `web/` | The browser UI ([web/README.md](web/README.md)). `web/src/engine.ts` mirrors hh-core's `View` by hand, and hh-sim reads view fields the page doesn't: grep both before dropping or renaming one. |
| `configs/` | Game configs: modules, variants and every tunable number. `configs/sim/`: the simulator's data. |
| `content/` | Game data, embedded in `hh-core` (`include_str!`: rebuild `hh-sim` after an edit, before a read); `prose.md` is `scripts/prose.py`'s export of every player-facing string. [docs/text-rules.md](docs/text-rules.md) is what every string follows; [docs/text-pass.md](docs/text-pass.md) is how a text pass is run, its tools with it. |
| `scenarios/` | Named starting states for the sim and the web Developer section (`?dev`), embedded in `hh-core` ([docs/scenarios.md](docs/scenarios.md)). |
| `experiments/` | Experiment specs; `results/<item>/` holds an item's write-up and working papers ([docs/experiments.md](docs/experiments.md)). |
| `scripts/` | Python and node helpers; each one's usage is its `--help` or docstring. Named where they are used: below, CLAUDE.md and `docs/`. |
| `docs/` | The rules (`rules/`, `rules-history.md`), the generated design lists ([tables/](docs/tables/README.md)), Matt's rulings (`rulings.md`), the pacing relations ([scaffold.md](docs/scaffold.md), [scaffold-battle.md](docs/scaffold-battle.md), [scaffold-cortex.md](docs/scaffold-cortex.md)), the storyline for Acts 1-2 ([storyline.md](docs/storyline.md)), debug checkpoints ([checkpoints.md](docs/checkpoints.md)), the expert's strategies ([strategies.md](docs/strategies.md)), the design and the tools; start from [docs/rules/README.md](docs/rules/README.md) or [docs/rulings.md](docs/rulings.md). |
| `reference/` | The Godot snapshot. Never edited. |
| `references/feedback/` | A prompt's pictures, copied in by conductor (Matt's feedback screenshots; not the Godot snapshot): git-ignored. Those from before 453: `C:\Code\gdrive-sync\helium-hustle\screenshots\feedback\`. |
| `art/` | Generated art and picker images, never committed: a link to the main checkout's `art/` (the reference looks kept in git: [docs/art/](docs/art/README.md)), itself a junction into the project's Drive home, `C:\Code\gdrive-sync\helium-hustle\art\`. The shared draw (Codex CLI) and picker scripts: [scripts/art/](scripts/art/README.md), each round's recipe in its item's `experiments/results/<item>/`; a picker is `art/pickers/<round>/manifest.json`. What ships is `web/src/assets/` ([web/README.md](web/README.md), *Theme*). Finished and rejected rounds move to `C:\Code\gdrive-sync\helium-hustle\archive\` at the same relative path. |
| `out/` | Scratch and run output, git-ignored. |

**One wasm build for the page**, `web/src/wasm/` (git-ignored), by `node web/scripts/build-wasm.mjs`, which
skips the build when its inputs are unchanged and makes a quick **check build** unless
`HH_WASM_PROFILE=release` asks for the full one ([web/README.md](web/README.md)). The page,
`scripts/wasm-smoke.mjs` (the parity check) and `scripts/wasm-speed.mjs` all load it. The
farm's bundle (`crates/hh-farm`) is conductor's to build, into its own folder
([docs/farming.md](docs/farming.md)).

## Toolchain

Rust stable (nothing pins a version) with the `wasm32-unknown-unknown` target, wasm-pack
(`cargo install wasm-pack --locked`), and Node LTS for `web/`.

## Build and test

**After every change `cargo test-fast`; before a commit `cargo test-all`**, the full run
(which commits need it: CLAUDE.md). Times are on this machine, quiet, at `-j 6`
([547](experiments/results/547_test_cleanup/README.md)). An item's Rust builds and
lanes run below normal priority at 6 jobs, 3 while another item runs alongside (CLAUDE.md):
`nice -n 10 cargo test-fast -j 6` (the lanes pass `-j` to their build; conductor's `start`
runs a job below normal already).

```sh
cargo test-fast                              # (`--no-run` refused) the fast lane, its binaries side by side: ~7 s built, +8-13 s after a content or hh-core edit; a fresh worktree's first ~20 s (from the build cache; ~2.5 min cold)
cargo test --workspace                       # the same tests one binary after another (bare `cargo test` too, which also builds the examples), past the build cache: prefer the line above
cargo test-all                               # the full run, slow lane too: ~22 s built, ~35 s when it rebuilds stale checkpoints
python scripts/set_golden.py                 # the golden pins, from the lanes' build: ~2 s built, ~10 s after a content edit
cargo clippy --workspace --all-targets       # must stay clean; ~7 s, a fresh worktree's first ~30 s
cargo fmt --all                              # rustfmt.toml: 120 wide, "Max" heuristics; `-- --check` to verify; ~1 s
cargo run -q -p hh-sim -- run --seed 1 --ticks 365 --policy script
cargo run -q --release -p hh-sim -- ladder   # the agent ladder: ~20 s
cargo build-fast                             # a sim player's edit loop: target/fast/hh-sim.exe, ~5 s an edit, 2-9 s in a fresh worktree (release: 50-100 s); never for a committed read
node web/scripts/build-wasm.mjs              # -> web/src/wasm, the check build: ~10 s after an engine edit, <1 s unchanged, ~70 s cold; HH_WASM_PROFILE=release ~2 min
node scripts/wasm-smoke.mjs                  # native = wasm on that build; ~1 s
python scripts/warning_checks.py             # warning checks: ~1 s; after a Rust or content change the lanes' hh-sim and the wasm build, then parity, the effect audit and balance (~40 s once built; --help)
cd web && npm ci && npm run wasm             # a fresh worktree, once: node_modules, then web/src/wasm (tsc and `npm test` need it)
cd web && npm test                           # the web fast lane, ~3 s: tsc and every unit check, side by side
cd web && npm run dev                        # the browser UI (web/README.md)
```

Run `hh-sim` from the repo root: its default files (`configs/`, `experiments/`,
`reference/scenarios/`) resolve from the working directory (docs/experiments.md, *Paths*);
run elsewhere it prints a load error into its output and stops. `configs/battle.json` is
compiled into hh-core (`battle::SHIPPED_JSON`), and `strategies.json`, `handsoff_loadout.txt`,
`plans/econ_arc.json` and (for the `side` layer) `milestones.json` of `configs/sim/`, and
`configs/baseline.json` (only an old play log's defaults), into hh-sim: rebuild after editing one, before a read. `battle.json`'s
blocks map one to one onto `battle/config.rs` structs with `deny_unknown_fields`: removing a
block means removing its struct and field too.

**Test lanes.** The default, bare `cargo test`, runs the fast lane's tests; when to run which: CLAUDE.md, *Working rules*. A test over ~2 s is marked
`#[ignore = "slow lane: ..."]` and only `cargo test-all` (or `cargo test-slow`, those alone)
runs it; a long seeded check splits its cases, a sample fast and the rest slow in parts that
run side by side (`keel_etas`, the `*_fuzz.rs`). **Time a new test before it joins the fast
lane:** three fuzz tests had doubled it by 459. A second form, `#[ignore = "a
read, on request: HH_X=1 ..."]`, marks a read no lane plays: it returns at once unless its
variable is set. A career test stops once all it
asserts is settled (260, 346), a grid's player that never ends Act 1's run plays only as long
as the test needs (346), and a game several tests read is played once (`golden_session`,
hh-core's `script_game`, hh-sim's `standing_order`); a late start is a saved checkpoint, not a
career's lead-in (547: 24 s to under 1).
The aliases (`.cargo/config.toml`) run `crates/xtask`: it builds as `cargo test --tests` does, then
runs every test binary at once (`test-all`: its slow lane apart, first), each printed whole as it ends, then their times (a red
binary's panics sit above the times: don't tail the log short). A bare word filters:
`cargo test-all -p hh-core golden`. Backgrounded, end the command `; echo EXIT $?` and wait
for `^EXIT` (a guessed done-line may never print) with the pid beside it: a wait on the pid
alone can outlast the tests by many minutes, the linker's `vctip.exe` still running (369). Timing single
tests, how the lanes' binaries run, and why a cold build takes what it does (sccache, rust-lld
and a shared target dir don't help): [docs/build-machine.md](docs/build-machine.md). In `web/`, e2e and qa are the browser lanes, on request only (when a rules change runs e2e: web/TESTING.md; an item's own script: web/CHECK-SCRIPTS.md); qa, the bug
hunts' checker (`HH_NEW=1` adds ATLAS, `while`, program rows, the battle, variables and the fall), is [web/QA.md](web/QA.md).

**A second target dir** (a parallel helper) is set absolute:
`CARGO_TARGET_DIR="$(git rev-parse --show-toplevel)/out/target-<name>"`. wasm-pack runs cargo
in `crates/hh-wasm`, so a relative one lands there. To build beside you it also sets
`HH_BUILD_CACHE=off`: the cache lets one build through at a time. `git apply --3way` wants index = work tree (`git add -A`).

**A private copy of a revision:** `python scripts/baseline.py <rev>` ([docs/experiments-baseline.md](docs/experiments-baseline.md)). A hand-made copy (`git archive`) needs `content/`,
`configs/` and `scenarios/` to build, and for tests also `docs/rules/README.md`,
`scripts/wasm-smoke.mjs` and `experiments/results/063_program_text_editor/`: the build
embeds them (`include_str!`); hh-sim's tests also read `060_loadout_exploration/loadouts/`, and
a farm read the `experiments/results/*/farm/` folders. A parallel helper works in such a copy (316: conductor
refuses a helper worktree) with its own target dir and hands back a `git diff`.

**Rules changes:** the steps for an intended play change (`RULES_REVISION`, the golden
game, the sim players' pins), what moves which constant, renamed ids and params:
[docs/rules-changes.md](docs/rules-changes.md).

**Adding to the engine:** the files each kind of addition touches are in
[docs/extending.md](docs/extending.md).

## This machine

- Windows 10, Git Bash and PowerShell. 6 cores, 12 threads. LF line endings (`.gitattributes`);
  Git Bash `grep` can't detect CRLF: use `git ls-files --eol`. `git grep` a config key with
  `-- ':!web/public'`: each checkpoint is one long line holding the config. A repo-wide grep
  for a number or name excludes dated history, `git grep X -- ':!experiments' ':!reference'`
  (326: one such grep returned 325 KB).
- Python writes cp1252 and CRLF by default (`Path.write_text` too): scripts open files with
  `encoding='utf-8', newline='\n'` or write bytes (`write_bytes(t.encode('utf-8'))`), and
  one whose stdout is redirected to a file calls
  `sys.stdout.reconfigure(encoding='utf-8', newline='\n')` first. A CRLF `content/*.json`
  file moves the content hash (178: the build embeds its bytes). `subprocess` takes a binary
  (under `out/` or `target/`) by absolute path (`os.path.abspath`): a relative one with `/` is not found.
- Profiling (samply and WPT need elevation; the in-process sampler instead): [docs/build-machine.md](docs/build-machine.md).
- Stopping an `npx vite preview` may leave the vite child on its port, serving the old build:
  stop the port's listener (`Get-NetTCPConnection -LocalPort N`) before a new round.
- Write a multi-line edit script with the Write tool and run the file: a Git Bash heredoc
  loses a level of backslash escaping, and conductor's hooks refuse heredocs and `sed -i` that
  write files. Never rewrite a shell script while `sh` runs it (it reads the file as it
  goes): write a new file name (327).
- Never give a cargo build or test a short `timeout`, a `run_in_background` call's included (it
  is the job's life, not the wait): killed mid-compile it exits 143 and the next run starts
  over; run a cold build detached (*Build and test*).
- An agent's Bash `cd` persists into its later calls and into conductor's `start`: use absolute
  paths or `cd` inside one `&&` chain. Conductor's hooks also refuse a shell `sleep` (wait
  with `wait_for`) and a heredoc that writes a file outside `out/`.
- Windows can't replace a running exe: copy a binary to `out/` to run it while rebuilding,
  and run it from the repo root (`out/<item>/hh-sim.exe ...`; it reads `configs/` relative to
  the cwd).
  `warning_checks.py` and `set_golden.py` rebuild the test lanes' `target/debug/hh-sim.exe`
  (so do the lanes, building hh-sim's integration tests), so they fail ("Access is denied") while that
  binary runs. Stopping a background shell does not
  stop a script it started: the script goes on to its next `hh-sim` and keeps the exe
  locked. PowerShell's `Get-CimInstance Win32_Process` shows it by parent id; stop that
  `bash.exe`.
- Disk (the main checkout's `target/` doubles within days; cleanup): [docs/build-machine.md](docs/build-machine.md).
