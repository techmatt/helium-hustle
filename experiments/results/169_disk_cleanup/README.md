# 169: disk cleanup

Third pass after 034 and 127. Every size is a Python walk that never follows a link
(`measure.py`; `sizes_before.json`, `sizes_after.json`); the shared tool caches were sized
with 127's `caches.py`. History's largest blobs: `blobs.py` → `blobs.txt`.

| Location | Before | After |
|---|---:|---:|
| Main checkout, total | 657.7 MB | 256.6 MB |
| `target/` | 392.5 MB | 0 |
| `.git` | 95.1 MB | 86.5 MB |
| `experiments/` (tracked; 83.6 MB of it 355 images) | 85.3 MB | 85.3 MB |
| `web/node_modules` | 76.3 MB | 76.3 MB |
| Drive `art/` | 613.2 MB | 580.0 MB |
| Drive `archive/` | 217.3 MB | 250.5 MB |

- **Deleted** `C:\Code\helium-hustle\target` (392.5 MB, 815 files, no links;
  `rmtree_safe.py`). It had doubled from 127's 193 MB: cargo's build-dir layout keeps each
  superseded dependency hash (2 to 6 per crate) beside the current one. It is only the wasm
  build cache: the running `npm run game` serves `web/src/wasm/`, and the next build (the dev
  server's watcher on an engine change, or `npm run wasm`) rebuilds it cold.
- **`git gc` + `git worktree prune`**: 2446 loose objects (23 MB) packed, `.git` 95.1 → 89.9 MB.
  A second `git gc --prune=now` dropped the 646 unreachable loose objects gc's two weeks kept
  (pre-rebase copies of item commits, 3.2 MB): `.git` 86.5 MB (`sizes_after.json` predates it).
- **Moved to the Drive archive** (`archive_art.py`, same relative paths, 33.2 MB): the shipped
  pickers `pickers/adversary_art_r2` (160) and `pickers/ideology_art_r2` (157), the empty
  `pickers/adversary_art_r1`, and the rejected round's originals `adversary_art_r1/raw`.
  Every shipped round's `raw/` originals stay: they are what a re-cut works from.
- **History holds nothing to drop**: every one of the 25 largest blobs is still in HEAD (all
  `experiments/results/*` screenshots, 6.2 MB the largest, 029's contact sheet).
