# 571: disk cleanup

The seventh pass, after 034, 127, 169, 298, 427 and 531. Sizes are MB (10^6 bytes), from one Python
walk that never follows a link; a Drive-homed folder is counted once, at its real home.

| Location | Before | After |
|---|---:|---:|
| Main checkout, total | 746.9 | 790.9 |
| `.git` (shared by every worktree) | 261.8 | 247.6 |
| `target/` (the game server's wasm build cache) | 188.4 | 246.6 |
| `experiments/` (tracked) | 182.9 | 182.9 |
| `web/` (76.3 of it `node_modules`) | 99.7 | 99.7 |
| Drive `art/` | 1460.4 | 1442.1 |
| Drive `archive/` | 330.3 | 348.5 |
| Drive `playlogs/` | 141.1 | 141.1 |
| Drive `screenshots/` | 14.6 | 14.6 |

- **`target/` grew because the game server rebuilt the engine during the pass** (570 had just landed).
  531's `stale_units.py` finds nothing superseded in it.
- **`git gc --keep-largest-pack`** freed 14.2 MB. The 206 MB pack is hardlinked into another session's
  local clone, so a full `git gc` would have written a second 206 MB pack while the clone kept the old
  one. Check first with `fsutil hardlink list <pack>`. The 26.8 MiB still loose is unreachable
  objects, which git expires at two weeks.
- **`archive_art.py`** (takes its paths as arguments, lists unless `--do`) moved the picker
  `act2_pictures_r3`, wired in 566, and that round's six rejected redraws to the Drive archive: 18.2 MB.
- **History beyond HEAD is 31.3 MB** of 218.5 MB of blobs.
- **427's `unreferenced_shots.py` needs a full checkout:** it stops on the first image a conductor
  worktree leaves out.
- **Outside the repo and Drive, measured only:** Claude Code's transcripts for this project, 1,741 MB in
  124 folders (5,135 MB at 531); the build cache, 3,750 MB.
