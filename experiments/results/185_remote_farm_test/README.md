# 185: the arc searches on the farm, and the Telescope re-sized (rules 60)

## The farm

- **Proof batch:** humanist step 0 (376 cases, `proof_args.txt`). The same bytes came out three
  times, sha256 `d98849a7…`, and both fingerprints matched (`rules 59 content cc3469a9399461eb
  plans cdb578c005326aec cases 8a96bd073c7880dd`):

  | Run | Where its shards ran | Job wall |
  |---|---|---|
  | `proof_step_native_only.log` | main box 47 (the wasm bundle was still building: 75 s cold, so the 39 s job never reached the browser) | 39 s |
  | `proof_browser_same_box.log` | headless Chrome on this box 22 (wasm), main box 25 | 28 s |
  | `proof_laptop.log` (`--at 5ef049f`) | Matt's Work laptop 21 (wasm), same-box Chrome 17, main box 9 | 19 s |
  | local `hh-sim farm`, one thread | the main box | 100 s |

- **Searches** (`search_<axis>_farm.log`): 4:45-5:12pm, the three axes at once.
  - 54 farm jobs: 2,148 shards on the same-box Chrome worker and 352 on the main box.
  - Every shard was credited: no gate failures and no failed shards.
  - The laptop joined at 5:14pm, after the searches ended, and ran its shards in the
    `--at` proof.
  - The 8-case fresh checks stayed local (`local_below_seconds`).
- **Timing.** The box was loaded (Matt's messages 5604 and 5617), so these are ratios only.
  - 54 steps took ~27 min wall, against ~40 min for 184's local rate (~44 s a step on 6
    threads).
  - The farm used up to 18 threads on this 12-thread box: 6 main slots, plus the same-box
    Chrome tab, which joined at 4 cores and was raised by the broker to 12 Web Workers
    (its worker logs show slots 0-11; 187's audit).

## The searches (`search_<axis>.md`)

`hh-sim search --arc --tier axis_<axis>_skilled --seeds 8 --first-seed 100 --steps 30 --farm DIR`.

| Axis | Local best at step | Funded score, step 0 → best | Fresh 1100-1107 | Written |
|---|---|---|---|---|
| Humanist | 16 | 22,491 → 48,827 | arc 7 of 8, run-1 projects 7 of 16 | `--force` (run-1 projects short, as 180's humanist) |
| Rationalist | 21 | → 56,661 | arc 6 of 8 | yes |
| Nationalist | 14 | → 46,739 | arc 7 of 8 | yes |

- **The plans were written afterwards,** by a local `--start <best> --steps 1 --write`
  replay. Its scores equal the farmed ones.
- **Circuits are every axis's min term.** Run 3 funds about 125-140 circuits on most seeds,
  and about 560 on the few where the build-out reaches more fabricators.
- **Run 3's credit engine** (`fresh_3252_3259.txt`, *Run 3's output*):
  - **Humanist and Nationalist:** He-3 launches, 5.4-6.3 credits a day, 35-47% of it
    launch pay.
  - **Rationalist:** a flat 4.8 credits a day on every seed with no launches (its run-3
    refinery count is 0), so a non-He-3 route. That pace matches command income, but which
    command was not traced.

## Re-size (`size_3244_3251.txt`, `--bank`)

Net run-3 funding is the *capstone paid* column less run 2's post-rank-5 tail (*After rank
5*). For each axis, take the lower-quartile seed (2nd lowest of 8) × 0.85; the cost is the
least of the three, rounded to two significant figures:

| Resource | Humanist | Rationalist | Nationalist | Cost (was) |
|---|---|---|---|---|
| Credits | 3,997 | 3,989 | 3,455 → 2,937 | **2,900** (2,900) |
| Titanium | 452 | 1,692 | 375 → 319 | **320** (570) |
| Circuits | 137 | 125 → 106 | 135 | **110** (1,250) |
| Science | 2,293 | 2,000 → 1,700 | 2,233 | **1,700** (800) |

All four costs sit under the sanity floor (8,000, 2,000, 2,000 and 3,000), which is reported
here, not used as a bound (180).

## Fresh read, no `--bank` (`fresh_3252_3259.txt`, seeds 3252-3259)

| Axis | Telescope done | Run | Run-3 day |
|---|---|---|---|
| Nationalist | 8 of 8 | 3 | 1,084-1,256 |
| Humanist | 8 of 8 | 3 | 1,093-1,267 |
| Rationalist | 7 of 8 | 3 | 1,167-1,176. On seed 3254 run 1 missed Lunar Cartography, run 2 missed rank 5 (59%) and run 3 reached it on day 1,530, too late to fund it |

Parity flags in the same read:
- humanist's run-2 day is 24% over the mean;
- nationalist and rationalist each finish run 1's projects on 7 of 8 seeds.
