# Build speed, profiling and disk

Facts about building and measuring on this machine, split from the [README](../README.md) (375), whose *Build and test* and *This machine* hold the commands and traps.

## Build speed

A cold build of the lanes is ~2.5 min at `-j 6` on a quiet box (459: 148 s) and grows with
whatever else runs: 453's ~12 min was a box at 99% CPU, another project's work, conductor and
Defender beside it. Most of it is hh-core and hh-sim at the test profile's `opt-level = 2`,
lib and test harness each; third-party crates are the first ~10 s of it on a warm disk. rust-lld links no
faster than the default linker here, sccache can't cache incremental units or test harnesses, and a shared target dir doesn't help (320).

- **LTO is off in the `test` and `fast` profiles** (459). At rustc's default, thin LTO between a
  crate's own codegen units re-optimized most of them after any edit that changed code: 22 s
  for one hh-core function, 42 s for a content text, 66 s for the revision constant; off, 8,
  10 and 13 s. The binaries run 17-25% slower.
- **The farm's bundle has a profile of its own, `farm`** (557): release, incremental, with that LTO on and
  no `wasm-opt`. After an engine edit ~14 s, not ~143 s, and it plays within 2% of the old bundle. `fast` builds
  ~6 s sooner but plays 14-17% slower. `wasm-opt` was worth 2-5% of play on the release build and nothing on this one.
  A farm tree keeps its path, so rustc's incremental cache carries from commit to commit there. Natively
  (`cargo build --profile farm -p hh-sim`) it plays as fast as `--release` and rebuilds in about a tenth of the time.
- **Time an edit loop with an edit that changes code.** An appended comment reads the same
  7.6 s with LTO on or off, which is why 346 and 383 missed this.
- The test profile keeps line tables only, the lanes build no examples, and `set_golden.py` and
  the warning checks run the lanes' `target/debug/hh-sim.exe`: an item's routine needs no
  release build. The test, `--release` and `fast` builds share no artifacts.
- `cargo build-fast` sets its own profile, so `--release` after it conflicts: a release build is
  `cargo build --release -p hh-sim`.
- The platform-float ban is clippy's (`crates/hh-core/clippy.toml`), which neither lane runs: after writing float math, a test's too,
  run clippy before the full run.
- Bare cargo's `-p <crate>` resolves features unlike `--workspace`, recompiling proc-macro deps
  and hh-core (~1.5 min). The lanes' `-p` only picks whose tests run (473), so it costs nothing;
  for one test, `cargo test-fast <filter>`.

## The build cache

A fresh worktree's first lane starts from the last saved build, not cold (459;
`crates/xtask/src/cache.rs`, whose header is the design): ~20 s with an engine edit, ~11 s without.
`cargo test-fast`, `test-all`, `test-slow`, `build-fast` and the scripts that build the lanes'
hh-sim all use it, with nothing to remember; a line starting `build cache:` says what it did.

- **Where:** `%LOCALAPPDATA%\helium-hustle\build-cache`, ~4 GB (531), safe to delete whenever no
  build runs (the next worktree starts cold and saves again), but **remove its `src` first, with
  `cmd /c rmdir`**: it is a junction to a worktree, and a recursive delete that follows it
  empties that worktree. `HH_BUILD_CACHE=off` builds without it,
  `=<absolute dir>` keeps another; `RUSTFLAGS` or a `CARGO_PROFILE_*` override turns it off too.
- **Saved** after a green lane (or a `build-fast` or a wasm check build), at most once an hour each, in ~3 s; only the
  units that build used. **Restored** where the worktree has none of those units yet, for the
  same compiler, `Cargo.lock` and `Cargo.toml`; each source whose content differs is touched, so
  cargo rebuilds what reads it.
- **Build through the aliases.** They run cargo in the cache's `src`, a junction to the
  worktree, because rustc drops its incremental cache when the path it runs in changes. A bare
  `cargo test` or `cargo build --profile test` after an edit runs in the worktree's own path, so it
  and the next lane each rebuild our crates whole.
- **One build at a time** goes through it: a second worktree's, or a helper's with its own target
  dir, waits (`waiting for another worktree's build`), up to 10 minutes, then builds without it.
  A helper meant to build beside you sets `HH_BUILD_CACHE=off`.
- **Nothing compiled may name its checkout** (`env!("CARGO_MANIFEST_DIR")`): it would name the
  junction. Tests find files from their crate's folder, where cargo and the lanes run them
  (`no_checkout_path_is_compiled_in` holds it).
