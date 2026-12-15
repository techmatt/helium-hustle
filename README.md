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
| `crates/xtask` | The test runner behind `cargo test-fast`, `test-all` and `test-slow` (*Build and test*). |
| `web/` | The browser UI ([web/README.md](web/README.md)). `web/src/engine.ts` mirrors hh-core's `View` by hand, and hh-sim reads view fields the page doesn't: grep both before dropping or renaming one. |
| `configs/` | Game configs: modules, variants and every tunable number. `configs/sim/`: the simulator's data. |
| `content/` | Game data, embedded in `hh-core` (`include_str!`: rebuild `hh-sim` after an edit, before a read); `prose.md` is `scripts/prose.py`'s export of every player-facing string. |
| `scenarios/` | Named starting states for the sim and the web Developer section (`?dev`), embedded in `hh-core` ([docs/scenarios.md](docs/scenarios.md)). |
| `experiments/` | Experiment specs; `results/<item>/` holds an item's write-up and working papers ([docs/experiments.md](docs/experiments.md)). |
| `scripts/` | Python and node helpers; each one's usage is its `--help` or docstring. Named where they are used: below, CLAUDE.md and `docs/`. |
| `docs/` | The rules (`rules/`, `rules-history.md`), Matt's rulings (`rulings.md`), the pacing relations ([scaffold.md](docs/scaffold.md), [scaffold-battle.md](docs/scaffold-battle.md), [scaffold-cortex.md](docs/scaffold-cortex.md)), the storyline for Acts 1-2 ([storyline.md](docs/storyline.md)), debug checkpoints ([checkpoints.md](docs/checkpoints.md)), the expert's strategies ([strategies.md](docs/strategies.md)), the design and the tools; start from [docs/rules/README.md](docs/rules/README.md) or [docs/rulings.md](docs/rulings.md). |
| `reference/` | The Godot snapshot. Never edited. |
| `art/` | Generated art and picker images, never committed: a link to the main checkout's `art/`, itself a junction into the project's Drive home, `C:\Code\gdrive-sync\helium-hustle\art\`. The shared draw (Codex CLI) and picker scripts: [scripts/art/](scripts/art/README.md), each round's recipe in its item's `experiments/results/<item>/`; a picker is `art/pickers/<round>/manifest.json`. What ships is `web/src/assets/` ([web/README.md](web/README.md), *Theme*). Finished and rejected rounds move to `C:\Code\gdrive-sync\helium-hustle\archive\` at the same relative path. |
| `out/` | Scratch and run output, git-ignored. |

**One wasm build for the page**, `web/src/wasm/` (git-ignored), by `node web/scripts/build-wasm.mjs`, which
skips the build when its inputs are unchanged ([web/README.md](web/README.md)). The page,
`scripts/wasm-smoke.mjs` (the parity check) and `scripts/wasm-speed.mjs` all load it. The
farm's bundle (`crates/hh-farm`) is conductor's to build, into its own folder
([docs/farming.md](docs/farming.md)).

## Toolchain

Rust stable (nothing pins a version) with the `wasm32-unknown-unknown` target, wasm-pack
(`cargo install wasm-pack --locked`), and Node LTS for `web/`.

## Build and test

Times are on this machine; 320's (the cold builds, `set_golden.py`, content edits) are upper
bounds at `-j 6`: [320](experiments/results/320_build_test_speed/README.md). The three test
lanes' are 346's, built, at `--test-threads=2` on a box another project kept busy (an idle
box with default threads runs them faster): [346](experiments/results/346_test_cleanup/README.md).

```sh
cargo test-fast                              # the fast lane, its binaries side by side: ~13 s built, +~7 s after a content or hh-core edit; a fresh worktree's first ~3-6 min at -j 6
cargo test --workspace                       # the same tests one binary after another (bare `cargo test` too, which also builds the examples): ~25 s
cargo test-all                               # the full run, slow lane too: ~27 s built (tests/cli.rs the longest binary), ~3.5 min cold at -j 6
python scripts/set_golden.py                 # the golden pins, from the lanes' build: ~2 s built, ~7 s after a content edit (320; a busy box: minutes, 337)
cargo clippy --workspace --all-targets       # must stay clean; ~7 s
cargo fmt --all                              # rustfmt.toml: 120 wide, "Max" heuristics; `-- --check` to verify; ~1 s
cargo run -q -p hh-sim -- run --seed 1 --ticks 365 --policy script
cargo run -q --release -p hh-sim -- ladder   # the agent ladder: ~20 s
cargo build --profile fast -p hh-sim         # a sim player's edit loop: target/fast/hh-sim.exe, ~20 s an edit (release: 50-100 s); never for a committed read
node web/scripts/build-wasm.mjs              # -> web/src/wasm; ~80 s cold, <1 s when inputs are unchanged
node scripts/wasm-smoke.mjs                  # native = wasm on that build; ~1 s
python scripts/warning_checks.py             # warning checks: ~1 s; after a Rust or content change the lanes' hh-sim and the wasm build, then parity and balance (~30 s once built, ~2.5 min with those builds (324): background it; --help)
cd web && npm ci && npm run dev              # the browser UI (web/README.md)
cd web && npm run wasm && npm test           # the web fast lane, ~2.4 s once web/src/wasm exists (tsc ~1.6 s of it); a fresh worktree runs `npm ci` first
```

Run `hh-sim` from the repo root: its default files (`configs/`, `experiments/`,
`reference/scenarios/`) resolve from the working directory (docs/experiments.md, *Paths*);
run elsewhere it prints a load error into its output and stops. `configs/battle.json` is
compiled into hh-core (`battle::SHIPPED_JSON`): rebuild after editing it, before a read. Its
blocks map one to one onto `battle/config.rs` structs with `deny_unknown_fields`: removing a
block means removing its struct and field too.

**Test lanes.** When to run which: CLAUDE.md, *Working rules*. A test over ~2 s is marked
`#[ignore = "slow lane: ..."]` and only `cargo test-all` (or `cargo test-slow`, those alone)
runs it; a long seeded check splits its cases (`keel_etas`). A career test stops once all it
asserts is settled (260, 346), a grid's player that never ends Act 1's run plays only as long
as the test needs (346), and a game several tests read is played once (`golden_session`).
The aliases (`.cargo/config.toml`) run `crates/xtask`: it builds as `cargo test --tests` does, then
runs every test binary at once, each printed whole as it ends, then their times (a red
binary's panics sit above the times: don't tail the log short). A bare word filters:
`cargo test-all -p hh-core golden`. Backgrounded, wait on the process or end the command
`; echo EXIT $?` and wait for `^EXIT` (a guessed done-line may never print). To time single
tests, run the test binary (`<exe> --list`, `<exe> --exact <name>`), under
`target/debug/build/<crate>/<hash>/out/` (per-test times: `RUSTC_BOOTSTRAP=1 <exe> -Z
unstable-options --report-time`; set on `cargo` instead, it rebuilds everything). `cargo test`
runs its binaries one after another (their sum); in `cli.rs` the tests holding `view_lock`
run one after another too. A fresh target dir's first build goes mostly to hh-core and hh-sim at the
test profile's `opt-level = 2`, lib and test harness each; third-party crates are ~13 s of it, so
a shared target dir or sccache would save little (and our crates' incremental and test-harness
units are what sccache can't cache). 320 (`--timings`, nothing beside it): 184 s at `-j 6`,
282 s at `-j 3` (`-j 2` and a load beside it: 285 saw ~9 min), so a cold build's time is
mostly its job count. The test profile keeps line tables only, the lanes build no examples, and
`set_golden.py` and the warning checks run the lanes' `target/debug/hh-sim.exe` (as fast as
release for a golden game or `balance`): an item's routine needs no release build. rust-lld
links no faster than the default linker here. The test, `--release` and `--profile fast` builds share
no artifacts: each one's first build is cold. `-p <crate>` alone resolves features unlike
`--workspace`, recompiling proc-macro deps (~1 min): for one test, `cargo test --workspace <filter>`.
In `web/`, e2e and qa are the browser lanes, on request only (web/TESTING.md); qa, the bug
hunts' checker (`HH_NEW=1` adds ATLAS, `while`, program rows, the battle, variables and the fall), is [web/QA.md](web/QA.md).

