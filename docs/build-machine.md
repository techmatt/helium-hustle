# Build speed, profiling and disk

Facts about building and measuring on this machine, split from the [README](../README.md) (375), whose *Build and test* and *This machine* hold the commands and traps.

## Build speed

A fresh target dir's first build goes mostly to hh-core and hh-sim at the test profile's `opt-level = 2`, lib and test harness each; third-party crates are ~13 s of it, so a shared target dir or sccache would save little (and our crates' incremental and test-harness units are what sccache can't cache). 320 (`--timings`, nothing beside it): 184 s at `-j 6`, 282 s at `-j 3` (`-j 2` and a load beside it: 285 saw ~9 min), so a cold build's time is mostly its job count. The test profile keeps line tables only, the lanes build no examples, and `set_golden.py` and the warning checks run the lanes' `target/debug/hh-sim.exe` (as fast as release for a golden game or `balance`): an item's routine needs no release build. rust-lld links no faster than the default linker here. The test, `--release` and `--profile fast` builds share no artifacts: each one's first build is cold. `-p <crate>` alone resolves features unlike `--workspace`, recompiling proc-macro deps (~1 min): for one test, `cargo test --workspace <filter>`.

## Profiling

samply and the Windows Performance Toolkit need an elevated shell (headless, samply hangs on the UAC prompt). Profile with 305's in-process sampler (`sampler_*.txt` in `experiments/results/305_sim_speed/`: suspend, unwind, 1 ms samples, callers of a hot symbol or lines of a function), or 262's temporary timers (`instr.py`, `experiments/results/262_profiling_performance/README.md`).

A profile's file starts with the exact command it profiled, knobs and all (400: `prof3.txt`
said nothing of its `one_view=1,no_peek=1`, a compaction lost the fact, and a write-up
described it as another player's).

## Disk

The main checkout's `target/` is only the wasm build cache (`npm run game` serves `web/src/wasm/`, not `target/`), and cargo keeps each superseded dependency hash beside the new one, so it doubles within days; deleting it costs one cold wasm build. Cleanup recipe and link-safe scripts: `experiments/results/169_disk_cleanup/`.

## How the test lanes run

When to run which lane: CLAUDE.md, *Working rules*; the commands and their times: README,
*Build and test*.

- **Timing single tests:** run the test binary (`<exe> --list`, `<exe> --exact <name>`), under
  `target/debug/build/<crate>/<hash>/out/`. Per-test times: `RUSTC_BOOTSTRAP=1 <exe> -Z
  unstable-options --report-time`; set on `cargo` instead, the variable rebuilds everything.
- **`cargo test`** runs its binaries one after another (their sum); the aliases run them at
  once (`crates/xtask`).
- **No test holds a lock:** `cli.rs` plays the full-view grid in a child process of itself
  (`full_view_child`), and the checkpoint rebuild is a binary of its own
  (`tests/checkpoints.rs`), so a stale checkpoint starts with the lane (383).
