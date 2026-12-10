# 320: build and test speed

Dec 10, 7:58am-8:25am. Before is main at 75a2512; after is this item's change. Every time
is an **upper bound on a shared box**: no other item ran beside these reads, but nothing
held a quiet lock. Builds at `-j 6` under `nice -n 10`, test binaries at `--test-threads=2`
(the executor thread cap). Raw lines: the item's `out/320_build_test_speed/times.txt`.

## Wall times

| Read | Command | Before | After |
|---|---|---|---|
| Cold build, fresh target dir, `-j 6` | the lanes' build (`cargo test --workspace --no-run`; after, `--tests`), `--timings` | 234 s | 184 s |
| Cold build, `-j 3` | the same, after only | | 282 s |
| Warm, nothing changed | the same | 0.2 s | 0.2 s |
| Warm, `content/commands.json` touched | the same | 8.4 s | 6.4 s |
| Warm, `hh-sim/src/lib.rs` touched | the same | 5.3 s | 3.3 s |
| Fast lane, built | `cargo test-fast` | 20.8 s | 21.0 s |
| Slow lane, built | `cargo test-slow` | 29.5 s | 29.6 s |
| Full run, built | `cargo test-all` | 36.6 s | 36.2 s |
| `set_golden.py`, lanes built, no release yet | `python scripts/set_golden.py` | 96.3 s (cold release) | 1.6 s |
| `set_golden.py`, warm | the same | 1.6 s | 1.6 s |
| `set_golden.py` after a content touch | the same | 82.2 s (release rebuilds hh-core whole) | 6.7 s |
| `set_golden.py`, nothing built at all | the same | (96.3 s, above) | 98.5 s (shared with the lanes after) |
| `hh-sim balance` (the warning check) | release exe vs the lanes' exe | 21 s | 22 s, the same output |

The cold build's drop changes three things at once (line tables only, no examples, no empty
test harnesses), so the table does not split the 50 s between them. In the `--timings` units,
CPU fell from 715 s to 533 s: the opt-level-2 units each fell about a fifth (hh-core lib 109 to
91 s, hh-core's tests 195 to 158 s, hh-sim's tests 114 to 81 s) and the three examples (48 s)
went.

## What a cold build is made of (after)

The critical path is hh-core's lib (91 s) then hh-sim's lib tests (81 s), which wait for
hh-core's whole rlib; hh-core's own tests (158 s) run beside them. The 56 third-party units
take 56 s of CPU and are all done 13 s in. A shared target dir or sccache could save at most
those 13 s. Our own crates miss sccache too: their units are incremental, and their test
harnesses are bins, which sccache doesn't cache. A shared target dir would also make items
running side by side wait on cargo's build lock and overwrite each other's unhashed
`target/*/hh-sim.exe`.

The lanes, once built, are bound by single tests: the slow lane by the autopilot's
every-step test (~27 s alone), the rest by the `cli.rs` binary, whose longest test is
`a_game_is_the_same_whatever_the_thread_count` (~12 s). Nothing here changes them.

## A content-text item like 318, Rust side, at `-j 6`

Before: cold lanes 234 s + fast lane 21 s + `set_golden.py` 96 s (cold release) + full run 45 s
(its 8 s rebuild after the content edit, then 37 s) + balance 21 s: ~7 min, and each further content edit added ~2.5 min (release 82 s, the
lanes' rebuild, the full run). After, with P1's rule (fast lane plus `set_golden.py` for a
text-only edit): 184 + 21 + 2 + 22 s: ~4 min, and each further edit ~35 s. The wasm build the
parity check and the web lane need is unchanged by this item.
