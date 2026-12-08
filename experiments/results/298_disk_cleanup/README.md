# 298: disk cleanup

This is the fourth pass, after 034, 127 and 169. Every size comes from a Python walk that never follows a link
(`measure.py`, output in `sizes_before.json` and `sizes_after.json`). A Drive-homed folder is counted once, at its
real home. `blobs.py` writes `blobs_summary.txt`: the history blobs and the commit that added each one.
`webp_estimate.py` writes `webp_estimate.txt`: what re-encoding the results screenshots would save.

| Location | Before | After |
|---|---:|---:|
| Main checkout, total | 714.3 MB | 700.4 MB |
| `.git` (shared by every worktree) | 236.0 MB | 185.5 MB |
| `target/` (wasm build cache of the running dev server) | 203.5 MB | 240.1 MB |
| `experiments/` (tracked; 155 MB of it is 533 PNGs) | 172.0 MB | 172.0 MB |
| `web/` (76.3 MB of it is `node_modules`) | 94.1 MB | 94.1 MB |
| Drive `art/` | 1286.3 MB | 1236.4 MB |
| Drive `archive/` | 250.5 MB | 300.4 MB |
| Drive `playlogs/` | 9.9 MB | 9.9 MB |
| Worktrees folder (298, 299) | 385.6 MB | 386.7 MB |

- **`git gc`, then `git gc --prune=1.hour.ago`, then `git worktree prune`.** Four packs became one, and the
  3060 loose objects (41 MB, unreachable pre-rebase copies of item commits that gc keeps for two weeks)
  were dropped. The shorter expiry spares objects an item running alongside might still be writing.
- **History holds only 8.6 MB that is not at HEAD**, so a rewrite would gain nothing. The pack is 177.6 MB of
  blobs still at HEAD, and 161 MB of that is `experiments/results` screenshots.
- **`target/` is kept.** It holds one hash per crate (nothing superseded), and the main checkout's
  `npm run game` (vite on port 5320, running since Dec 1) rebuilt it at 2:08pm. My before-reading caught that
  build mid-way, which is why the after-reading is larger. Deleting it would buy one cold build, and it
  would regrow to the same size.
- **Moved to the Drive archive** (`archive_art.py`, same relative paths, 49.9 MB, 343 files):
  - every picker under `art/pickers/` (all 13 rounds are picked and wired: 176, 215, 241, 261, 275; or
    superseded: `ship_art_r1` by `space_art`, and `swarm_art` by `first_contact_art_r2`);
  - the six rejected redraws (`*.try1.png`).

  Every round's `raw/` originals stay, as in 169, because a re-cut works from them.
- **Re-encoding the screenshots** (the 291 PNGs over 200 KB, 124.9 MB in all):
  - lossless WebP gives 90.7 MB;
  - WebP at quality 90 gives 43.9 MB.
