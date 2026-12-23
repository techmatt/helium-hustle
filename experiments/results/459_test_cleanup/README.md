# 459: test cleanup (test performance)

What an item waits for, before and after, on a quiet box at `-j 6`. The design of the build cache
is `crates/xtask/src/cache.rs`'s header; how to live with it is
[docs/build-machine.md](../../../docs/build-machine.md), *The build cache*.

## Timings

Before is main at 78e85c14. Lanes are whole commands, built, three rounds each.

| what | command | before (s) | after (s) |
| --- | --- | --- | --- |
| fast lane | `cargo test-fast -j 6 -- --test-threads=2` | 22.4, 21.1, 25.4 | 13.8, 13.9, 13.9 |
| slow lane alone | `cargo test-slow -j 6 -- --test-threads=2` | 18.0, 18.2, 27.4 | 23.5, 23.8, 23.8 |
| full run | `cargo test-all -j 6 -- --test-threads=2` | 29.5, 30.2, 37.2 | 37.5, 37.6, 37.6 |
| web lane | `npm test` | 2.9, 2.9, 7.3 | 2.8, 2.8, 2.9 |
| fast lane, default threads | `cargo test-fast -j 6` | not taken | 8.7, 9.0, 9.1 |
| full run, default threads | `cargo test-all -j 6` | not taken | 33.0, 34.2, 34.6 |

The before's third round ran beside another project's browser.

Builds (one read each, but the edits, whose before and after were each read in their own scratch copy):

| what | before (s) | after (s) |
| --- | --- | --- |
| the lanes' build, cold | 223 (286 as the worktree's first, on a cold disk) | 147 |
| **a fresh worktree's first fast lane**, engine edited | the cold build + the lane, ~245 | 19 |
| the same, nothing edited | ~245 | 11 |
| rebuild after one hh-core function | 22 | 8 |
| after a content text | 42 | 10 |
| after the revision constant | 66 | 13 |
| `fast` profile hh-sim, cold / after an agent edit | 104 / 14 | 71 / 4 |
| the same in a fresh worktree, engine edited / not | 104 | 9 / 2 |
| the wasm, cold | 134 | 66 |
| the wasm after an engine edit | ~130 (86-88 cargo, then wasm-opt) | 8-10, a fresh worktree included |
| the full wasm (`HH_WASM_PROFILE=release`) | 134 | 124-137 |
| full run rebuilding stale checkpoints (default threads, build included) | not taken (383: 44.6) | 44.9 |
| e2e against `vite preview` | not taken (383: 148) | 160 |

## Why 453's cold build took 12 minutes

The box was at 99% CPU: 453 had 41% of it, another project 14%, conductor 10%, Defender 10%. A
`-j 3` run was replaced by a `-j 6` one part way. A cold build on a quiet box was 223 s.

## Trials that were not kept

Test profile, scratch copies; "full" is the full run's binaries at default threads.

| settings | cold | full | function / content / revision edit |
| --- | --- | --- | --- |
| kept: opt 2, LTO off | 147 | 35.7, 32.6 | 8.0 / 10.2 / 12.8 |
| 64 codegen units | 143 | 33.3, 34.8 | 8.0 / 9.6 / 13.6 |
| 16 codegen units | 141 | 38.9, 33.6 | 17.5 / 17.6 / 26.5 |

`opt-level = 1` with LTO on: 172 s cold, the fast lane 17% slower, no better on an edit.

Wasm speed, ticks a second (scripted golden game / plain advance): the full build 925 / 35.9k; the
check build 741 / 21.1k; the full build with `wasm-opt -O1` for `-O` 885 / 34.3k, built ~43 s sooner.
Every one plays the golden fingerprint `b0b0fb8e11adfddf`.

## How the cache was tried

In scratch clones: an engine edit made before a clone's first lane was built (the golden game failed,
as it should); a lane killed part way through its restore, then two clones building at once with
different `RULES_REVISION`s (each golden test saw its own); a seed of an older folder layout (refused);
`HH_BUILD_CACHE=off`.

## Per test

[tests.md](tests.md): every test over 1 s, before and after, one thread each.
