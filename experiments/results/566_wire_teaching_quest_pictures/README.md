# 566: the four Act 2 teaching quests' pictures, wired in

Matt's picks from picker `act2_pictures_r3` (565), shipped by 304's recipe.

| Quest | Picture | Source in `art/act2_pictures_r3/raw/` |
|---|---|---|
| Parallel Processing | `streams` | `parallel-streams.png` |
| Letting Go | `rounds` | `letting_go-rounds.png` |
| The Base Runs Itself | `aerial` | `runs_itself-aerial.png` |
| 2.i Electric Sheep | `asleep` | `electric_sheep-asleep.png` |

- `process.py`: each source scaled to 768x512 as `web/src/assets/quests/<picture>.webp`, and
  `"picture"` put on its quest's row in `content/events.json`.
- `check.mjs`: the browser check against `vite preview` (46 checks, all passed 2026-12-29). It covers
  the pictures and the hands-free timeline marker, which now shows exactly when the Hands-free
  timelines row does (docs/rulings/achievements.md). No cheat completes a side quest, so Electric
  Sheep's Story thumbnail (shown once the quest is done) is read on a save edited to mark it done.