**A second target dir** (a parallel helper) is set absolute:
`CARGO_TARGET_DIR="$(git rev-parse --show-toplevel)/out/target-<name>"`. wasm-pack runs cargo
in `crates/hh-wasm`, so a relative one lands there. `git apply --3way` wants index = work tree (`git add -A`).

**A private copy of a revision:** `python scripts/baseline.py <rev>` (docs/experiments.md,
*Reads against another revision*). A hand-made copy (`git archive`) needs `content/`,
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
  file moves the content hash (178: the build embeds its bytes).
- samply and the Windows Performance Toolkit need an elevated shell (headless, samply hangs
  on the UAC prompt). Profile with 305's in-process sampler (`sampler_*.txt` in
  `experiments/results/305_sim_speed/`: suspend, unwind, 1 ms samples, callers of a hot symbol
  or lines of a function), or 262's temporary timers (`instr.py`,
  `experiments/results/262_profiling_performance/README.md`).
- Stopping an `npx vite preview` may leave the vite child on its port, serving the old build:
  stop the port's listener (`Get-NetTCPConnection -LocalPort N`) before a new round.
- Write a multi-line edit script with the Write tool and run the file: a Git Bash heredoc
  loses a level of backslash escaping, and conductor's hooks refuse heredocs and `sed -i` that
  write files. Never rewrite a shell script while `sh` runs it (it reads the file as it
  goes): write a new file name (327).
- Never give a cargo build or test a shell `timeout`: killed mid-compile it exits 143 and the
  next run starts over; run a cold build detached (*Build and test*).
- An agent's Bash `cd` persists into its later calls and into conductor's `start`: use absolute
  paths or `cd` inside one `&&` chain. Conductor's hooks also refuse a shell `sleep` (wait
  with `wait_for`) and a heredoc that writes a file outside `out/`.
- Windows can't replace a running exe: copy a binary to `out/` to run it while rebuilding,
  and run it from the repo root (`out/<item>/hh-sim.exe ...`; it reads `configs/` relative to
  the cwd). Python's `subprocess` on Windows needs that exe's absolute path.
  `warning_checks.py` and `set_golden.py` rebuild the test lanes' `target/debug/hh-sim.exe`
  (so do the lanes, building hh-sim's integration tests), so they fail ("Access is denied") while that
  binary runs. Stopping a background shell does not
  stop a script it started: the script goes on to its next `hh-sim` and keeps the exe
  locked. PowerShell's `Get-CimInstance Win32_Process` shows it by parent id; stop that
  `bash.exe`.
- Disk: the main checkout's `target/` is only the wasm build cache (`npm run game` serves
  `web/src/wasm/`, not `target/`), and cargo keeps each superseded dependency hash beside the
  new one, so it doubles within days; deleting it costs one cold wasm build. Cleanup recipe
  and link-safe scripts: `experiments/results/169_disk_cleanup/`.
