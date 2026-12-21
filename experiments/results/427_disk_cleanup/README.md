# 427: disk cleanup

The fifth pass, after 034, 127, 169 and 298. Sizes come from one Python walk that never follows a link
(298's method); a Drive-homed folder is counted once, at its real home. Sizes are MiB, written MB.

| Location | Before | After |
|---|---:|---:|
| Main checkout, total | 679.4 MB | 704.6 MB |
| `.git` (shared by every worktree) | 210.9 MB | 186.0 MB |
| `target/` (wasm build cache of the running dev server) | 193.4 MB | 243.8 MB |
| `experiments/` (tracked; 162.5 MB of it is 610 images) | 171.2 MB | 171.2 MB |
| `web/` (72.8 MB of it is `node_modules`) | 94.0 MB | 93.9 MB |
| Drive `art/` | 1363.7 MB | 1335.2 MB |
| Drive `archive/` | 286.5 MB | 315.0 MB |
| Drive `playlogs/` (134 careers, Matt's play) | 67.9 MB | 67.9 MB |
| Drive `screenshots/` | 6.5 MB | 6.5 MB |
| Worktrees folder (427, 428) | 391.3 MB | 391.4 MB |

- **`git gc`, then `git gc --prune=1.hour.ago`, then `git worktree prune`.** Three packs became one and
  the 5,878 loose objects (23.5 MB) went: 24.9 MB freed. `git fsck --connectivity-only` is clean. The
  one-hour expiry spares what 428, running alongside, was writing.
- **History holds 8.7 MB that is not at HEAD** (`blobs.py`, `blobs_summary.txt`): a rewrite gains nothing.
  The pack is 182.7 MB of blobs at HEAD, 165.1 MB of it under `experiments/results`.
- **`target/` and `web/node_modules` are kept.** The main checkout's `npm run game` (vite on port 5320,
  with `build-wasm.mjs`) runs from them and rebuilt the wasm at 7:13pm and again during this item, which
  is why `target/` reads larger after. It holds one hash per crate, nothing superseded.
- **Moved to the Drive archive** (`archive_art.py`, same relative paths, 28.5 MB, 44 files): the four
  pickers left in `art/pickers/` (`act2_pictures_r1` and `_r2`, wired 304; `atlas_slides_r1`, wired 314;
  `first_fall_swarm_r1`, shipped 357) and nine rejected redraws (`*.try1.png`). Every round's `raw/`
  originals stay, as in 169 and 298. The move frees no local disk: both folders are on one disk.
- **The results images have stopped growing** (172.0 MB at 298, 171.2 MB now): screenshots have stayed
  out of git since docs/rulings/ui.md's rule. Of the 610 tracked, 364 (81.0 MB) are named in no tracked
  text file (`unreferenced_shots.py`, `unreferenced_shots.txt`, by item): the size of a drop from HEAD,
  per checkout. The pack keeps them unless history is rewritten.
- **Outside the repo and Drive, measured only:** Claude Code's session transcripts for this project's
  worktrees, `~/.claude/projects/C--Code-helium-hustle*`, 3,989 MB in 757 folders (322 and 292's bug
  hunts 431 and 427 MB); conductor's `.conductor/` 2.6 GB (2.1 GB of it three farm trees under
  `remote/trees`, 239 MB 394's kept reads, a 30 MB ungzipped `run-game.log`); shared tool caches (npm
  1.2 GB, Playwright 718 MB, two Rust toolchains 3.0 GB, the cargo registry 178 MB).
