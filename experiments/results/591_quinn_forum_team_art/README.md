# 591: the Forum's third slide shows Dr. Quinn's team

Round `quinn_forum_r2` for slide `s1_3`: six paintings of Dr. Quinn and the same three colleagues at work
together (Matt, Dec 30; nothing carried over from 582's `quinn_forum_r1`). "table" ships as
`web/src/assets/scenes/s1_3.webp` until Matt picks.

In `art/`:

- `prompts.json`: the prompts. The `team` part fixes the four people, `budget` the half-built machine.
- `process.py`: `refs` places the reference pictures; `ship <key>` writes the game's slide.
- `captions.json`, `compose.mjs`: the picker (`art/pickers/quinn_forum_r2/`), each candidate cropped by the
  game's own styles with the slide's text over it. `scripts/art/picker.py` shows only the bare crop.

To draw: `python art/process.py refs`, then `node scripts/art/gen.mjs --recipe=<this folder>/art
--round=quinn_forum_r2 [<id> …]` from the repo root.

What the redraws taught about groups of people (first tries are kept in the round's `raw/` as `.try<n>`):

- Raised arms side by side grow a third forearm ("lift"). Hands set wide apart on an edge, seen from the
  front, come out right.
- A person told to look back over a shoulder puts the free hand in a pocket ("night"): give both hands a job.
- "Behind a barrier" puts the barrier behind them ("test"). Say what stands left, middle and right.
