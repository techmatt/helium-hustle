# 308: farm careers

`hh-sim farm` and the farm's wasm bundle rebuilt for careers (docs/farming.md), to the
`[remote]` contract in the control folder's conductor.toml. No rules change; revision 112.

## The proof read: 296's batch shape, farmed against local

`handsfree --timelines 8`, the shipped set and `--reference`, seeds 1-12 (dev seeds: a
tool-equivalence check, no measured claim). Commit c16ef91, laptop joined (browser, 8 cores),
main box 6 slots. Local = 296's way, `hh-sim handsfree --seeds 1,...,12 --timelines 8 --threads 3`.

| Read | Farmed (`farm-seeds`) | Where the shards ran | Local, 3 threads | Table |
|---|---|---|---|---|
| Shipped set, 12 seeds | **25.4 s** | laptop 8 (wasm, ~14.6 s a career), main box 4 (native, ~22.8 s) | 89.0 s | identical |
| `--reference`, 12 seeds | **69.8 s** | laptop 6 (wasm, ~56.6 s), main box 6 (native, ~66.3 s) | 210.7 s | identical |
| Shipped set, 6 seeds (first farm of the commit) | 202.8 s | main box 6 | | identical seeds 1-6 |
| `--reference`, 6 seeds | 69.4 s | main box 6 | | identical seeds 1-6 |

After the diff review's fixes (commit b6fee7a), a `timelines` read too: `timelines --timelines 2`,
seeds 1-12, against 258's way (`hh-sim timelines --seed S` per seed, three at a time;
`local_tl.sh` here):

| Read | Farmed | Where | Local, 3 at a time | Table |
|---|---|---|---|---|
| `timelines --timelines 2`, 12 seeds | 118 s (64 s of it waiting for a cold bundle build) | laptop 6 (wasm, ~14.4 s), main box 6 (native, ~10.2 s) | 37.4 s | identical |
| same, the next two commits (bundle rebuilt warm) | 55 s, 56 s (36-37 s waiting) | laptop 6, main box 6 | | identical |

"Identical": `hh-sim farm --table` of the farmed file equals the local run's stdout with each
`, N.Ns` wall-time token removed (its only difference), and the farmed file equals a native
`hh-sim farm --threads 3 ... --seed 1 --games 12` byte for byte, wasm shards included. The
6-seed jobs' records equal the 12-seed jobs' first six lines. Script: `local.sh` here.

- **A job of `main_slots` shards or fewer stays on the main box** while the board ranks the
  main box as fast a core as the laptop: both 6-seed jobs ran there whole. With 12 the laptop took
  6 and 8. Now that the board has measured the laptop faster a core (14.6 s against 22.8 s on
  a program career; 56.6 against 66.3 on a reference one), a smaller job may go to it too:
  placement uses that measured ratio.
- **The first farm of each commit pays for the bundle**: ~100 s cold, ~36 s warm (any commit,
  a doc-only one too: the job key is the commit), while the main box waits up to 90 s, then runs
  alone. Later jobs on the same commit start at once. So a short read (under about a minute
  locally) farmed straight after a commit loses to a local run (118 s and 55 s against 37 s);
  a long one wins even cold (reference: 70 s against 211 s). Farm a batch of reads after one
  commit, not a commit per read.
- **The laptop's wasm is faster a core than the main box's native on program careers** (14.6
  against 22.8 s), slower on generalist Act 1-2 ones (14.4 against 10.2 s); the main box runs
  6 at once.
- **The fingerprint** (`hh-sim farm --fingerprint`, ~1 s native, ~1 s on the laptop) passed
  the gate first time: `rules 112 content 196528d50ecbc689 files a18354cb85da0b66 careers
  8ffd6413a2b763a6 61abb9c43968c804`.

## Shard sizes (`[remote]`, the planner's)

| Key | Now | Want | Why |
|---|---|---|---|
| `shard_seeds` | 1 | 1 | careers are 15-70 s and uneven (a win stops one early): one a shard keeps the tail short |
| `seed_seconds` | 30 | 30 | between a program career (~15-23 s) and a reference one (~56-66 s, 8 timelines); it only sizes the local check and the first rate, then the job measures its own |
| `main_slots` | 6 | 6 | reference careers ran ~66 s each at 6 at once; the local run at 3 threads averaged ~53 s a round of 3 (early wins included): a career slows maybe a quarter at 6, and twice as many run |

## Seen on the way (not this item's to fix)

- **The shipped set no longer wins in 8 timelines** on seeds 1-12 (mean score 9.00: no win;
  296 had every seed winning in timeline 2 at revision 106), while the generalist wins in 4 of
  12 (mean 8.00). Main's build (b497341) plays seeds 1 and 3 to the same text, so the change
  came with the rules since 296 (revisions 107-112), not with 308.
