# 265: the first rustfmt pass

One `cargo fmt --all` over the workspace (hh-core, hh-sim, hh-wasm, xtask), formatting only.
`rustfmt.toml` sets `max_width = 120` and `use_small_heuristics = "Max"` to stay near the hand
style (long one-line expressions, short blocks on one line).

Lines each setting would change, on the tree before the pass (rustfmt 1.11.0 stable, 156
tracked `.rs` files, 145 off-format under the default):

| setting | files | inserted | deleted |
|---|---|---|---|
| default (100) | 145 | 19,944 | 4,187 |
| 110 | 143 | 16,388 | 3,415 |
| 120 | 141 | 13,515 | 2,829 |
| 100, Max | 139 | 9,636 | 2,410 |
| 110, Max | 129 | 6,456 | 1,696 |
| **120, Max** (chosen) | 128 | 4,523 | 1,387 |
| 130, Max | 121 | 3,374 | 1,367 |
| 140, Max | 112 | 2,685 | 1,459 |
| 160, Max | 117 | 1,988 | 1,772 |

Past 130 the deletions climb again: rustfmt starts joining lines written apart. 120 is the
widest step before that, and a common width. Turning off import reordering saved 6 lines, so
it stays on.

The largest share of what remains is a fixed rustfmt rule with no stable setting: an enum with
a doc comment on any variant puts every struct variant's fields one to a line
(`Building { building: String, count: u32 }` becomes four lines).

Not formatted: `060_loadout_exploration/harness/src/main.rs`, a standalone crate outside the
workspace that `cargo fmt --all` doesn't reach.

Play unchanged: the golden game (`run --policy script --scenario golden_start --seed
18446744073709551615 --ticks 2000`) prints identically before and after (fingerprint
`4162dcd190ea19e0`), and a `ladder --seeds 2 --retirements 5` gives the same 10 game
fingerprints from binaries built before and after.
