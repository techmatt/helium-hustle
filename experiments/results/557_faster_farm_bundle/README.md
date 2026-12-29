# 557: a faster farm bundle build

The farm's bundle now builds with cargo's `farm` profile (release, incremental, LTO between a crate's
own codegen units left on) and without `wasm-opt`. After a one-function engine edit it is ready in
14 s, not ~143 s, and it plays within 2% of the old one. Rules 243, Dec 29.

## Each build

| build | cargo after an edit | `wasm-opt` | ready | cold cargo | timelines, s a career | handsfree, s a career | speed |
|---|---|---|---|---|---|---|---|
| release, `-O` (the old build) | 86 | 57 | ~143 | 92 | 19.8 | 14.7 | 1 |
| release, `-O1` | 86 | 10 | ~96 | 92 | 20.0 | 15.3 | 0.96-0.99 |
| release, no `wasm-opt` | 86 | 0 | ~86 | 92 | 20.2 | 15.5 | 0.95-0.98 |
| **`farm`, no `wasm-opt`** (chosen) | 13.4 | 0 | **~14** | 105 | 19.7 | 15.0 | 0.98-1.01 |
| `farm`, `-O1` | 13.4 | 10 | ~24 | 105 | 19.8 | 15.0 | 0.98-1.00 |
| `fast`, no `wasm-opt` (the page's check build) | 7.3 | 0 | ~8 | 72 | 22.9 | 17.2 | 0.85-0.86 |
| `fast`, `-O1` | 7.3 | 10 | ~17 | 72 | 22.3 | 16.9 | 0.87-0.89 |
| `fast`, `-O` | 7.3 | 32 | ~40 | 72 | 21.6 | 16.2 | 0.91-0.92 |
| `fast` at 16 codegen units, no `wasm-opt` | 11.1 | 0 | ~12 | 71 | 22.2 | 17.0 | 0.87-0.89 |
| `fast` at 16 codegen units, `-O1` | 11.1 | 7 | ~19 | 71 | 21.8 | 16.7 | 0.88-0.91 |

- Seconds. Builds: `-j 6` at below-normal priority, a changed constant in one `hh-core` function
  (`fit_round`), three rounds with the four profiles alternating (spread under 3 s); cold builds and
  `wasm-opt` once each. The box was at 5-20% before each.
- Play: one core, Node 24, one seed (4031) of `timelines --timelines 2 --player skilled --ideology
  nationalist` (one round) and of `handsfree --timelines 4` (two rounds, equal within 0.4 s), builds
  alternating. Careers a minute a core: 60 over the seconds (old 3.0 and 4.1, `farm` 3.0 and 4.0).
- In the laptop's browser tab, on the same six seeds of the real farm below: 377 s of core time with the
  old bundle, 381 s with the new.
- Every bundle gave the same output bytes and the native fingerprint
  (`rules 243 content 435ec8e3a93e9626 files 02f42c03761d098e careers cd49a5290137799a bc07bcb1f2bce033`).

**Other edits** (`-j 3`, another item running: upper bounds). A content text: `farm` 24-26 s, `fast` 7 s.
The revision constant: `farm` 22-39 s, `fast` 9 s, the release build 128 s before its `wasm-opt`.

## Break-even

A commit whose farms take T of wall time, with the laptop making a share q of the throughput, takes
`build + T / (1 - q (1 - speed))`. Conductor's kept job records before this item hold 51 commits; 29 used the laptop,
for about half of their seeds. T there, each commit's farm time less the 90 s its first call could wait for
the bundle: 184 / 393 / 939 s (quartiles), 69 s at least and 3,708 s at most. Break-evens are at q = 0.5.

| against `farm` | ready sooner or later | break-even T | of the 29 commits, better on |
|---|---|---|---|
| release, `-O` (old) | 129 s later | ~17,000 s (4.7 hours), at `farm` 1.5% slower; an upper bound, as the main box starts alone after 90 s | 0 |
| release, `-O1` or none | 72-82 s later | never: it plays no faster | 0 |
| `farm`, `-O1` | 10 s later | never: it plays no faster | 0 |
| `fast`, `-O1` or `-O` | 3-26 s later | never: it plays slower | 0 |
| `fast` at 16 units, `-O1` | 5 s later | never: it plays slower | 0 |
| `fast` at 16 units, no `wasm-opt` | 2 s sooner | ~36 s | 0 |
| `fast`, no `wasm-opt` | 6 s sooner | ~90 s: below it `fast` wins, by up to 6 s | 2 |

Summed over the 29 commits, builds and play: `farm` 22,254 s, `fast` 23,365, the old build 25,850.

After a content or revision edit `fast` is 13-30 s sooner, so its break-even is a few minutes. That is
worth at most half a minute, on short reads that the docs already send to a local run: one build for every read.

## The real farm

`farm-seeds --at` a fresh commit (one `hh-core` function edited), 12 seeds of `timelines --timelines 4
--player medium --ideology nationalist` (7387-7398, spent by 555), in this order:

| arm | call to finish | bundle ready | main box waited | output |
|---|---|---|---|---|
| old build | 310 s | 137 s | 90 s, then started alone | `4153a04743f9` |
| new build, the farm tree's first | 274 s | 99 s | 90 s, then started alone | same |
| **new build, the tree warm** | **190 s** | 14 s | 17 s | same |
| old build | 326 s | 148 s | 90 s, then started alone | same |

A local native run of the seeds gives the same bytes, as does 555's kept read.

## What the rest of the call is

Conductor builds one after the other, never together: `native_build`, the native fingerprint, then the
bundle, whose key needs that fingerprint. So neither build slows the other, and of the 190 s about 100 s
is `native_build` (a release `hh-sim`).

The same profile does for it what it did for the bundle. At `-j 3` after a one-function edit: release 154-159 s,
`farm` 16-17 s (upper bounds, as above). Play is the same speed (timelines 15.5 s against 15.7, handsfree 12.3 against 12.5) and the same bytes.
Two lines of `[remote]` would take it, both conductor's to change:

```toml
native_build = ["cargo", "build", "--profile", "farm", "-p", "hh-sim"]
native = ["target/farm/hh-sim.exe", "farm", ...]        # and `fingerprint` alike
```

By this table's numbers the 190 s call would then take about 105 s.
