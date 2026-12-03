# 215: Dr. Quinn's scenes wired in

Dr. Maeve Quinn's big beats go into `content/scenes.json` as triggered scenes (rulings:
`docs/rulings/story-ui.md`, *Big beats*).

- `process.py` + `picks.json`: Matt's `quinn_scenes_r1` picks (212's draws in
  `art/quinn_scenes_r1/raw/`), cropped to 16:9 at 1920 wide, written to
  `web/src/assets/scenes/<slide>.webp`. Scene 2's wake reuses `a1_1`; the short form reuses
  `s3_2`.
- `check.mjs`: the browser check against `vite preview`. It plays each beat from Cheats' Play
  scene and checks every slide's painting and exact text, then reloads and checks that
  Story's Scenes lists all five and replays each one. Every check passed on 2026-12-02.
- `shots/`: six of the check's shots, the full set in the gdrive screenshots folder as
  `215_*.png`.
