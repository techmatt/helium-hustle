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
| `crates/xtask` | The test runner behind `cargo test-all` and `cargo test-slow` (*Build and test*). |
| `web/` | The browser UI ([web/README.md](web/README.md)). `web/src/engine.ts` mirrors hh-core's `View` by hand, and hh-sim reads view fields the page doesn't: grep both before dropping or renaming one. |
| `configs/` | Game configs: modules, variants and every tunable number. `configs/sim/`: the simulator's data. |
| `content/` | Game data, embedded in `hh-core` (`include_str!`: rebuild `hh-sim` after an edit, before a read); `prose.md` is `scripts/prose.py`'s export of every player-facing string. |
| `scenarios/` | Named starting states for the sim and the web debug menu, embedded in `hh-core` ([docs/scenarios.md](docs/scenarios.md)). |
| `experiments/` | Experiment specs; `results/<item>/` holds an item's write-up and working papers ([docs/experiments.md](docs/experiments.md)). |
| `scripts/` | Python and node helpers; each one's usage is its `--help` or docstring. Named where they are used: below, CLAUDE.md and `docs/`. |
| `docs/` | The rules (`rules/`, `rules-history.md`), Matt's rulings (`rulings.md`), the pacing relations ([scaffold.md](docs/scaffold.md), [scaffold-battle.md](docs/scaffold-battle.md)), the storyline for Acts 1-2 ([storyline.md](docs/storyline.md)), debug checkpoints ([checkpoints.md](docs/checkpoints.md)), the expert's strategies ([strategies.md](docs/strategies.md)), the design and the tools; start from [docs/rules/README.md](docs/rules/README.md) or [docs/rulings.md](docs/rulings.md). |
| `reference/` | The Godot snapshot. Never edited. |
| `art/` | Generated art and picker images, never committed: a link to the main checkout's `art/`, itself a junction into the project's Drive home, `C:\Code\gdrive-sync\helium-hustle\art\`. The shared draw (Codex CLI) and picker scripts: [scripts/art/](scripts/art/README.md), each round's recipe in its item's `experiments/results/<item>/`; a picker is `art/pickers/<round>/manifest.json`. What ships is `web/src/assets/` ([web/README.md](web/README.md), *Theme*). Finished and rejected rounds move to `C:\Code\gdrive-sync\helium-hustle\archive\` at the same relative path. |
| `out/` | Scratch and run output, git-ignored. |

**One wasm build**, `web/src/wasm/` (git-ignored), by `node web/scripts/build-wasm.mjs`, which
skips the build when its inputs are unchanged ([web/README.md](web/README.md)). The page,
`scripts/wasm-smoke.mjs` (the parity check) and `scripts/wasm-speed.mjs` all load it.

## Toolchain

Rust stable (nothing pins a version) with the `wasm32-unknown-unknown` target, wasm-pack
(`cargo install wasm-pack --locked`), and Node LTS for `web/`.

## Build and test

Times are on this machine, otherwise idle.

```sh
cargo test --workspace                       # the fast lane: ~8 s once built, ~11 s after an hh-core edit; a fresh worktree's first ~8-10 min
cargo test-all                               # the full run, slow lane too: ~17 s built (the autopilot's every-step test), ~5 min cold
cargo clippy --workspace --all-targets       # must stay clean; ~7 s
cargo fmt --all                              # rustfmt.toml: 120 wide, "Max" heuristics; `-- --check` to verify; ~1 s
cargo run -q -p hh-sim -- run --seed 1 --ticks 365 --policy script
cargo run -q --release -p hh-sim -- ladder   # the agent ladder: ~20 s
cargo build --profile fast -p hh-sim         # a sim player's edit loop: target/fast/hh-sim.exe, ~20 s an edit (release: 50-100 s); never for a committed read
node web/scripts/build-wasm.mjs              # -> web/src/wasm; ~80 s cold, <1 s when inputs are unchanged
node scripts/wasm-smoke.mjs                  # native = wasm on that build; ~1 s
python scripts/warning_checks.py             # warning checks: ~1 s; after a Rust change minutes (release and wasm builds, then parity and balance; --help)
cd web && npm ci && npm run dev              # the browser UI (web/README.md)
cd web && npm run wasm && npm test           # the web fast lane, ~1.5 s once web/src/wasm exists; a fresh worktree runs `npm ci` first
```

Run `hh-sim` from the repo root: its default files (`configs/`, `experiments/`,
`reference/scenarios/`) resolve from the working directory (docs/experiments.md, *Paths*);
run elsewhere it prints a load error into its output and stops. `configs/battle.json` is
compiled into hh-core (`battle::SHIPPED_JSON`): rebuild after editing it, before a read. Its
blocks map one to one onto `battle/config.rs` structs with `deny_unknown_fields`: removing a
block means removing its struct and field too.

**Test lanes.** When to run which: CLAUDE.md, *Working rules*. A test over ~3 s is marked
`#[ignore = "slow lane: ..."]` and only `cargo test-all` (or `cargo test-slow`, those alone)
runs it. A test playing a career stops once all it asserts is settled, not at a budget
(the autopilot's: 260). Both aliases (`.cargo/config.toml`) run `crates/xtask`: it builds as `cargo test`
does, then runs every test binary at once, each printed whole as it ends, then their times (a
red binary's panics sit in its block above the times, so don't tail the log short). A bare word
filters tests: `cargo test-all -p hh-core golden`. Waiting on a backgrounded run, wait on its
process or end the command `; echo EXIT $?` and wait for `^EXIT`: a guessed done-line
(`Doc-tests ...`) may never print, and the wait then runs to its timeout. To time single tests, run the test binary
itself (`<exe> --list`, `<exe> --exact <name>`), under `target/debug/build/<crate>/<hash>/out/`
(per-test times: `RUSTC_BOOTSTRAP=1 <exe> -Z unstable-options --report-time`; set on `cargo`
instead, it rebuilds everything). `cargo test` runs its binaries one after another, so the
fast lane costs the sum of each binary's slowest test; in `cli.rs` the tests holding
`view_lock` also run one after another, so a grid one of them plays already is checked there,
not played again. A fresh target dir's first build goes mostly to hh-core and hh-sim at the
test profile's `opt-level = 2`, lib and test harness each (285: ~9 min, a light job beside it); rust-lld
links no faster than the default linker here. The test, `--release` and `--profile fast` builds share
no artifacts: each one's first build is cold. `-p <crate>` alone resolves features unlike
`--workspace`, recompiling proc-macro deps (~1 min): for one test, `cargo test --workspace <filter>`.
In `web/`, e2e and qa are the browser lanes, on request only (web/TESTING.md).

**A second target dir** (a parallel helper) is set absolute:
`CARGO_TARGET_DIR="$(git rev-parse --show-toplevel)/out/target-<name>"`. wasm-pack runs cargo
in `crates/hh-wasm`, so a relative one lands there. `git apply --3way` wants index = work tree (`git add -A`).

**A private copy of a revision:** `python scripts/baseline.py <rev>` (docs/experiments.md,
*Reads against another revision*). A hand-made copy (`git archive`) needs `content/`,
`configs/` and `scenarios/` to build, and for tests also `docs/rules/README.md`,
`scripts/wasm-smoke.mjs` and `experiments/results/063_program_text_editor/`: the build
embeds them (`include_str!`).

**Rules changes.** The `golden_game` test (`crates/hh-core/src/tests/mod.rs`) pins the final
state of one fixed game (`driver.rs`'s scripted policy from the `golden_start` scenario).

- **An intended play change, in order:** bump `RULES_REVISION` (`crates/hh-core/src/lib.rs`,
  and the revision line in `docs/rules/README.md`) and add its `docs/rules-history.md` row;
  run `python scripts/set_golden.py` (a release build first: background it), which writes the
  golden constants into `crates/hh-core/src/tests/mod.rs` and `scripts/wasm-smoke.mjs` (never
  type them); then the sim players' pins (below). Before pinning, compare `hh-sim timelines
  --timelines 2` with main's (`scripts/baseline.py`): a rule can quietly stall the skilled
  player (267's first cap form took it from timeline 2 to 21 to open the Cortex).
- **What moves which constant:** the content hash moves with any byte of a `content/*.json`
  file or `configs/battle.json` (the game plays their rows; `prose*.md` and `panels.json`, the
  panels' intros and help lines, are not hashed: a text edit there moves no constant), the
  config hash with any
  `configs/baseline.json` value; the fingerprint only with play the golden game reaches. So an
  edit that plays the same (a description) runs `set_golden.py` alone: no bump, no row.
- **Removing or renaming a content id** (a quest, say): `git grep` `scenarios/` too; a
  scenario naming a missing id panics at first use and fails every test (258); a project's
  card art (`web/src/assets/projects/<id>`) moves with it (`npm run unit`).
- **The sim players' pinned games** live in `crates/hh-sim/tests/cli.rs`. Run `cargo test-all
  -p hh-sim` (failing pins write their games to `out/hh-sim-tests/`), then `python
  scripts/set_pins.py` copies them in. A red hands-off loadout test needs a new loadout, not a
  patch (a search: `experiments/results/113_handsoff_loadout_research/`): `hh-sim trace --agents handsoff --at T` shows the wall; report it.
- **The sim players need nothing regenerated** (Matt, 2026-12-03; 221): casual, medium and
  skilled are the generalist, plain heuristics with no stored strategy. The full lane
  rebuilds stale debug checkpoints into the tree (another revision, config, spec or player
  code: docs/checkpoints.md; commit them with the change). A
  `configs/baseline.json` change leaves them stale until then: the page's Set current quest
  says so in `#notice` and stays on a new game (a driver loads one with `checkpoint()` in
  `web/scripts/cdp.mjs`, which throws on that notice), so a browser check before the full
  lane runs `checkpoints make` first. The expert's stored strategies are re-searched only when Matt asks
  ([docs/strategies.md](docs/strategies.md)).
- **A param** added, removed or re-ranged: `cargo run -q --release -p hh-sim -- params
  --write` regenerates the `docs/rules/` param tables, before `cargo test-all` (a test checks
  the tables).
- **Names outside `content/`:** content ids appear in `configs/sim/`, the sim agents, tests and
  `web/scripts/e2e.mjs`, and program text in write-ups that tests read: `git grep` before
  removing or renaming. A content change re-checks the scenarios tests assert on
  ([docs/scenarios.md](docs/scenarios.md)).

**Adding to the engine:** the files each kind of addition touches are in
[docs/extending.md](docs/extending.md).

## This machine

- Windows 10, Git Bash and PowerShell. 6 cores, 12 threads. LF line endings (`.gitattributes`);
  Git Bash `grep` can't detect CRLF: use `git ls-files --eol`. `git grep` a config key with
  `-- ':!web/public'`: each checkpoint is one long line holding the config.
- Python writes cp1252 and CRLF by default (`Path.write_text` too): scripts open files with
  `encoding='utf-8', newline='\n'` or write bytes (`write_bytes(t.encode('utf-8'))`), and
  one whose stdout is redirected to a file calls
  `sys.stdout.reconfigure(encoding='utf-8', newline='\n')` first. A CRLF `content/*.json`
  file moves the content hash (178: the build embeds its bytes).
- No sampling profiler without an elevated shell (samply, the Windows Performance Toolkit),
  which conductor refuses: profile with temporary timers, 262's recipe (`instr.py` there
  wraps any statement you list, and the view's parts, then `git checkout -- crates`:
  `experiments/results/262_profiling_performance/README.md`).
- Write a multi-line edit script with the Write tool and run the file: a Git Bash heredoc
  loses a level of backslash escaping, and conductor's hooks refuse heredocs and `sed -i` that
  write files.
- Never give a cargo build or test a shell `timeout`: killed mid-compile it exits 143 and the
  next run starts over; run a cold build detached (*Build and test*).
- An agent's Bash `cd` persists into its later calls and into conductor's `start`: use absolute
  paths or `cd` inside one `&&` chain. Conductor's hooks also refuse a shell `sleep` (wait
  with `wait_for`) and a heredoc that writes a file outside `out/`.
- Windows can't replace a running exe: copy a binary to `out/` to run it while rebuilding,
  and run it from the repo root (`out/<item>/hh-sim.exe ...`; it reads `configs/` relative to
  the cwd). Python's `subprocess` on Windows needs that exe's absolute path.
  `warning_checks.py` rebuilds `target/release/hh-sim.exe`, so its parity and balance checks
  fail ("Access is denied") while that binary runs. Stopping a background shell does not
  stop a script it started: the script goes on to its next `hh-sim` and keeps the exe
  locked. PowerShell's `Get-CimInstance Win32_Process` shows it by parent id; stop that
  `bash.exe`.
- Disk: the main checkout's `target/` is only the wasm build cache (`npm run game` serves
  `web/src/wasm/`, not `target/`), and cargo keeps each superseded dependency hash beside the
  new one, so it doubles within days; deleting it costs one cold wasm build. Cleanup recipe
  and link-safe scripts: `experiments/results/169_disk_cleanup/`.
