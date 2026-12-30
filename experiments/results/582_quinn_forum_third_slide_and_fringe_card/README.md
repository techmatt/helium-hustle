# 582: the Forum's third slide, the Fringe Research card, and main quests that finish with something

- `check.mjs`: the browser check of every "done when" line, against a `vite preview` (its header says how to
  run it; about 4 minutes; `PARTS=smelting+quests` and
  `PARTS=forum` run side by side). Its approved texts are copied from the
  prompt, not read from `content/`.
- `art/`: the third slide's painting. `process.py`'s docstring says how the four candidates were drawn and
  shipped; `prompts.json` holds the prompts, `captions.json` the picker's captions. The picker is
  `art/pickers/quinn_forum_r1/`; "ring" ships as `web/src/assets/scenes/s1_3.webp` until Matt picks.

## Two timelines, main against this item

`hh-sim timelines --timelines 2` on main (aef745d2, revision 254) and here (255), one career a row. The sim
player completes the three teaching quests by cheat, so it gets their rewards. No career stalls and each
timeline ends as it did; the credits differ both ways, as any change of play makes them, and two seeds a
player measure no effect of the rewards.

| Player | Seed | Timeline 1 credits, main → here | Timeline 2 credits, main → here | Timeline 2 ends |
|---|---|---|---|---|
| medium | 1 | 627,812 → 617,867 | 1,304,472 → 1,406,143 | fell, both |
| medium | 2 | 667,696 → 626,477 | 1,453,982 → 1,343,137 | fell, both |
| skilled | 1 | 685,758 → 711,164 | 1,390,319 → 1,348,829 | won, both |
| skilled | 2 | 701,824 → 685,008 | 1,454,218 → 1,368,951 | won, both |
