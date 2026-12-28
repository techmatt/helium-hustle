# 531: disk cleanup

The sixth pass, after 034, 127, 169, 298 and 427. Sizes are MB (10^6 bytes; 427's were MiB), from one
Python walk that never follows a link; a Drive-homed folder is counted once, at its real home.

| Location | Before | After |
|---|---:|---:|
| Main checkout, total | 1003.7 | 760.6 |
| `.git` (shared by every worktree) | 235.5 | 227.4 |
| `target/` (the game server's wasm build cache) | 476.3 | 241.3 |
| `experiments/` (tracked) | 180.9 | 180.9 |
| `web/` (76.3 of it `node_modules`) | 98.7 | 98.7 |
| Drive `art/` | 1403.3 | 1403.3 |
| Drive `archive/` | 330.3 | 330.3 |
| Drive `playlogs/` | 132.4 | 132.4 |
| Drive `screenshots/` | 14.6 | 14.6 |

- **`stale_units.py` deleted 290.3 MB from `target/`:** 56 units superseded by a compiler update and by
  changed `hh-*` hashes, each crate with a newer copy. The folder reads only 235 MB smaller because the
  game server's build was still writing when the first walk ran. Afterwards the release wasm `cargo build`
  was fresh in 0.1 s and the server still answered.
- **`git gc`** made three packs one. The 18 MB still loose is unreachable commits under two weeks old
  (rebased branches): git expires them itself.
- **History beyond HEAD is 28.0 MB** of 212.2 MB of blobs, 7.6 MB of it `references/feedback/` pictures
  committed before that folder was ignored.
- **Nothing moved:** `art/pickers/` is empty and no rejected redraw (`*.try*`) is left outside the archive.
- **Tracked result images** are where 427 left them: 610, 81.0 MiB of them named in no tracked text file.
- **Outside the repo and Drive, measured only:** Claude Code's transcripts for this project, 5,135 MB in
  735 folders; the build cache, 4,143 MB.