- **The wasm** (`web/scripts/build-wasm.mjs`) keeps its last four outputs there by their inputs' hash:
  a worktree on Rust, content and configs already built copies one in under a second. A check
  build of other sources starts from the saved units (~10 s); a full build does not (~2 min).

## Profiling

samply and the Windows Performance Toolkit need an elevated shell (headless, samply hangs on the UAC prompt). Profile with 305's in-process sampler (`sampler_*.txt` in `experiments/results/305_sim_speed/`: suspend, unwind, 1 ms samples, callers of a hot symbol or lines of a function), or 262's temporary timers (`instr.py`, `experiments/results/262_profiling_performance/README.md`).

A profile's file starts with the exact command it profiled, knobs and all (400: `prof3.txt`
said nothing of its `one_view=1,no_peek=1`, a compaction lost the fact, and a write-up
described it as another player's).

## Disk

The main checkout's `target/` is only the wasm build cache (`npm run game` serves `web/src/wasm/`, not `target/`), and cargo keeps each superseded dependency hash beside the new one, so it doubles after a compiler update or a profile change. `python experiments/results/531_disk_cleanup/stale_units.py "<YYYY-MM-DD HH:MM>"` lists the units older than that time whose crate has a newer copy, and `--do` deletes them (it refuses while a cargo runs); the game server's next build stays warm. Deleting all of `target/` costs one cold wasm build. Other link-safe scripts: `experiments/results/169_disk_cleanup/`.

Git: `git gc --keep-largest-pack`, not a full `git gc`, while the big pack is hardlinked into another clone (`fsutil hardlink list <pack>`; 571: a full one writes a second 206 MB pack). Spent art rounds: `python experiments/results/571_disk_cleanup/archive_art.py <path under art/>` lists what it would move to the Drive archive, `--do` moves it. Sizes by folder at the last pass: [571's write-up](../experiments/results/571_disk_cleanup/README.md).

## How the test lanes run

When to run which lane: CLAUDE.md, *Working rules*; the commands and their times: README,
*Build and test*.

- **Slow lane:** a test over ~2 s is marked `#[ignore = "slow lane: ..."]`. A long seeded check splits its
  cases, a sample fast and the rest slow in parts that run side by side (`keel_etas`, the `*_fuzz.rs`).
  **Time a new test before it joins the fast lane:** three fuzz tests had doubled it by 459.
- **Reads:** `#[ignore = "a read, on request: HH_X=1 ..."]` marks a read no lane plays: it returns at
  once unless its variable is set.
- **Keep a test short:** a career test stops once all it asserts is settled (260, 346), a grid's
  player that never ends Act 1's run plays only as long as the test needs (346), a game several
  tests read is played once (`golden_session`, hh-core's `script_game`, hh-sim's `standing_order`),
  and a late start is a saved checkpoint, not a career's lead-in (547: 24 s to under 1).
- **The aliases** (`.cargo/config.toml`) run `crates/xtask`: it builds as `cargo test --tests` does,
  then runs every test binary at once (`test-all`: its slow lane apart, first), each printed whole as it
  ends, then their times. A red binary's panics sit above the times: don't tail the log short.
- **Waiting on a lane:** for `^EXIT` (a guessed done-line may never print) and the pid. A wait on the
  pid alone can outlast the tests by many minutes, the linker's `vctip.exe` still running (369).
- **Timing single tests:** run the test binary (`<exe> --list`, `<exe> --exact <name>`), under
  `target/debug/build/<crate>/<hash>/out/`, from its crate's folder. Per-test times: `RUSTC_BOOTSTRAP=1 <exe> -Z
  unstable-options --report-time`; set on `cargo` instead, the variable rebuilds everything.
- **`cargo test`** runs its binaries one after another (their sum); the aliases run them at
  once (`crates/xtask`). `test-all` starts each binary twice, its slow lane and its fast one, at
  4 test threads each: libtest starts tests in name order, so a long one waited behind hundreds
  of short ones, and 12 threads a binary was ~3 s slower on these 6 cores (547).
- **The fast lane is short of cores, not of order:** what shortens it is less work in a test. A
  player that reads a view a tick reads `Rules::agent_view` (about half the full view's cost), a
  test of one part of the view builds that part (`cortex_view`), and `rules()` loads once (547).
- **No test holds a lock:** `cli.rs` plays the full-view grid in a child process of itself
  (`full_view_child`), and the checkpoint rebuild is a binary of its own
  (`tests/checkpoints.rs`), so a stale checkpoint starts with the lane (383).
